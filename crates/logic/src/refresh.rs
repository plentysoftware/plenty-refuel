//! A refresh (design handover §8.9 to §8.12): runs the plan ([`crate::plan::steps`]), asks each source through the
//! phone, reads the answers with `refuel::sources`, keeps the prices and stations in the cache, notes changes in the
//! price history (pruned to Keep price history), spends the NSW call budget, then checks the alerts and the big
//! changes at saved stations and says so (outside quiet hours). Charger lists refresh on their own schedule.
//!
//! Every request is for a whole state or a fixed grid square: the person's location never leaves the phone.

use std::collections::HashMap;

use refuel::alerts::{check, in_quiet, Outcome, Quiet, Seen};
use refuel::budget::key_id;
use refuel::chargers::{merge, Site};
use refuel::fuel::Fuel;
use refuel::geo::Square;
use refuel::history::{change_words, keep_months};
use refuel::model::{Alert, AlertKind, PlaceType, Record};
use refuel::prices::{Day, Price, Station, DAY};
use refuel::sources::{self, gov, informed, nsw, ocm, osm, vic, wa, Request};
use serde_json::Value;

use crate::keep::{cache, Asked, Kept};
use crate::phone::{key_name, Notice, Phone};
use crate::plan::{steps, Facts, Step};
use crate::server::{self, Server};

/// What a refresh did.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Report {
    /// Sources asked that answered.
    pub asked: Vec<String>,
    /// Sources that failed, with the problem in plain words.
    pub failed: Vec<(String, String)>,
    /// Notifications shown.
    pub said: usize,
    /// Price changes kept in the history.
    pub changes: usize,
}

/// The key on this phone for a source ("" when none). NSW needs its key and secret both.
pub fn phone_key(phone: &dyn Phone, id: &str) -> String {
    let key = phone.secret(&key_name(id, "key"));
    if id == "nsw" && phone.secret(&key_name(id, "secret")).trim().is_empty() {
        return String::new();
    }
    key.trim().to_string()
}

/// Sources with a key on this phone.
pub fn keys_here(phone: &dyn Phone) -> Vec<String> {
    ["qld", "nsw", "sa", "vic", "ocm"]
        .iter()
        .filter(|id| !phone_key(phone, id).is_empty())
        .map(|s| s.to_string())
        .collect()
}

/// The plan's facts from what's kept.
pub fn facts(k: &Kept, phone: &dyn Phone, server_has: &[String]) -> Facts {
    let now = phone.now();
    let keys = keys_here(phone);
    let online = sources::fuel_sources()
        .iter()
        .filter(|s| k.settings.bool(&format!("online.{}", s.id)))
        .map(|s| s.id.to_string())
        .collect();
    let asked = k.asked();
    let nsw_key = phone_key(phone, "nsw");
    Facts {
        now,
        keys,
        online,
        server_first: k.settings.bool("connect.server_prices_first")
            && k.settings.bool("online.connect"),
        server_has: server_has.to_vec(),
        last: asked.last.clone(),
        every_ms: (k.settings.num("sources.refresh").max(5.0) as i64) * 60_000,
        held_off_wifi: k.settings.bool("sources.wifi_only") && !phone.on_wifi(),
        nsw: (!nsw_key.is_empty()).then(|| (k.nsw_budget(), key_id(&nsw_key))),
    }
}

/// A new transaction id (a UUID's shape) for NSW and Victoria.
pub fn txn(phone: &dyn Phone) -> String {
    let a = phone.seed() ^ (phone.now() as u64).rotate_left(29);
    let b = a.rotate_left(32) ^ 0x9e37_79b9_7f4a_7c15;
    let h = format!("{a:016x}{b:016x}");
    let p = |r: std::ops::Range<usize>| h.get(r).unwrap_or("0").to_string();
    format!(
        "{}-{}-4{}-a{}-{}",
        p(0..8),
        p(8..12),
        p(13..16),
        p(17..20),
        p(20..32)
    )
}

/// Reference data kept for QLD and SA (fuel ids and brand names), refreshed daily.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
struct RefData {
    fuels: Vec<(String, Fuel)>,
    brands: Vec<(String, String)>,
}

struct Ctx<'a> {
    k: &'a Kept,
    phone: &'a dyn Phone,
    asked: &'a mut Asked,
    budget: refuel::budget::CallBudget,
}

fn get(c: &Ctx, r: &Request) -> Result<String, String> {
    if !r.position_free() {
        return Err("position".into());
    }
    c.phone.fetch(r)
}

/// Asks one fuel source: its stations (when due) and prices.
fn ask(c: &mut Ctx, id: &str) -> Result<(Vec<Station>, Vec<Price>), String> {
    let now = c.phone.now();
    let key = phone_key(c.phone, id);
    let ref_due = now - c.asked.last_of(&format!("{id}_ref")) >= DAY;
    match id {
        "qld" | "sa" => {
            let scheme = if id == "qld" {
                informed::QLD
            } else {
                informed::SA
            };
            let reqs = informed::requests(scheme, &key);
            let name = format!("{id}-ref.json");
            let mut rd: RefData = c.k.cached(&name);
            let mut stations = Vec::new();
            if ref_due || rd.fuels.is_empty() {
                let r = |i: usize| reqs.get(i).ok_or_else(|| "request".to_string());
                rd.fuels = informed::fuel_types(&get(c, r(0)?)?)?;
                rd.brands = informed::brands(&get(c, r(1)?)?)?;
                stations = informed::sites(scheme, &get(c, r(2)?)?, &rd.brands)?;
                let _ = c.k.cache(&name, &rd);
                c.asked.note(&format!("{id}_ref"), true, now);
            }
            let r = reqs.get(3).ok_or("request")?;
            let prices = informed::prices(scheme, &get(c, r)?, &rd.fuels)?;
            Ok((stations, prices))
        }
        "nsw" => {
            let secret = c.phone.secret(&key_name("nsw", "secret"));
            let kid = key_id(&key);
            let (month, _) = refuel::budget::month_of(now);
            let token = match c.asked.nsw_token.clone().filter(|(_, until)| *until > now) {
                Some((t, _)) => t,
                None => {
                    let ans = get(c, &nsw::token_request(&key, &secret))?;
                    c.budget.spend(&kid, &month, 1);
                    let (t, lasts) = nsw::token(&ans)?;
                    c.asked.nsw_token = Some((t.clone(), now + lasts - 60_000));
                    t
                }
            };
            let full = now - c.asked.last_of("nsw") >= 12 * 60 * 60_000;
            let reqs = nsw::requests(&key, &token, &nsw::stamp(now), &txn(c.phone), full);
            let mut stations = Vec::new();
            if now - c.asked.last_of("nsw_ref") >= 7 * DAY {
                let r = reqs.first().ok_or("request")?;
                let ans = get(c, r)?;
                c.budget.spend(&kid, &month, 1);
                stations = nsw::stations(&ans)?;
                c.asked.note("nsw_ref", true, now);
            }
            let r = reqs.get(1).ok_or("request")?;
            let ans = get(c, r);
            c.budget.spend(&kid, &month, 1);
            let prices = nsw::prices(&ans?)?;
            Ok((stations, prices))
        }
        "wa" => {
            let mut stations: Vec<Station> = Vec::new();
            let mut prices = Vec::new();
            let tomorrow = wa::tomorrow_out(now);
            for (product, fuel) in wa::PRODUCTS {
                for t in [false, true] {
                    if t && !tomorrow {
                        continue;
                    }
                    let xml = get(c, &wa::request(product, t))?;
                    let (s, p) = wa::read(&xml, fuel, t)?;
                    for st in s {
                        if !stations.iter().any(|x| x.id == st.id) {
                            stations.push(st);
                        }
                    }
                    prices.extend(p);
                }
            }
            Ok((stations, prices))
        }
        "vic" => {
            let reqs = vic::requests(&key, &txn(c.phone));
            let brands = vic::brands(&get(c, reqs.first().ok_or("request")?)?)?;
            vic::read(&get(c, reqs.get(1).ok_or("request")?)?, &brands)
        }
        _ => Err("not offered".into()),
    }
}

/// Puts new stations and prices into the kept lists (by station id; by station, fuel and day).
pub fn merge_in(
    stations: &mut Vec<Station>,
    prices: &mut Vec<Price>,
    new_st: Vec<Station>,
    new_pr: Vec<Price>,
) {
    let mut at: HashMap<String, usize> = stations
        .iter()
        .enumerate()
        .map(|(i, s)| (s.id.clone(), i))
        .collect();
    for s in new_st {
        match at.get(&s.id) {
            Some(&i) => {
                if let Some(x) = stations.get_mut(i) {
                    *x = s;
                }
            }
            None => {
                at.insert(s.id.clone(), stations.len());
                stations.push(s);
            }
        }
    }
    let mut pat: HashMap<(String, Fuel, Day), usize> = prices
        .iter()
        .enumerate()
        .map(|(i, p)| ((p.station.clone(), p.fuel, p.day), i))
        .collect();
    for p in new_pr {
        let key = (p.station.clone(), p.fuel, p.day);
        match pat.get(&key) {
            Some(&i) => {
                if let Some(x) = prices.get_mut(i) {
                    *x = p;
                }
            }
            None => {
                pat.insert(key, prices.len());
                prices.push(p);
            }
        }
    }
}

/// A notification number from an id (the same id replaces its notification).
pub fn note_id(s: &str) -> i32 {
    let mut h: u32 = 2166136261;
    for b in s.bytes() {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    (h & 0x3fff_ffff) as i32 + 1000
}

/// Whether now is in quiet hours (Price alerts › Quiet hours, the phone's own time).
pub fn quiet_now(k: &Kept, phone: &dyn Phone) -> bool {
    let Some(q) = Quiet::parse(&k.settings.text("alerts.quiet")) else {
        return false;
    };
    let Ok(ts) = jiff::Timestamp::from_millisecond(phone.now()) else {
        return false;
    };
    let z = ts.to_zoned(crate::phone::tz(phone));
    in_quiet(&q, z.hour() as u32 * 60 + z.minute() as u32)
}

/// Runs a refresh: the sources due, then the alerts. `server_has` is the states the household's server has (empty
/// without Plenty Connect's `refuel-prices`); `here` is where the phone is when Refuel is open (Anywhere I am).
pub fn run(
    k: &mut Kept,
    phone: &dyn Phone,
    server_has: &[String],
    here: Option<(f64, f64)>,
) -> Report {
    run_inner(k, phone, None, server_has, here)
}

/// A refresh with the household's server: with **Use the server's prices first** on, the states the server has come
/// from it, and the phone calls only the others it has keys for (§8.10).
pub fn run_with(
    k: &mut Kept,
    phone: &dyn Phone,
    server: &dyn Server,
    here: Option<(f64, f64)>,
) -> Report {
    let mut asked = k.asked();
    let first = k.settings.bool("connect.server_prices_first") && k.settings.bool("online.connect");
    let has = if first {
        server::states(server, &mut asked)
    } else {
        Vec::new()
    };
    let _ = k.cache(cache::ASKED, &asked);
    run_inner(k, phone, Some(server), &has, here)
}

fn run_inner(
    k: &mut Kept,
    phone: &dyn Phone,
    server: Option<&dyn Server>,
    server_has: &[String],
    here: Option<(f64, f64)>,
) -> Report {
    let f = facts(k, phone, server_has);
    let plan = steps(&f);
    let mut asked = k.asked();
    let mut report = Report::default();
    let mut stations = k.stations();
    let mut prices = k.prices();
    let before: HashMap<(String, Fuel), i64> = prices
        .iter()
        .filter(|p| p.day != Day::Tomorrow && !p.out)
        .map(|p| ((p.station.clone(), p.fuel), p.price))
        .collect();
    let mut history = k.history();
    let mut ctx = Ctx {
        k,
        phone,
        asked: &mut asked,
        budget: k.nsw_budget(),
    };
    for step in plan {
        let now = phone.now();
        let (id, got) = match &step {
            Step::Source(id) => (id.clone(), ask(&mut ctx, id)),
            Step::Server(ids) => match server {
                Some(srv) => (
                    "server".to_string(),
                    server::fetch(srv, ctx.asked, ids, now),
                ),
                None => continue,
            },
        };
        match got {
            Ok((s, p)) => {
                for x in p.iter().filter(|x| x.day != Day::Tomorrow && !x.out) {
                    if history.see(&x.station, x.fuel, x.price, x.at) {
                        report.changes += 1;
                    }
                }
                phone.log(&format!(
                    "refresh {id}: {} stations, {} prices",
                    s.len(),
                    p.len()
                ));
                merge_in(&mut stations, &mut prices, s, p);
                ctx.asked.note(&id, true, now);
                report.asked.push(id);
            }
            Err(e) => {
                let was = ctx.asked.failing.contains(&id);
                ctx.asked.note(&id, false, now);
                phone.log(&format!("refresh {id} failed"));
                if !was && k.settings.bool("notify.source_problem") {
                    let name = sources::fuel_sources()
                        .iter()
                        .find(|s| s.id == id)
                        .map(|s| refuel::words::w(s.name))
                        .unwrap_or_else(|| crate::w("plenty_connect"));
                    phone.show(&Notice {
                        id: note_id(&format!("source:{id}")),
                        channel: "refuel.source_problem".into(),
                        title: refuel::words::w("rf_n_source_title"),
                        text: refuel::words::fill("rf_n_source_text", &[&name]),
                        open: crate::pages::FUEL_DATA.into(),
                    });
                    report.said += 1;
                }
                report.failed.push((id, e));
            }
        }
    }
    let budget = ctx.budget.clone();
    let now = phone.now();
    let months = keep_months(&k.settings.text("history.phone_months"));
    if let Some(m) = months {
        history.prune(now - m * 31 * DAY);
    }
    let _ = k.cache(cache::STATIONS, &stations);
    let _ = k.cache(cache::PRICES, &prices);
    let _ = k.keep_history(&history);
    let _ = k.keep_nsw_budget(&budget);
    let _ = k.cache(cache::ASKED, &asked);
    report.said += alerts(k, phone, &stations, &prices, here);
    report.said += big_changes(k, phone, &before, &prices);
    report.said += wa_tomorrow(k, phone, &stations, &prices);
    report.said += fillup_reminder(k, phone);
    phone.widgets_changed();
    report
}

/// WA's tomorrow prices (Notifications › WA's tomorrow prices, off unless chosen): once a day, after FuelWatch
/// publishes them (about 2:30 pm WA time), tomorrow's price at each saved WA station for the main car's fuel.
fn wa_tomorrow(k: &Kept, phone: &dyn Phone, stations: &[Station], prices: &[Price]) -> usize {
    if !k.settings.bool("notify.wa_tomorrow") || quiet_now(k, phone) {
        return 0;
    }
    let fuel = k.main_car().and_then(|c| c.fuel).unwrap_or(Fuel::U91);
    let Ok(ts) = jiff::Timestamp::from_millisecond(phone.now()) else {
        return 0;
    };
    let wa_day = ts
        .to_zoned(jiff::tz::TimeZone::get("Australia/Perth").unwrap_or(jiff::tz::TimeZone::UTC))
        .date()
        .to_string();
    let mut asked = k.asked();
    if asked.wa_said == wa_day {
        return 0;
    }
    let mut lines = Vec::new();
    for p in k.places().iter().filter(|p| p.kind == PlaceType::Station) {
        for sid in p.source_ids.iter().filter(|s| s.starts_with("wa:")) {
            let at = |day: Day| {
                prices
                    .iter()
                    .find(|x| &x.station == sid && x.fuel == fuel && x.day == day && !x.out)
            };
            let Some(t) = at(Day::Tomorrow) else {
                continue;
            };
            let name = stations
                .iter()
                .find(|s| &s.id == sid)
                .map(|s| s.name.clone())
                .unwrap_or_else(|| p.name.clone());
            let change = at(Day::Today)
                .map(|n| format!(" ({})", change_words(t.price - n.price)))
                .unwrap_or_default();
            lines.push(format!("{name}: {}{change}", refuel::money::price(t.price)));
        }
    }
    if lines.is_empty() {
        return 0;
    }
    phone.show(&Notice {
        id: note_id("wa_tomorrow"),
        channel: "refuel.wa_tomorrow".into(),
        title: refuel::words::fill("rf_n_wa_title", &[fuel.name()]),
        text: lines.join(" · "),
        open: "saved".into(),
    });
    asked.wa_said = wa_day;
    let _ = k.cache(cache::ASKED, &asked);
    1
}

/// Remind me to log a fill-up (Settings › Fill-ups, and Notifications › Fill-up reminders): once the person's usual
/// gap between fill-ups has passed since the last one, and again a gap later if still none.
fn fillup_reminder(k: &Kept, phone: &dyn Phone) -> usize {
    if !k.settings.bool("fillups.remind")
        || !k.settings.bool("notify.fillup_reminder")
        || quiet_now(k, phone)
    {
        return 0;
    }
    let mut asked = k.asked();
    let now = phone.now();
    if !refuel::fillups::remind_due(&k.fillups(), asked.remind_said, now) {
        return 0;
    }
    phone.show(&Notice {
        id: note_id("fillup_reminder"),
        channel: "refuel.fillup_reminder".into(),
        title: refuel::words::w("rf_n_remind_title"),
        text: refuel::words::w("rf_n_remind_text"),
        open: "fillup".into(),
    });
    asked.remind_said = now;
    let _ = k.cache(cache::ASKED, &asked);
    1
}

/// The cheapest price of `fuel` within `radius_km` of a point (discounts not taken off: alerts are on pump prices).
pub fn cheapest_near(
    stations: &[Station],
    prices: &[Price],
    fuel: Fuel,
    at: (f64, f64),
    radius_km: f64,
    now: i64,
) -> Option<(i64, String)> {
    let ask = refuel::prices::Ask {
        fuel,
        lat: at.0,
        lon: at.1,
        radius_km,
        car: None,
        discounts: &[],
        apply_discounts: false,
        show_out: false,
        show_old: false,
        hidden_brands: &[],
        search: "",
        sort: refuel::prices::Sort::Price,
        now,
    };
    refuel::prices::nearby(stations, prices, &ask)
        .into_iter()
        .filter_map(|r| Some((r.price?, r.station.name)))
        .min_by_key(|(p, _)| *p)
}

/// Where an alert looks: Home, Work, a saved place, or here (only while open).
fn alert_place(k: &Kept, a: &Alert, here: Option<(f64, f64)>) -> Option<((f64, f64), String)> {
    match a.place.as_str() {
        "anywhere" => here.map(|h| (h, refuel::words::w("rf_where_you_are"))),
        "home" | "work" => {
            let p = k.labelled(&a.place)?;
            Some(((p.lat?, p.lon?), p.name))
        }
        id => match k.record(id) {
            Some(Record::Place(p)) if p.kind == PlaceType::Place => {
                Some(((p.lat?, p.lon?), p.name))
            }
            _ => None,
        },
    }
}

/// Checks every alert; gives how many said something.
pub fn alerts(
    k: &mut Kept,
    phone: &dyn Phone,
    stations: &[Station],
    prices: &[Price],
    here: Option<(f64, f64)>,
) -> usize {
    let now = phone.now();
    let quiet = quiet_now(k, phone);
    let on = k.settings.bool("notify.alerts");
    let sites = k.chargers();
    let mut said = 0;
    for a in k.alerts() {
        let seen = match a.kind {
            AlertKind::AreaUnder => {
                let (Some(fuel), Some((at, place))) = (a.fuel, alert_place(k, &a, here)) else {
                    continue;
                };
                match cheapest_near(stations, prices, fuel, at, a.radius_km, now) {
                    Some((p, _)) => Seen {
                        price: p,
                        from: None,
                        place,
                    },
                    None => continue,
                }
            }
            AlertKind::ChargingUnder => {
                let Some((at, place)) = alert_place(k, &a, here) else {
                    continue;
                };
                let best = sites
                    .iter()
                    .filter(|s| refuel::geo::km(at.0, at.1, s.lat, s.lon) <= a.radius_km)
                    .filter(|s| {
                        a.plug
                            .is_none_or(|p| s.connections.iter().any(|c| c.plug == p))
                    })
                    .filter_map(|s| s.price)
                    .min();
                match best {
                    Some(p) => Seen {
                        price: p,
                        from: None,
                        place,
                    },
                    None => continue,
                }
            }
            AlertKind::StationDrop => {
                let (Some(Record::Place(p)), Some(fuel)) = (k.record(&a.place), a.fuel) else {
                    continue;
                };
                let hist = k.history();
                let Some(sid) = p.source_ids.first() else {
                    continue;
                };
                let Some(now_p) = hist.at(sid, fuel, now) else {
                    continue;
                };
                Seen {
                    price: now_p,
                    from: hist.at(sid, fuel, now - DAY),
                    place: p.name,
                }
            }
        };
        match check(&a, &seen) {
            Outcome::Fire(words) => {
                if quiet || !on {
                    continue;
                }
                phone.show(&Notice {
                    id: note_id(&a.id),
                    channel: "refuel.alerts".into(),
                    title: a.name.clone(),
                    text: words,
                    open: "nearby".into(),
                });
                said += 1;
                let id = a.id.clone();
                let fired = Alert {
                    last_fired: Some(now),
                    ..a
                };
                let _ = k.put(&id, &Record::Alert(fired), now);
            }
            Outcome::Rearm => {
                let id = a.id.clone();
                let armed = Alert {
                    last_fired: None,
                    ..a
                };
                let _ = k.put(&id, &Record::Alert(armed), now);
            }
            Outcome::Nothing => {}
        }
    }
    said
}

/// Big changes (10c or more) at saved stations, for their main car's fuel.
fn big_changes(
    k: &Kept,
    phone: &dyn Phone,
    before: &HashMap<(String, Fuel), i64>,
    prices: &[Price],
) -> usize {
    if !k.settings.bool("notify.big_changes") || quiet_now(k, phone) {
        return 0;
    }
    let Some(fuel) = k.main_car().and_then(|c| c.fuel) else {
        return 0;
    };
    let mut said = 0;
    for p in k.places().iter().filter(|p| p.kind == PlaceType::Station) {
        for sid in &p.source_ids {
            let now_p = prices
                .iter()
                .find(|x| &x.station == sid && x.fuel == fuel && x.day == Day::Today && !x.out);
            let (Some(now_p), Some(was)) = (now_p, before.get(&(sid.clone(), fuel))) else {
                continue;
            };
            let d = now_p.price - was;
            if d.abs() >= 100 {
                phone.show(&Notice {
                    id: note_id(&format!("big:{sid}")),
                    channel: "refuel.big_changes".into(),
                    title: refuel::words::w("rf_n_big_title"),
                    text: refuel::words::fill(
                        "rf_n_big_text",
                        &[
                            &p.name,
                            fuel.name(),
                            &refuel::money::price(now_p.price),
                            &change_words(d),
                        ],
                    ),
                    open: format!("station:{sid}"),
                });
                said += 1;
            }
        }
    }
    said
}

/// How often charger lists refresh (Charger maps › Refresh charger lists).
fn charger_every(k: &Kept) -> i64 {
    match k.settings.text("chargers.refresh").as_str() {
        "day" => DAY,
        "month" => 30 * DAY,
        _ => 7 * DAY,
    }
}

/// Refreshes the charger lists for the squares around a point (Home, or where Refuel is open): Open Charge Map
/// (with a key), OpenStreetMap (each square at most once a month, §11 Q2) and the government lists. Gives the
/// sources that failed.
pub fn chargers(k: &mut Kept, phone: &dyn Phone, at: (f64, f64), radius_km: f64) -> Vec<String> {
    chargers_with(k, phone, None, at, radius_km)
}

/// [`chargers`] with the household's server: when it offers `refuel-chargers` and has a list for the states around
/// the point, those lists (merged on the server) are used and the phone asks no grid square itself.
pub fn chargers_with(
    k: &mut Kept,
    phone: &dyn Phone,
    server: Option<&dyn Server>,
    at: (f64, f64),
    radius_km: f64,
) -> Vec<String> {
    let now = phone.now();
    let every = charger_every(k);
    let mut asked = k.asked();
    let mut raw: Vec<(String, Vec<Site>)> = k.cached("chargers-raw.json");
    let mut failed = Vec::new();
    let s = &k.settings;
    let due = |asked: &Asked, key: &str, every: i64| {
        asked
            .squares
            .iter()
            .find(|(sq, _, _)| sq == key)
            .is_none_or(|(_, _, t)| now - t >= every)
    };
    let put = |raw: &mut Vec<(String, Vec<Site>)>, key: String, sites: Vec<Site>| {
        raw.retain(|(k, _)| *k != key);
        raw.push((key, sites));
    };
    let note = |asked: &mut Asked, key: &str| {
        asked.squares.retain(|(sq, _, _)| sq != key);
        asked.squares.push((key.to_string(), String::new(), now));
    };
    let mut from_server = false;
    if let Some(srv) = server
        .filter(|srv| k.settings.bool("online.connect") && server::offers(*srv, server::CHARGERS))
    {
        for state in refuel::geo::State::near(at.0, at.1) {
            let key = format!("server:{}", state.code());
            if !due(&asked, &key, every) {
                from_server |= raw.iter().any(|(rk, _)| *rk == key);
                continue;
            }
            match server::chargers(srv, state.code()) {
                Ok(Some(v)) => {
                    put(&mut raw, key.clone(), v);
                    note(&mut asked, &key);
                    from_server = true;
                }
                Ok(None) => {}
                Err(_) => failed.push("server".to_string()),
            }
        }
    }
    let ocm_key = phone_key(phone, "ocm");
    let squares = if from_server {
        Vec::new()
    } else {
        Square::around(at.0, at.1, radius_km)
    };
    for sq in squares {
        if s.bool("chargers.ocm") && s.bool("online.ocm") && !ocm_key.is_empty() {
            let key = format!("ocm:{}", sq.key());
            if due(&asked, &key, every) {
                match phone
                    .fetch(&ocm::request(sq, &ocm_key))
                    .and_then(|t| ocm::read(&t))
                {
                    Ok(v) => {
                        put(&mut raw, key.clone(), v);
                        note(&mut asked, &key);
                    }
                    Err(_) => failed.push("ocm".to_string()),
                }
            }
        }
        if s.bool("chargers.osm") && s.bool("online.osm") {
            let key = format!("osm:{}", sq.key());
            if due(&asked, &key, every.max(30 * DAY)) {
                match phone.fetch(&osm::request(sq)).and_then(|t| osm::read(&t)) {
                    Ok(v) => {
                        put(&mut raw, key.clone(), v);
                        note(&mut asked, &key);
                    }
                    Err(_) => failed.push("osm".to_string()),
                }
            }
        }
    }
    if s.bool("chargers.gov") && !from_server && due(&asked, "gov", every) {
        let reqs = gov::requests();
        let mut ok = true;
        if let Some(r) = reqs.first() {
            match phone.fetch(r) {
                Ok(t) => put(&mut raw, "gov:qld".into(), gov::qld(&t)),
                Err(_) => ok = false,
            }
        }
        if let Some(r) = reqs.get(1) {
            let csv = phone
                .fetch(r)
                .ok()
                .and_then(|t| gov::nsw_csv_url(&t))
                .and_then(|u| phone.fetch(&Request::get(u, vec![])).ok());
            match csv {
                Some(t) => put(&mut raw, "gov:nsw".into(), gov::nsw(&t)),
                None => ok = false,
            }
        }
        if let Some(r) = reqs.get(2) {
            match phone.fetch(r).and_then(|t| gov::vic(&t)) {
                Ok(v) => put(&mut raw, "gov:vic".into(), v),
                Err(_) => ok = false,
            }
        }
        if ok {
            note(&mut asked, "gov");
        } else {
            failed.push("gov".to_string());
        }
    }
    let all: Vec<Site> = raw
        .iter()
        .filter(|(key, _)| {
            key.starts_with("server:")
                || (s.bool("chargers.ocm") || !key.starts_with("ocm:"))
                    && (s.bool("chargers.osm") || !key.starts_with("osm:"))
                    && (s.bool("chargers.gov") || !key.starts_with("gov:"))
        })
        .flat_map(|(_, v)| v.iter().cloned())
        .collect();
    let _ = k.cache("chargers-raw.json", &raw);
    let _ = k.cache(cache::CHARGERS, &merge(all));
    let _ = k.cache(cache::ASKED, &asked);
    phone.widgets_changed();
    failed
}

/// The value a JSON number or text holds (settings kept either way).
pub fn num(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str()?.trim().parse().ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    struct Fake {
        now: Cell<i64>,
        shown: RefCell<Vec<Notice>>,
        urls: RefCell<Vec<String>>,
    }
    impl Phone for Fake {
        fn now(&self) -> i64 {
            self.now.get()
        }
        fn zone(&self) -> String {
            "Australia/Brisbane".into()
        }
        fn seed(&self) -> u64 {
            42
        }
        fn data_dir(&self) -> Option<std::path::PathBuf> {
            None
        }
        fn secret(&self, name: &str) -> String {
            if name == "sources_qld_key" {
                "token".into()
            } else {
                String::new()
            }
        }
        fn fetch(&self, req: &Request) -> Result<String, String> {
            self.urls.borrow_mut().push(req.url.clone());
            let t = |n: &str| {
                std::fs::read_to_string(format!(
                    "{}/../refuel/testdata/{n}",
                    env!("CARGO_MANIFEST_DIR")
                ))
                .map_err(|e| e.to_string())
            };
            if req.url.contains("GetCountryFuelTypes") {
                t("qld-fuel-types.json")
            } else if req.url.contains("GetCountryBrands") {
                t("qld-brands.json")
            } else if req.url.contains("GetFullSiteDetails") {
                t("qld-sites.json")
            } else if req.url.contains("GetSitesPrices") {
                t("qld-prices.json")
            } else {
                Err("offline".into())
            }
        }
        fn show(&self, n: &Notice) {
            self.shown.borrow_mut().push(n.clone());
        }
    }

    #[test]
    fn a_refresh_asks_queensland_keeps_prices_and_fires_an_alert_once() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        // only Queensland and WA online; WA fails (offline), so it's said once
        for s in ["nsw", "sa", "vic"] {
            k.settings
                .set(&format!("online.{s}"), serde_json::json!(false));
        }
        k.settings.set("alerts.quiet", serde_json::json!(""));
        let p = Fake {
            now: Cell::new(1_797_382_800_000),
            shown: RefCell::new(vec![]),
            urls: RefCell::new(vec![]),
        };
        let r = run(&mut k, &p, &[], None);
        assert_eq!(r.asked, vec!["qld".to_string()]);
        assert_eq!(r.failed.len(), 1);
        assert!(p.urls.borrow().iter().all(|u| !u.contains("-19.")));
        let st = k.stations();
        assert!(!st.is_empty());
        assert!(!k.prices().is_empty());
        assert!(r.changes > 0);
        assert_eq!(p.shown.borrow().len(), 1, "WA's problem said once");
        // a second refresh soon after asks nobody (not due) and says nothing new
        p.now.set(p.now.get() + 60_000);
        let r2 = run(&mut k, &p, &[], None);
        assert!(r2.asked.is_empty());
        assert_eq!(p.shown.borrow().len(), 1);
        // an alert near the first station, under a high threshold, fires once
        let s0 = st[0].clone();
        let fuel = k
            .prices()
            .iter()
            .find(|x| x.station == s0.id && !x.out)
            .map(|x| x.fuel)
            .unwrap();
        let mut kk = k;
        let a = Alert {
            kind: AlertKind::AreaUnder,
            fuel: Some(fuel),
            threshold: 99_990,
            place: "anywhere".into(),
            radius_km: 5.0,
            name: "test".into(),
            ..Alert::default()
        };
        crate::act::save(&mut kk, &p, None, Record::Alert(a)).unwrap();
        let (sts, prs) = (kk.stations(), kk.prices());
        assert_eq!(alerts(&mut kk, &p, &sts, &prs, Some((s0.lat, s0.lon))), 1);
        assert_eq!(alerts(&mut kk, &p, &sts, &prs, Some((s0.lat, s0.lon))), 0);
    }

    #[test]
    fn merging_replaces_by_station_fuel_and_day() {
        let mut st = vec![];
        let mut pr = vec![];
        let p = |price, day| Price {
            station: "wa:1".into(),
            fuel: Fuel::U91,
            price,
            at: 1,
            day,
            out: false,
        };
        merge_in(
            &mut st,
            &mut pr,
            vec![],
            vec![p(1899, Day::Today), p(1859, Day::Tomorrow)],
        );
        merge_in(&mut st, &mut pr, vec![], vec![p(1879, Day::Today)]);
        assert_eq!(pr.len(), 2);
        assert_eq!(pr[0].price, 1879);
        assert_eq!(pr[1].price, 1859);
        assert_eq!(
            txn(&Fake {
                now: Cell::new(1),
                shown: RefCell::new(vec![]),
                urls: RefCell::new(vec![]),
            })
            .len(),
            36
        );
    }
}
