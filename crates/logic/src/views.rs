//! What each screen shows (design handover §5), worked out from what's kept and the engine, as plain rows the Slint
//! app copies into its models. Nothing here draws; everything here is tested on a computer.

use jiff::Timestamp;
use refuel::chargers::{self, Site};
use refuel::fillups;
use refuel::fuel::{bar, starred, Choice, Fuel, Plug};
use refuel::geo::{distance_words, km};
use refuel::history::{by_brand, change_words};
use refuel::model::{trim, Car, FillType, PlaceType, Record};
use refuel::money::{dollars, per_kwh, price};
use refuel::prices::{self, fresh_words, freshness, Day, Price, Sort, Station, Tag, DAY};
use refuel::sources::{for_state, fuel_sources};
use refuel::sums::{self, charge, charge_lines, time_words, Charge, Option_};
use refuel::words::{fill, w};

use crate::keep::Kept;

/// One chip or menu row of the fuel bar.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Chip {
    /// Its code (`u91`, `charging`, `plug:ccs2`).
    pub id: String,
    /// Its words.
    pub label: String,
    /// Chosen now.
    pub chosen: bool,
    /// A charging choice (a small bolt).
    pub bolt: bool,
    /// Starred.
    pub starred: bool,
    /// Its section in Other's menu ("Fuel", "Charging").
    pub section: String,
}

/// The fuel bar (§5.1): the starred chips that fit, then Other's menu. `fits` is how many chips fit.
pub fn fuel_bar(k: &Kept, fits: usize) -> (Vec<Chip>, Vec<Chip>) {
    let offered = {
        let o = prices::offered(&k.prices());
        if o.is_empty() {
            Fuel::ALL.to_vec()
        } else {
            o
        }
    };
    let codes = k.settings.list("fuels.starred");
    let stars = starred(&codes);
    let chosen = crate::act::chosen(k);
    let (mut in_bar, _) = bar(&stars, &offered, fits);
    if !in_bar.contains(&chosen) {
        in_bar.insert(0, chosen);
    }
    let chip = |c: Choice| Chip {
        id: c.code(),
        label: c.label(),
        chosen: c == chosen,
        bolt: c.charging(),
        starred: stars.contains(&c),
        section: w(if c.charging() {
            "rf_section_charging"
        } else {
            "rf_section_fuel"
        }),
    };
    let menu_all: Vec<Chip> = refuel::fuel::Choice::all()
        .into_iter()
        .filter(|c| c.fuel().is_none_or(|f| offered.contains(&f)))
        .map(chip)
        .collect();
    (in_bar.into_iter().map(chip).collect(), menu_all)
}

/// One card on Nearby, Saved or the map's floating card.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Card {
    /// The station's or charger's id.
    pub id: String,
    /// The initial in its circle.
    pub initial: String,
    /// Its name.
    pub name: String,
    /// "1.2 km · Open until 10 pm".
    pub line2: String,
    /// "Fill up about $96.30 · 4 min ago".
    pub line3: String,
    /// The price, or the kW ("196.9", "350", "None").
    pub big: String,
    /// Under it: "c/L", "kW", the full price crossed out, "Tomorrow: 189.9".
    pub small: String,
    /// The small line is a crossed-out full price.
    pub struck: bool,
    /// 1: Cheapest (or fastest), 2: Closest.
    pub tag: i32,
    /// Greyed (out of stock, old).
    pub grey: bool,
    /// Where it is.
    pub lat: f64,
    /// Where it is.
    pub lon: f64,
}

/// What a Nearby or map list asks.
#[derive(Debug, Clone, Default)]
pub struct Where {
    /// The point (the phone, or a searched place).
    pub at: (f64, f64),
    /// Within (km).
    pub radius_km: f64,
    /// The search words.
    pub search: String,
    /// Now (ms).
    pub now: i64,
}

fn line2(km_away: f64, hours: Option<&str>) -> String {
    match hours.filter(|h| !h.is_empty()) {
        Some(h) => format!("{} · {h}", distance_words(km_away)),
        None => distance_words(km_away),
    }
}

/// Nearby (fuel) for a fuel (§5.4): the line under the pills and the cards.
pub fn nearby_fuel(k: &Kept, fuel: Fuel, at: &Where) -> (String, Vec<Card>) {
    let stations = k.stations();
    let prices = k.prices();
    let discounts = k.discounts();
    let car = k.current_car();
    let hidden = k.settings.list("list.hidden_brands");
    let sort = Sort::parse(&k.settings.text("list.sort"));
    let ask = prices::Ask {
        fuel,
        lat: at.at.0,
        lon: at.at.1,
        radius_km: at.radius_km,
        car: car.as_ref(),
        discounts: &discounts,
        apply_discounts: k.settings.bool("discounts.apply"),
        show_out: k.settings.bool("list.show_out_of_stock"),
        show_old: false,
        hidden_brands: &hidden,
        search: &at.search,
        sort,
        now: at.now,
    };
    let rows = prices::nearby(&stations, &prices, &ask);
    let wa_tomorrow = k.settings.bool("trends.wa_tomorrow");
    let cards = rows
        .iter()
        .map(|r| {
            let (small, struck) = match (r.full, r.tomorrow) {
                (Some(f), _) if r.discount > 0 => (price(f), true),
                (_, Some(t)) if wa_tomorrow => (fill("rf_tomorrow_price", &[&price(t)]), false),
                _ => (w("rf_c_per_l"), false),
            };
            Card {
                id: r.station.id.clone(),
                initial: r.station.initial(),
                name: r.station.name.clone(),
                line2: line2(r.km, r.station.hours.as_deref()),
                line3: r.third_line(fuel, at.now),
                big: r.price.map(price).unwrap_or_else(|| w("rf_none_price")),
                small,
                struck,
                tag: match r.tag {
                    Some(Tag::Cheapest) => 1,
                    Some(Tag::Closest) => 2,
                    None => 0,
                },
                grey: r.price.is_none() || matches!(r.fresh, prices::Fresh::Old(_)),
                lat: r.station.lat,
                lon: r.station.lon,
            }
        })
        .collect();
    (sort.line(), cards)
}

/// The plugs a charging choice looks for: the car's (Charging), or one plug.
pub fn plugs_for(choice: Choice, car: Option<&Car>) -> Vec<Plug> {
    match choice {
        Choice::Plug(p) => vec![p],
        _ => car
            .map(|c| c.plugs.clone())
            .filter(|p| !p.is_empty())
            .unwrap_or_else(|| Plug::CAR.to_vec()),
    }
}

/// Nearby (charging) (§5.6): the line and the cards, fastest for the car first.
pub fn nearby_charging(k: &Kept, choice: Choice, at: &Where) -> (String, Vec<Card>) {
    let sites = k.chargers();
    let car = k.current_car();
    let plugs = plugs_for(choice, car.as_ref());
    let networks = k.settings.list("chargers.networks");
    let (from, to, _, _) = k.state.calc;
    let ask = chargers::Ask {
        lat: at.at.0,
        lon: at.at.1,
        radius_km: at.radius_km,
        car: car.as_ref(),
        plugs: &plugs,
        networks: &networks,
        from,
        to,
        search: &at.search,
    };
    let rows = chargers::nearby(&sites, &ask);
    let cards = rows
        .iter()
        .map(|r| Card {
            id: r.site.id.clone(),
            initial: r.site.initial(),
            name: r.site.name.clone(),
            line2: r.second_line(),
            line3: r.third_line(),
            big: trim(r.fit.map(|f| f.1).unwrap_or_else(|| r.site.top_kw())),
            small: "kW".into(),
            struck: false,
            tag: if r.fastest { 1 } else { 0 },
            grey: r.fit.is_none() && car.is_some(),
            lat: r.site.lat,
            lon: r.site.lon,
        })
        .collect();
    (
        fill("rf_fastest_line", &[&from.to_string(), &to.to_string()]),
        cards,
    )
}

/// The map's pins (§5.2) from the cards: (id, label, lat, lon, best).
pub fn pins(cards: &[Card]) -> Vec<(String, String, f64, f64, bool)> {
    cards
        .iter()
        .filter(|c| !c.grey)
        .map(|c| (c.id.clone(), c.big.clone(), c.lat, c.lon, c.tag == 1))
        .collect()
}

/// One row of a station's Prices card.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PriceRow {
    /// The fuel's name ("U91") or "Tomorrow · U91".
    pub name: String,
    /// "9 min ago", "Yesterday's price".
    pub when: String,
    /// "196.9" or "None".
    pub price: String,
    /// The car's fuel (tagged Your fuel).
    pub yours: bool,
}

/// A station (§5.5).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StationView {
    /// Its id.
    pub id: String,
    /// Its name (the bar's title).
    pub name: String,
    /// Its address.
    pub address: String,
    /// "1.2 km away · Open until 10 pm today".
    pub line: String,
    /// The Prices card's title ("Prices", "Yesterday's prices").
    pub prices_title: String,
    /// One row a fuel.
    pub prices: Vec<PriceRow>,
    /// "Fill up, about 50 L".
    pub fill_label: String,
    /// "$98.20".
    pub fill_cost: String,
    /// The worth the drive? line ("" when off or nothing to say).
    pub worth: String,
    /// The Last 30 days chart: (day, price) for the car's fuel.
    pub days: Vec<(String, f64)>,
    /// "Low 189.9 · High 209.9".
    pub low_high: String,
    /// The source credit ("From Queensland's fuel price reporting").
    pub credit: String,
    /// The state's report page.
    pub report: String,
    /// Saved (☆ filled).
    pub saved: bool,
    /// Where it is.
    pub at: (f64, f64),
}

/// A station's screen; none when it's no longer known.
pub fn station(k: &Kept, id: &str, here: Option<(f64, f64)>, now: i64) -> Option<StationView> {
    let stations = k.stations();
    let st: &Station = stations.iter().find(|s| s.id == id)?;
    let all = k.prices();
    let mine: Vec<&Price> = all.iter().filter(|p| p.station == id).collect();
    let car = k.current_car();
    let car_fuel = car.as_ref().and_then(|c| c.fuel);
    let away = here.map(|h| km(h.0, h.1, st.lat, st.lon));
    let mut line = away
        .map(|d| fill("rf_away", &[&distance_words(d)]))
        .unwrap_or_default();
    if let Some(h) = st.hours.as_deref().filter(|h| !h.is_empty()) {
        if !line.is_empty() {
            line.push_str(" · ");
        }
        line.push_str(h);
    }
    let yesterday = mine.iter().any(|p| p.day == Day::Yesterday);
    let mut rows: Vec<PriceRow> = Vec::new();
    for f in Fuel::ALL {
        for day in [Day::Today, Day::Yesterday, Day::Tomorrow] {
            let Some(p) = mine.iter().find(|p| p.fuel == f && p.day == day) else {
                continue;
            };
            let name = if day == Day::Tomorrow {
                fill("rf_tomorrow_row", &[f.name()])
            } else {
                f.name().to_string()
            };
            rows.push(PriceRow {
                name,
                when: if day == Day::Tomorrow {
                    String::new()
                } else {
                    fresh_words(freshness(p, now))
                },
                price: if p.out {
                    w("rf_none_price")
                } else {
                    price(p.price)
                },
                yours: Some(f) == car_fuel && day != Day::Tomorrow,
            });
        }
    }
    let src = st.state().and_then(for_state);
    let mut v = StationView {
        id: id.to_string(),
        name: st.name.clone(),
        address: st.address.clone(),
        line,
        prices_title: w(if yesterday {
            "rf_yesterdays_prices"
        } else {
            "rf_prices"
        }),
        prices: rows,
        credit: src
            .as_ref()
            .map(|s| fill("rf_from", &[&w(s.name)]))
            .unwrap_or_default(),
        report: src
            .as_ref()
            .map(|s| s.report.to_string())
            .unwrap_or_default(),
        saved: crate::act::saved_id(k, id).is_some(),
        at: (st.lat, st.lon),
        ..StationView::default()
    };
    if let (Some(car), Some(fuel)) = (car.as_ref(), car_fuel) {
        let litres = car.fill_litres();
        if let Some(p) = mine
            .iter()
            .find(|p| p.fuel == fuel && p.day != Day::Tomorrow && !p.out)
            .filter(|_| litres > 0)
        {
            v.fill_label = fill("rf_fill_up_litres", &[&litres.to_string()]);
            v.fill_cost = dollars(sums::fill_cost(p.price, litres));
            if k.settings.bool("list.worth_the_drive") {
                if let Some(h) = here {
                    let r = k.settings.num("list.radius_km").max(2.0);
                    let near = crate::refresh::cheapest_near(&stations, &all, fuel, h, r, now);
                    if let (Some((cp, cname)), Some(d)) = (near, away) {
                        let cst = stations.iter().find(|s| s.name == cname);
                        let ckm = cst.map(|s| km(h.0, h.1, s.lat, s.lon)).unwrap_or(d);
                        let this = Option_ {
                            name: st.name.clone(),
                            price: p.price,
                            km: d,
                        };
                        let cheapest = Option_ {
                            name: cname,
                            price: cp,
                            km: ckm,
                        };
                        let uses = car.uses_l100.unwrap_or(8.0);
                        v.worth =
                            sums::worth_words(&this, &cheapest, litres, uses).unwrap_or_default();
                    }
                }
            }
        }
        let hist = k.history();
        let tz =
            jiff::tz::TimeZone::get(st.state().map(|s| s.zone()).unwrap_or("Australia/Brisbane"))
                .unwrap_or(jiff::tz::TimeZone::UTC);
        for back in (0..30).rev() {
            let t = now - back * DAY;
            if let Some(p) = hist.at(id, fuel, t) {
                let day = Timestamp::from_millisecond(t)
                    .map(|ts| ts.to_zoned(tz.clone()).strftime("%-d %b").to_string())
                    .unwrap_or_default();
                v.days.push((day, p as f64 / 10.0));
            }
        }
        let lo = v.days.iter().map(|d| d.1).fold(f64::INFINITY, f64::min);
        let hi = v.days.iter().map(|d| d.1).fold(f64::NEG_INFINITY, f64::max);
        if lo.is_finite() {
            v.low_high = fill("rf_low_high", &[&format!("{lo:.1}"), &format!("{hi:.1}")]);
        }
    }
    Some(v)
}

/// One plug row on a charger's screen.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlugRow {
    /// "CCS2".
    pub name: String,
    /// "DC fast · 4 plugs · fits your car".
    pub line: String,
    /// "350 kW".
    pub kw: String,
    /// Doesn't fit the car (greyed).
    pub grey: bool,
}

/// A charger (§5.7).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChargerView {
    /// Its id.
    pub id: String,
    /// The site's name.
    pub name: String,
    /// Network and address.
    pub address: String,
    /// "6.8 km away · Open 24 hours · 61c/kWh".
    pub line: String,
    /// The plugs.
    pub plugs: Vec<PlugRow>,
    /// "Family EV · 20% to 80%".
    pub car_line: String,
    /// "About 24 min".
    pub time: String,
    /// "46.2 kWh · about $28.18 · your car takes up to 175 kW…".
    pub detail: String,
    /// "Whether a plug is free right now is only in Evie's own app."
    pub live: String,
    /// The network's name for "Open the … app" ("" when none).
    pub network: String,
    /// The credit.
    pub credit: String,
    /// Saved.
    pub saved: bool,
    /// Where it is.
    pub at: (f64, f64),
    /// The fastest kW that fits, and the price (for the calculator).
    pub kw: f64,
    /// Tenths of a cent a kWh.
    pub price: Option<i64>,
}

/// A charger's screen.
pub fn charger(k: &Kept, id: &str, here: Option<(f64, f64)>) -> Option<ChargerView> {
    let sites = k.chargers();
    let s: &Site = sites.iter().find(|s| s.id == id)?;
    let car = k.current_car();
    let mut parts = Vec::new();
    if let Some(h) = here {
        parts.push(fill(
            "rf_away",
            &[&distance_words(km(h.0, h.1, s.lat, s.lon))],
        ));
    }
    if let Some(h) = s.hours.as_deref().filter(|h| !h.is_empty()) {
        parts.push(h.to_string());
    }
    parts.push(chargers::price_words(s));
    let plugs = s
        .connections
        .iter()
        .map(|c| {
            let fits = car.as_ref().is_some_and(|car| car.takes(c.plug));
            let kind = w(if c.plug.dc() { "rf_dc_fast" } else { "rf_ac" });
            let count = if c.count == 1 {
                w("rf_one_plug")
            } else {
                fill("rf_plugs", &[&c.count.to_string()])
            };
            let fit = w(if fits {
                "rf_fits_your_car"
            } else {
                "rf_not_for_your_car"
            });
            PlugRow {
                name: c.plug.name().to_string(),
                line: format!("{kind} · {count} · {fit}"),
                kw: c.kw.map(|k| format!("{} kW", trim(k))).unwrap_or_default(),
                grey: car.is_some() && !fits,
            }
        })
        .collect();
    let (from, to, _, _) = k.state.calc;
    let mut v = ChargerView {
        id: id.to_string(),
        name: s.name.clone(),
        address: [s.network.as_str(), s.address.as_str()]
            .iter()
            .filter(|x| !x.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" · "),
        line: parts.join(" · "),
        plugs,
        live: if s.network.is_empty() {
            w("rf_live_unknown")
        } else {
            fill("rf_live_in_app", &[&s.network])
        },
        network: s.network.clone(),
        credit: s.credit(),
        saved: crate::act::saved_id(k, id).is_some(),
        at: (s.lat, s.lon),
        kw: s.top_kw(),
        price: s.price,
        ..ChargerView::default()
    };
    if let Some(car) = car.as_ref() {
        v.car_line = fill(
            "rf_car_from_to",
            &[&car.name, &from.to_string(), &to.to_string()],
        );
        if let Some((plug, r)) = chargers::charge_for(s, car, from, to) {
            v.time = time_words(r.minutes);
            let c = Charge {
                battery_kwh: car.battery_kwh.unwrap_or(0.0),
                from,
                to,
                charger_kw: v.kw,
                car_kw: if plug.dc() {
                    car.dc_kw.unwrap_or(0.0)
                } else {
                    car.ac_kw.unwrap_or(7.0)
                },
                dc: plug.dc(),
                price: s.price,
            };
            let (a, b) = charge_lines(&c, &r);
            v.detail = format!("{a} · {b}");
            if let Some((_, kw)) = s.top_for(car) {
                v.kw = kw;
            }
        }
    }
    Some(v)
}

/// The charge calculator's result (§5.8): (time, "46.2 kWh added · about $28.18", the top-speed line).
pub fn calc(c: &Charge) -> (String, String, String) {
    let r = charge(c);
    let (a, b) = charge_lines(c, &r);
    (time_words(r.minutes), a, b)
}

/// One section of Saved (§5.11): its label and cards.
pub fn saved(
    k: &Kept,
    fuel: Fuel,
    here: Option<(f64, f64)>,
    search: &str,
    now: i64,
) -> Vec<(String, Vec<Card>)> {
    let stations = k.stations();
    let prices = k.prices();
    let sites = k.chargers();
    let hist = k.history();
    let car = k.current_car();
    let words: Vec<String> = search.split_whitespace().map(str::to_lowercase).collect();
    let matches = |name: &str| {
        let n = name.to_lowercase();
        words.iter().all(|w| n.contains(w))
    };
    let (from, to, _, _) = k.state.calc;
    let mut st_cards = Vec::new();
    let mut ch_cards = Vec::new();
    let mut pl_cards = Vec::new();
    let radius = k.settings.num("list.radius_km").max(2.0);
    for p in k.places().into_iter().filter(|p| matches(&p.name)) {
        match p.kind {
            PlaceType::Station => {
                let sid = p.source_ids.first().cloned().unwrap_or_default();
                let st = stations.iter().find(|s| s.id == sid);
                let pr = prices
                    .iter()
                    .find(|x| x.station == sid && x.fuel == fuel && x.day != Day::Tomorrow);
                let d = match (st, here) {
                    (Some(s), Some(h)) => line2(km(h.0, h.1, s.lat, s.lon), s.hours.as_deref()),
                    (Some(s), None) => s.hours.clone().unwrap_or_default(),
                    _ => String::new(),
                };
                st_cards.push(Card {
                    id: sid.clone(),
                    initial: st.map(|s| s.initial()).unwrap_or_default(),
                    name: p.name.clone(),
                    line2: d,
                    line3: hist
                        .since_yesterday(&sid, fuel, now)
                        .map(change_words)
                        .unwrap_or_default(),
                    big: pr
                        .filter(|x| !x.out)
                        .map(|x| price(x.price))
                        .unwrap_or_else(|| w("rf_none_price")),
                    small: w("rf_c_per_l"),
                    grey: pr.is_none_or(|x| x.out),
                    lat: st.map(|s| s.lat).unwrap_or(0.0),
                    lon: st.map(|s| s.lon).unwrap_or(0.0),
                    ..Card::default()
                });
            }
            PlaceType::Charger => {
                let sid = p.source_ids.first().cloned().unwrap_or_default();
                let s = sites.iter().find(|s| s.id == sid || s.ids.contains(&sid));
                let time = match (s, car.as_ref()) {
                    (Some(s), Some(c)) => chargers::charge_for(s, c, from, to)
                        .map(|(_, r)| time_words(r.minutes))
                        .unwrap_or_default(),
                    _ => String::new(),
                };
                ch_cards.push(Card {
                    id: s.map(|s| s.id.clone()).unwrap_or(sid),
                    initial: s.map(|s| s.initial()).unwrap_or_default(),
                    name: p.name.clone(),
                    line2: s.map(chargers::price_words).unwrap_or_default(),
                    line3: time,
                    big: s.map(|s| trim(s.top_kw())).unwrap_or_default(),
                    small: "kW".into(),
                    lat: s.map(|s| s.lat).unwrap_or(0.0),
                    lon: s.map(|s| s.lon).unwrap_or(0.0),
                    ..Card::default()
                });
            }
            PlaceType::Place => {
                let (Some(lat), Some(lon)) = (p.lat, p.lon) else {
                    continue;
                };
                let best = crate::refresh::cheapest_near(
                    &stations,
                    &prices,
                    fuel,
                    (lat, lon),
                    radius,
                    now,
                );
                pl_cards.push(Card {
                    id: p.id.clone(),
                    initial: p.name.chars().next().map(String::from).unwrap_or_default(),
                    name: p.name.clone(),
                    line2: match &best {
                        Some((pr, _)) => fill(
                            "rf_cheapest_within",
                            &[fuel.name(), &trim(radius), &price(*pr)],
                        ),
                        None => String::new(),
                    },
                    line3: best.map(|b| b.1).unwrap_or_default(),
                    lat,
                    lon,
                    ..Card::default()
                });
            }
        }
    }
    let mut out = Vec::new();
    for (key, v) in [
        ("rf_saved_stations", st_cards),
        ("rf_saved_chargers", ch_cards),
        ("rf_saved_places", pl_cards),
    ] {
        if !v.is_empty() {
            out.push((w(key), v));
        }
    }
    out
}

/// Trends (§5.12).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TrendsView {
    /// Average today, Cheapest today, 30-day low: (value, label).
    pub numbers: Vec<(String, String)>,
    /// The chart's days.
    pub days: Vec<plenty_ui::band::Day>,
    /// Average by brand today: (brand, price, "4 stations").
    pub brands: Vec<(String, String, String)>,
    /// "What prices did, from Queensland's fuel price reporting. Not a forecast."
    pub footer: String,
    /// "History on this phone since 15 December 2026" ("" with a server's history).
    pub since: String,
}

/// Trends for a fuel in the stations within `radius_km` of `at`, over `days`.
pub fn trends(
    k: &Kept,
    fuel: Fuel,
    at: (f64, f64),
    radius_km: f64,
    days: i64,
    now: i64,
    zone: &str,
) -> TrendsView {
    let stations = k.stations();
    let hist = k.history();
    let near: Vec<&Station> = stations
        .iter()
        .filter(|s| km(at.0, at.1, s.lat, s.lon) <= radius_km)
        .collect();
    let ids: Vec<String> = near.iter().map(|s| s.id.clone()).collect();
    let tz = jiff::tz::TimeZone::get(zone).unwrap_or(jiff::tz::TimeZone::UTC);
    let mut v = TrendsView::default();
    let mut low30: Option<i64> = None;
    for back in (0..days.max(1)).rev() {
        let t = now - back * DAY;
        let Some(d) = hist.day(&ids, fuel, t) else {
            continue;
        };
        if back < 30 {
            low30 = Some(low30.map_or(d.low, |l| l.min(d.low)));
        }
        let when = Timestamp::from_millisecond(t)
            .map(|ts| ts.to_zoned(tz.clone()).strftime("%-d %b").to_string())
            .unwrap_or_default();
        v.days.push(plenty_ui::band::Day {
            when,
            main: d.average as f64 / 10.0,
            low: d.low as f64 / 10.0,
            high: d.high as f64 / 10.0,
            second: Some(d.low as f64 / 10.0),
        });
    }
    let today = hist.day(&ids, fuel, now);
    v.numbers = vec![
        (
            today
                .as_ref()
                .map(|d| price(d.average))
                .unwrap_or_else(|| "–".into()),
            w("rf_average_today"),
        ),
        (
            today
                .as_ref()
                .map(|d| price(d.low))
                .unwrap_or_else(|| "–".into()),
            w("rf_cheapest_today"),
        ),
        (
            low30.map(price).unwrap_or_else(|| "–".into()),
            w("rf_low_30"),
        ),
    ];
    let todays: Vec<(String, i64)> = near
        .iter()
        .filter_map(|s| Some((s.brand.clone(), hist.at(&s.id, fuel, now)?)))
        .filter(|(b, _)| !b.is_empty())
        .collect();
    v.brands = by_brand(&todays)
        .into_iter()
        .map(|(b, p, n)| {
            let count = if n == 1 {
                w("rf_one_station")
            } else {
                fill("rf_stations", &[&n.to_string()])
            };
            (b, price(p), count)
        })
        .collect();
    let mut states: Vec<String> = near
        .iter()
        .filter_map(|s| s.state())
        .filter_map(for_state)
        .map(|s| w(s.name))
        .collect();
    states.sort();
    states.dedup();
    v.footer = fill("rf_trends_footer", &[&states.join(", ")]);
    if let Some(first) = hist.rows().iter().map(|c| c.from).min() {
        let d = Timestamp::from_millisecond(first)
            .map(|ts| ts.to_zoned(tz.clone()).strftime("%-d %B %Y").to_string())
            .unwrap_or_default();
        v.since = fill("rf_history_since", &[&d]);
    }
    v
}

/// Fill-ups (§5.13).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FillupsView {
    /// This month, L/100 km (or kWh/100 km), Per km: (value, unit, label).
    pub numbers: Vec<(String, String, String)>,
    /// Month labels, each with its cards: (id, place, line2, line3, total, what).
    pub months: Vec<(String, Vec<[String; 6]>)>,
}

/// Fill-ups for one car ("" for all cars), newest first.
pub fn fillups_view(k: &Kept, car: &str, search: &str, now: i64, zone: &str) -> FillupsView {
    let tz = jiff::tz::TimeZone::get(zone).unwrap_or(jiff::tz::TimeZone::UTC);
    let cars = k.cars();
    let mut all: Vec<_> = k
        .fillups()
        .into_iter()
        .filter(|f| car.is_empty() || f.car == car)
        .filter(|f| {
            let n = f.place_name.to_lowercase();
            search
                .split_whitespace()
                .all(|w| n.contains(&w.to_lowercase()))
        })
        .collect();
    all.sort_by_key(|f| std::cmp::Reverse(fillups::when(f).map(|z| z.timestamp())));
    let today = Timestamp::from_millisecond(now)
        .map(|t| t.to_zoned(tz.clone()).date())
        .unwrap_or(jiff::civil::date(2026, 1, 1));
    let month = fillups::this_month(&all, today, &tz);
    let mut v = FillupsView::default();
    v.numbers.push((
        dollars(fillups::spent(&month)),
        String::new(),
        w("rf_this_month"),
    ));
    let ev = !car.is_empty()
        && cars
            .iter()
            .find(|c| c.id == car)
            .is_some_and(|c| !c.runs_on.fuel());
    let kind = if ev { FillType::Charge } else { FillType::Fuel };
    let per100 = if car.is_empty() {
        None
    } else {
        fillups::average(&fillups::in_order(&all, car, kind))
    };
    v.numbers.push((
        per100
            .map(|x| format!("{x:.1}"))
            .unwrap_or_else(|| "–".into()),
        w(if ev { "rf_kwh_100" } else { "rf_l_100" }),
        w(if ev { "rf_use_ev" } else { "rf_use_fuel" }),
    ));
    v.numbers.push((
        fillups::cost_per_km(&all)
            .map(|t| format!("{}c", trim(t as f64 / 10.0)))
            .unwrap_or_else(|| "–".into()),
        String::new(),
        w("rf_per_km"),
    ));
    let per: std::collections::HashMap<String, (i64, f64)> = cars
        .iter()
        .flat_map(|c| {
            [FillType::Fuel, FillType::Charge]
                .into_iter()
                .flat_map(|t| fillups::consumption(&fillups::in_order(&all, &c.id, t)))
                .collect::<Vec<_>>()
        })
        .map(|(id, kmv, x)| (id, (kmv, x)))
        .collect();
    for f in &all {
        let z = fillups::when(f);
        let label = z
            .as_ref()
            .map(|z| z.strftime("%B %Y").to_string())
            .unwrap_or_default();
        let day = z
            .as_ref()
            .map(|z| z.strftime("%A %-d %B").to_string())
            .unwrap_or_default();
        let unit = if f.kind == FillType::Charge {
            "kWh"
        } else {
            "L"
        };
        let at = if f.kind == FillType::Charge {
            per_kwh(f.price)
        } else {
            // with its unit ("190.0c/L"; it read "190.0")
            format!("{}c/L", price(f.price))
        };
        let line2 = format!("{day} · {} {unit} at {at}", refuel::money::amount(f.amount));
        let line3 = per
            .get(&f.id)
            .map(|(kmv, x)| {
                fill(
                    "rf_since_last",
                    &[
                        &kmv.to_string(),
                        &format!("{x:.1}"),
                        if f.kind == FillType::Charge {
                            "kWh"
                        } else {
                            "L"
                        },
                    ],
                )
            })
            .unwrap_or_default();
        let what = if f.kind == FillType::Charge {
            w("rf_charge")
        } else {
            cars.iter()
                .find(|c| c.id == f.car)
                .and_then(|c| c.fuel)
                .map(|x| x.name().to_string())
                .unwrap_or_default()
        };
        let card = [
            f.id.clone(),
            f.place_name.clone(),
            line2,
            line3,
            dollars(f.total),
            what,
        ];
        match v.months.last_mut() {
            Some((l, cards)) if *l == label => cards.push(card),
            _ => v.months.push((label, vec![card])),
        }
    }
    v
}

/// The Cheapest nearby widget (§5.16).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CheapestWidget {
    /// "Cheapest U91 nearby".
    pub title: String,
    /// The card's third line (age, fill-up).
    pub age: String,
    /// The price.
    pub price: String,
    /// Station and distance.
    pub station: String,
    /// The next two: (name, price).
    pub more: Vec<(String, String)>,
}

/// Works out the Cheapest nearby widget: near Home, else where Refuel was last opened.
pub fn cheapest_widget(k: &Kept, now: i64) -> Option<CheapestWidget> {
    let fuel = k.main_car().and_then(|c| c.fuel).unwrap_or(Fuel::U91);
    let at = k
        .labelled("home")
        .and_then(|p| Some((p.lat?, p.lon?)))
        .or(k.state.last_at)?;
    let wh = Where {
        at,
        radius_km: k.settings.num("list.radius_km").max(2.0),
        search: String::new(),
        now,
    };
    let (_, mut cards) = nearby_fuel(k, fuel, &wh);
    cards.retain(|c| !c.grey);
    cards.sort_by(|a, b| a.big.cmp(&b.big));
    let first = cards.first()?;
    let rest = cards
        .iter()
        .skip(1)
        .take(2)
        .map(|c| (c.name.clone(), c.big.clone()))
        .collect();
    Some(CheapestWidget {
        title: fill("rf_widget_cheapest", &[fuel.name()]),
        age: first.line3.clone(),
        price: first.big.clone(),
        station: format!("{} · {}", first.name, first.line2),
        more: rest,
    })
}

/// The Saved stations widget (§5.16): up to 5 (name, price, change).
pub fn saved_widget(k: &Kept, now: i64) -> Vec<(String, String, String)> {
    let fuel = k.main_car().and_then(|c| c.fuel).unwrap_or(Fuel::U91);
    saved(k, fuel, None, "", now)
        .into_iter()
        .filter(|(_, v)| !v.is_empty())
        .flat_map(|(_, v)| v)
        .take(5)
        .map(|c| (c.name, c.big, c.line3))
        .collect()
}

/// Whether a record is one Refuel shows in the bin (every kind but unknown ones).
pub fn bin_line(r: &Record) -> (String, String) {
    match r {
        Record::Car(c) => (c.name.clone(), w("rf_bin_car")),
        Record::Place(p) => (p.name.clone(), w("rf_bin_saved")),
        Record::Discount(d) => (d.name.clone(), w("rf_bin_discount")),
        Record::Alert(a) => (a.name.clone(), w("rf_bin_alert")),
        Record::Fillup(f) => (f.place_name.clone(), w("rf_bin_fillup")),
        Record::Other(_) => (String::new(), String::new()),
    }
}

/// The sources this phone knows of, for About's credits.
pub fn credits() -> Vec<String> {
    let mut v: Vec<String> = fuel_sources().iter().map(|s| w(s.credit)).collect();
    v.extend(
        [
            "rf_credit_osm",
            "rf_credit_ocm",
            "rf_credit_gov",
            "rf_credit_openfreemap",
        ]
        .iter()
        .map(|k| w(k)),
    );
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use refuel::fuel::RunsOn;
    use refuel::model::Fillup;

    fn kept() -> (tempfile::TempDir, Kept) {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::open(dir.path()).unwrap();
        let st = |id: &str, name: &str, lat: f64| Station {
            id: id.into(),
            state: "qld".into(),
            brand: "United".into(),
            name: name.into(),
            lat,
            lon: 146.8,
            ..Station::default()
        };
        k.cache(
            crate::keep::cache::STATIONS,
            &vec![
                st("qld:1", "United Condon", -19.25),
                st("qld:2", "Puma Aitkenvale", -19.26),
            ],
        )
        .unwrap();
        let p = |s: &str, v| Price {
            station: s.into(),
            fuel: Fuel::U91,
            price: v,
            at: 1_000,
            day: Day::Today,
            out: false,
        };
        k.cache(
            crate::keep::cache::PRICES,
            &vec![p("qld:1", 1929), p("qld:2", 1969)],
        )
        .unwrap();
        (dir, k)
    }

    #[test]
    fn nearby_tags_the_cheapest_and_the_bar_shows_the_chosen() {
        let (_d, mut k) = kept();
        let car = Car {
            name: "Family hybrid".into(),
            runs_on: RunsOn::Petrol,
            fuel: Some(Fuel::U91),
            tank_l: Some(55),
            ..Car::default()
        };
        k.put("c1", &Record::Car(car), 1).unwrap();
        let wh = Where {
            at: (-19.25, 146.8),
            radius_km: 5.0,
            search: String::new(),
            now: 60_000,
        };
        let (line, cards) = nearby_fuel(&k, Fuel::U91, &wh);
        assert!(!line.is_empty());
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].big, "192.9");
        assert_eq!(cards[0].tag, 1);
        assert!(cards[0].line3.contains("$"));
        assert_eq!(pins(&cards).iter().filter(|p| p.4).count(), 1);
        crate::act::choose(&mut k, "lpg", true);
        let (bar, menu) = fuel_bar(&k, 3);
        assert_eq!(bar[0].id, "lpg");
        assert!(bar[0].chosen);
        assert!(menu.iter().any(|c| c.id == "charging" && c.bolt));
        let v = station(&k, "qld:2", Some((-19.25, 146.8)), 60_000).unwrap();
        assert_eq!(v.prices.len(), 1);
        assert!(v.prices[0].yours);
        assert!(v.worth.contains("United Condon"), "{}", v.worth);
        assert!(v.credit.contains("Queensland"));
    }

    #[test]
    fn fillups_group_by_month() {
        let (_d, k) = kept();
        let f = |id: &str, at: &str, total| Fillup {
            id: id.into(),
            car: "c1".into(),
            place_name: "United Condon".into(),
            at: at.into(),
            amount: 41_200,
            price: 1929,
            total,
            ..Fillup::default()
        };
        k.put(
            "f1",
            &Record::Fillup(f(
                "f1",
                "2026-12-09T07:40:00+10:00[Australia/Brisbane]",
                7947,
            )),
            1,
        )
        .unwrap();
        k.put(
            "f2",
            &Record::Fillup(f(
                "f2",
                "2026-11-20T07:40:00+10:00[Australia/Brisbane]",
                7000,
            )),
            1,
        )
        .unwrap();
        let v = fillups_view(&k, "", "", 1_797_382_800_000, "Australia/Brisbane");
        assert_eq!(v.months.len(), 2);
        assert_eq!(v.months[0].0, "December 2026");
        assert_eq!(v.numbers[0].0, "$79.47");
        let t = trends(
            &k,
            Fuel::U91,
            (-19.25, 146.8),
            5.0,
            30,
            60_000,
            "Australia/Brisbane",
        );
        assert_eq!(t.numbers.len(), 3);
    }
}
