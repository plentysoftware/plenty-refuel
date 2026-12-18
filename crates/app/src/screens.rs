//! Refuel's own screens beside the tabs (design handover §5): the map's pins and card, a station, a charger, the
//! charge calculator, a state's page on Fuel data, the forms (a car, a fill-up, an alert, a discount, a state's key),
//! first open's steps, the bin, and Settings rows that are Refuel's own lists.

use plenty_ui::settings::{make, Row};
use refuel::fuel::{Choice, Fuel, Plug, RunsOn};
use refuel::model::{trim, Alert, AlertKind, Car, Discount, FillType, Fillup, PlaceType, Record};
use refuel::money::{parse_price, per_kwh, price};
use refuel_logic::keep::Kept;
use refuel_logic::phone::key_name;
use refuel_logic::views::{self, Card};
use refuel_logic::{act, fill, pages, w};
use slint::SharedString;

use crate::{
    model, refresh, say, screen, show_settings, strings, tab, AppPhone, BinItem, FormField,
    PageItem, RefuelWindow, Ui,
};

/// What screen 7 shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum PageKind {
    /// Nothing yet.
    #[default]
    None,
    /// A station (its id).
    Station(String),
    /// A charger site (its id).
    Charger(String),
    /// The charge calculator.
    Calc,
    /// A state's page on Fuel data.
    State(String),
}

/// One field of a form.
#[derive(Debug, Clone, Default)]
pub struct Field {
    kind: i32,
    key: String,
    label: String,
    value: String,
    hint: String,
    options: Vec<String>,
    chosen: i32,
}

/// The form on screen 8.
#[derive(Debug, Clone, Default)]
pub struct Form {
    /// `car`, `fillup`, `alert`, `discount`, `key:<state>`, `first`.
    kind: String,
    /// The record being changed.
    edit: Option<String>,
    fields: Vec<Field>,
    changed: bool,
}

const TEXT: i32 = 0;
const NUMBER: i32 = 1;
const CHIPS: i32 = 2;
const SWITCH: i32 = 3;
const NOTE: i32 = 4;
const SEGMENTED: i32 = 5;
/// Kept in the form, not shown.
const HIDDEN: i32 = 7;
/// A date and a time, each picked with Plenty Core's pickers (value `2026-12-09 07:40`).
const PICK: i32 = 6;

fn field(kind: i32, key: &str, label: &str, value: &str) -> Field {
    Field {
        kind,
        key: key.into(),
        label: label.into(),
        value: value.into(),
        ..Field::default()
    }
}

fn chips(key: &str, label: &str, options: Vec<String>, chosen: usize) -> Field {
    Field {
        kind: CHIPS,
        key: key.into(),
        label: label.into(),
        options,
        chosen: chosen as i32,
        ..Field::default()
    }
}

fn item(kind: i32, id: &str, title: &str, line: &str, value: &str) -> PageItem {
    PageItem {
        kind,
        id: id.into(),
        title: title.into(),
        line: line.into(),
        value: value.into(),
        chosen: false,
    }
}

/// Make it yours' widget rows (§7.13).
pub fn widget_rows() -> Vec<Row> {
    vec![
        make::action(
            &w("rf_add_widget_cheapest"),
            None,
            "rf_widget_cheapest",
            None,
            false,
        ),
        make::action(
            &w("rf_add_widget_saved"),
            None,
            "rf_widget_saved",
            None,
            false,
        ),
        make::note(&w("rf_shortcuts_line")),
    ]
}

/// Privacy and security › Going online (§7.14): a switch each.
pub fn online_rows(k: &Kept) -> Vec<Row> {
    let t = |title: &str, key: &'static str| {
        make::toggle(&w(title), None, key, k.settings.bool(key), None)
    };
    vec![
        t("rf_online_connect", "online.connect"),
        t("rf_online_qld", "online.qld"),
        t("rf_online_nsw", "online.nsw"),
        t("rf_online_wa", "online.wa"),
        t("rf_online_sa", "online.sa"),
        t("rf_online_vic", "online.vic"),
        t("rf_online_ocm", "online.ocm"),
        t("rf_online_osm", "online.osm"),
        t("rf_online_tiles", "online.tiles"),
    ]
}

/// The map (§5.2): opened under the screen, its pins, the chosen pin's card.
pub fn show_map(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, cards: &[Card]) {
    let dark = phone.phone_dark() || st.k.settings.text("map.style") == "dark";
    let tiles = plenty_ui::pins::Tiles::OpenFreeMap;
    win.set_map_credit(plenty_ui::pins::credit(&tiles).into());
    if !st.map_open {
        let at = st
            .view
            .as_ref()
            .map(|v| ((v.south + v.north) / 2.0, (v.west + v.east) / 2.0))
            .or_else(|| st.at())
            .unwrap_or((-27.47, 153.03));
        // the household's own map first (Plenty Connect's maps), then OpenFreeMap when allowed
        let style = phone.map_style(
            st.k.settings.text("map.style") != "light" && dark,
            st.k.settings.bool("online.tiles"),
        );
        phone.map_open(&style, at, 13.0);
        phone.map_me(st.here);
        st.map_open = true;
    }
    let pins: Vec<plenty_ui::pins::Pin> = views::pins(cards)
        .into_iter()
        .map(|(id, label, lat, lon, best)| {
            let p = plenty_ui::pins::Pin::new(&id, lat, lon, &label);
            if best {
                p.best()
            } else {
                p
            }
        })
        .collect();
    let chosen = (!st.pin.is_empty()).then_some(st.pin.as_str());
    phone.map_pins(&plenty_ui::pins::geojson(&pins, chosen));
    match cards.iter().find(|c| c.id == st.pin) {
        Some(c) => {
            win.set_map_card(crate::card(c));
            win.set_map_card_shown(true);
        }
        None => win.set_map_card_shown(false),
    }
}

/// A line from the map.
pub fn map_event(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, line: &str) {
    use plenty_ui::pins::MapEvent;
    match MapEvent::from_line(line) {
        Some(MapEvent::Ready) | Some(MapEvent::Cluster) => {}
        Some(MapEvent::Pin(id)) => {
            st.pin = id;
            crate::show_tab(win, st, phone);
        }
        Some(MapEvent::Empty) => {
            st.pin.clear();
            win.set_map_card_shown(false);
        }
        Some(MapEvent::Moved(v)) => st.view = Some(v),
        Some(MapEvent::Failed(words)) => say(win, &words, false),
        None => {}
    }
}

/// Go to my location: asks for location the first time it's needed (§5.10), never in the background.
pub fn locate(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if !phone.location_allowed() {
        phone.ask("location");
        return;
    }
    st.here = phone.here();
    match st.here {
        Some(h) => {
            st.k.state.last_at = Some(h);
            let _ = st.k.save();
            phone.map_me(Some(h));
            phone.map_go(h, 14.0);
            crate::show_tab(win, st, phone);
        }
        None => say(win, &w("rf_no_location_yet"), false),
    }
}

/// Trends (§5.12).
pub fn show_trends(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let fuel = act::chosen(&st.k).fuel().unwrap_or(Fuel::U91);
    let area = st.k.settings.text("trends.area");
    let labelled =
        st.k.labelled(if area == "work" { "work" } else { "home" })
            .and_then(|p| Some((p.lat?, p.lon?)));
    let place = labelled.or_else(|| st.at());
    let (label, days) = crate::PERIODS
        .get(st.period)
        .copied()
        .unwrap_or(("rf_30_days", 30));
    // "of Home" only when there is a Home (it said so with none saved: the phone check of 18 Dec)
    win.set_pills(strings(vec![
        fill(
            match (labelled.is_some(), area == "work") {
                (true, true) => "rf_within_of_work",
                (true, false) => "rf_within_of_home",
                _ => "rf_within",
            },
            &[&trim(st.radius())],
        ),
        w(label),
    ]));
    let Some(at) = place else {
        win.set_empty_line(w("rf_no_place").into());
        win.set_empty_button(w("rf_allow_location").into());
        win.set_empty_second(w("rf_save_home").into());
        return;
    };
    let t = views::trends(
        &st.k,
        fuel,
        at,
        st.radius(),
        days,
        phone.now(),
        &phone.zone(),
    );
    win.set_numbers(model(
        t.numbers
            .iter()
            .map(|(n, l)| crate::NumberItem {
                number: n.clone().into(),
                label: l.clone().into(),
            })
            .collect(),
    ));
    let b =
        plenty_ui::band::band_chart(&w("rf_average"), &w("rf_cheapest_station"), &t.days, &|v| {
            format!("{v:.1}")
        });
    show_band(win, &b);
    win.set_band_main_name(w("rf_average").into());
    win.set_band_second_name(w("rf_cheapest_station").into());
    let mut items = vec![item(0, "", &w("rf_by_brand"), "", "")];
    items.extend(t.brands.iter().map(|(b, p, n)| item(6, "", b, n, p)));
    items.push(item(2, "", &t.footer, "", ""));
    if !t.since.is_empty() {
        items.push(item(2, "", &t.since, "", ""));
    }
    win.set_tab_items(model(items));
}

fn show_band(win: &RefuelWindow, b: &plenty_ui::band::Band) {
    win.set_band_main(b.main.clone().into());
    win.set_band_band(b.band.clone().into());
    win.set_band_second(b.second.clone().into());
    win.set_band_high(b.high.clone().into());
    win.set_band_low(b.low.clone().into());
    win.set_band_spoken(b.spoken.clone().into());
}

/// Fill-ups (§5.13).
pub fn show_fillups(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, search: &str) {
    let cars = st.k.cars();
    let mut pills: Vec<String> = cars.iter().map(|c| c.name.clone()).collect();
    pills.push(w("rf_all_cars"));
    let chosen = cars
        .iter()
        .position(|c| c.id == st.fill_car)
        .unwrap_or(cars.len());
    win.set_pills(strings(pills));
    win.set_pill_chosen(chosen as i32);
    let v = views::fillups_view(&st.k, &st.fill_car, search, phone.now(), &phone.zone());
    win.set_numbers(model(
        v.numbers
            .iter()
            .map(|(n, _, l)| crate::NumberItem {
                number: n.clone().into(),
                label: l.clone().into(),
            })
            .collect(),
    ));
    win.set_units(strings(
        v.numbers.iter().map(|(_, u, _)| u.clone()).collect(),
    ));
    let mut all = Vec::new();
    for (label, cards) in &v.months {
        all.push(crate::label_card(label));
        for [id, place, l2, l3, total, what] in cards {
            all.push(crate::CardData {
                id: format!("fillup:{id}").into(),
                initial: place
                    .chars()
                    .next()
                    .map(String::from)
                    .unwrap_or_default()
                    .into(),
                name: place.clone().into(),
                line2: l2.clone().into(),
                line3: l3.clone().into(),
                big: total.clone().into(),
                small: what.clone().into(),
                ..crate::CardData::default()
            });
        }
    }
    win.set_cards(model(all));
    win.set_empty_line(w("rf_fillups_empty").into());
    win.set_empty_button(w("rf_add_fillup").into());
}

/// A pill under the bar: the car, the area (Nearby); the area and period (Trends); a car (Fill-ups).
pub fn pill_tapped(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, i: usize) {
    let t = win.get_tab();
    let cars = st.k.cars();
    match t {
        tab::NEARBY => {
            let has_car = st.k.current_car().is_some();
            if has_car && i == 0 {
                if cars.len() > 1 && st.k.settings.bool("cars.switch_on_nearby") {
                    let now = st.k.current_car().map(|x| x.id).unwrap_or_default();
                    let charging = act::chosen(&st.k).charging();
                    st.choosing = "car".into();
                    win.set_choice_title(w("rf_choose_car").into());
                    win.set_choice_options(strings(
                        cars.iter().map(|c| c.pill(charging)).collect(),
                    ));
                    win.set_choice_index(cars.iter().position(|c| c.id == now).unwrap_or(0) as i32);
                    win.set_dialog(1);
                    return;
                }
                // one car (or switching off): the car's own page, so the chip always does something
                if let Some(c) = st.k.current_car() {
                    open_form(win, st, phone, "car", Some(&c.id));
                    return;
                }
            } else {
                st.choosing = "radius".into();
                win.set_choice_title(w("rf_search_within").into());
                win.set_choice_options(strings(
                    [2, 5, 10, 20].iter().map(|k| format!("{k} km")).collect(),
                ));
                let now = [2.0, 5.0, 10.0, 20.0]
                    .iter()
                    .position(|k| *k == st.radius())
                    .unwrap_or(1);
                win.set_choice_index(now as i32);
                win.set_dialog(1);
                return;
            }
        }
        tab::TRENDS => {
            if i == 1 {
                st.period = (st.period + 1) % crate::PERIODS.len();
            } else {
                let next = if st.k.settings.text("trends.area") == "work" {
                    "home"
                } else {
                    "work"
                };
                act::set(&mut st.k, phone, "trends.area", serde_json::json!(next));
            }
        }
        tab::FILLUPS => {
            st.fill_car = cars.get(i).map(|c| c.id.clone()).unwrap_or_default();
        }
        _ => {}
    }
    crate::show_tab(win, st, phone);
}

/// A pending choice that isn't a setting.
pub fn chose(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, i: i32) {
    let what = std::mem::take(&mut st.choosing);
    if i < 0 {
        return;
    }
    if let Some(f) = what
        .strip_prefix("form:")
        .and_then(|f| f.parse::<usize>().ok())
    {
        form_set(win, st, f, None, Some(i as usize));
        return;
    }
    if what == "radius" {
        if let Some(km) = [2, 5, 10, 20].get(i as usize) {
            act::set(&mut st.k, phone, "list.radius_km", serde_json::json!(km));
        }
    }
    if let Some(label) = what.strip_prefix("place:") {
        set_place(win, st, phone, label, i);
        return;
    }
    if what == "car" {
        if let Some(c) = st.k.cars().get(i as usize) {
            st.k.state.car = c.id.clone();
            let _ = st.k.save();
        }
    }
    crate::show_tab(win, st, phone);
}

fn place_name(label: &str) -> String {
    w(if label == "home" {
        "rf_home"
    } else {
        "rf_work"
    })
}

/// Home or Work set one of three ways (Settings › Map and list › Home and Work): 0 where the phone is, 1 the middle
/// of the map as last seen, 2 a place searched for on the phone (Map's own search; nothing typed is sent).
pub fn set_place(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, label: &str, how: i32) {
    let name = place_name(label);
    match how {
        0 => match phone.here() {
            Some((lat, lon)) => {
                let _ = act::save_place(&mut st.k, phone, &name, Some(label), lat, lon);
                say(win, &fill("rf_place_set", &[&name]), false);
            }
            None => phone.ask("location"),
        },
        1 => match st.view {
            Some(v) => {
                let (lat, lon) = ((v.south + v.north) / 2.0, (v.west + v.east) / 2.0);
                let _ = act::save_place(&mut st.k, phone, &name, Some(label), lat, lon);
                say(win, &fill("rf_place_set_map", &[&name]), false);
            }
            None => say(win, &w("rf_place_open_map"), false),
        },
        _ => {
            st.place_for = label.to_string();
            win.set_link_title(w("rf_place_search").into());
            win.set_link_hint(w("rf_place_search_hint").into());
            win.set_link_text(SharedString::new());
            win.set_link_problem(SharedString::new());
            win.set_dialog(8);
            return;
        }
    }
    show_settings(win, st, phone);
}

/// The place search's Use: the best match on the phone becomes Home or Work.
pub fn place_searched(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str) {
    let saved: Vec<(String, f64, f64)> =
        st.k.places()
            .into_iter()
            .filter_map(|p| Some((p.name.clone(), p.lat?, p.lon?)))
            .collect();
    let Some(f) = refuel::find::place(text, &saved, &st.k.stations()) else {
        win.set_link_problem(w("rf_place_not_found").into());
        return;
    };
    let label = std::mem::take(&mut st.place_for);
    let name = place_name(&label);
    win.set_dialog(0);
    let _ = act::save_place(&mut st.k, phone, &name, Some(&label), f.lat, f.lon);
    say(win, &fill("rf_place_set_found", &[&name, &f.name]), false);
    show_settings(win, st, phone);
}

fn go_page(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, kind: PageKind) {
    let from = win.get_screen();
    if from != screen::PAGE || st.page != kind {
        st.back_to.push((from, st.page.clone()));
    }
    st.page = kind;
    win.set_screen(screen::PAGE);
    if st.map_open {
        phone.map_close();
        st.map_open = false;
    }
    show_page(win, st, phone);
}

/// A card was tapped: a station, a charger, a fill-up (its form), or a saved place (Nearby there).
pub fn card_tapped(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if !st.selected.is_empty() && win.get_tab() == tab::SAVED && win.get_screen() == screen::TABS {
        if st.selected.iter().any(|s| s == id) {
            st.selected.retain(|s| s != id);
        } else {
            st.selected.push(id.to_string());
        }
        crate::show_tab(win, st, phone);
        return;
    }
    if let Some(f) = id.strip_prefix("fillup:") {
        open_form(win, st, phone, "fillup", Some(f));
        return;
    }
    // on a tablet or sideways a station or charger shows beside the list (Plenty Core 0.33.0's two columns)
    let beside =
        win.get_screen() == screen::TABS && win.get_tab() != tab::MAP && win.get_list_wide();
    if st.k.stations().iter().any(|s| s.id == id) {
        if beside {
            show_beside(win, st, phone, PageKind::Station(id.into()));
        } else {
            go_page(win, st, phone, PageKind::Station(id.into()));
        }
    } else if st.k.chargers().iter().any(|s| s.id == id) {
        if beside {
            show_beside(win, st, phone, PageKind::Charger(id.into()));
        } else {
            go_page(win, st, phone, PageKind::Charger(id.into()));
        }
    } else if let Some(Record::Place(p)) = st.k.record(id) {
        if let (Some(lat), Some(lon)) = (p.lat, p.lon) {
            st.here = Some((lat, lon));
            win.set_tab(tab::NEARBY);
            crate::show_tab(win, st, phone);
        }
    }
}

/// Holding a card on Saved chooses it (§5.11): the bar then offers Delete to bin, Move earlier and Move later.
pub fn card_held(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if win.get_tab() != tab::SAVED || saved_record(st, id).is_none() {
        return;
    }
    if !st.selected.iter().any(|s| s == id) {
        st.selected.push(id.to_string());
    }
    crate::show_tab(win, st, phone);
}

/// A Saved card's own record (a station or charger card's id is its source's).
fn saved_record(st: &Ui, id: &str) -> Option<String> {
    act::saved_id(&st.k, id).or_else(|| st.k.record(id).map(|_| id.to_string()))
}

/// Stops choosing on Saved.
pub fn select_close(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.selected.clear();
    crate::show_tab(win, st, phone);
}

/// Move earlier or Move later: the chosen saved ones, each one place, keeping their order.
pub fn select_move(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, earlier: bool) {
    let order: Vec<String> = st.k.places().into_iter().map(|p| p.id).collect();
    let mut ids: Vec<String> = st
        .selected
        .iter()
        .filter_map(|id| saved_record(st, id))
        .collect();
    ids.sort_by_key(|id| order.iter().position(|o| o == id).unwrap_or(usize::MAX));
    if !earlier {
        ids.reverse();
    }
    for id in ids {
        act::move_place(&mut st.k, phone, &id, earlier);
    }
    crate::show_tab(win, st, phone);
}

/// Delete to bin: the chosen saved ones go to the bin (Undo brings back the last).
pub fn select_delete(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let ids: Vec<String> = st
        .selected
        .iter()
        .filter_map(|id| saved_record(st, id))
        .collect();
    st.selected.clear();
    for id in &ids {
        act::delete(&mut st.k, phone, id);
    }
    if let Some(last) = ids.last() {
        st.undo = (ids.len() == 1).then(|| (last.clone(), true));
        say(win, &w("rf_removed_undo"), ids.len() == 1);
    }
    refresh(win, st, phone);
}

/// Map's search, on the phone (§5.1): a saved place, a station, or a suburb or postcode from the stations'
/// addresses. The map goes there; a station found is chosen. Nothing typed or found is sent anywhere.
pub fn map_search(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str) {
    let saved: Vec<(String, f64, f64)> =
        st.k.places()
            .into_iter()
            .filter_map(|p| Some((p.name.clone(), p.lat?, p.lon?)))
            .collect();
    let Some(f) = refuel::find::place(text, &saved, &st.k.stations()) else {
        // said, not silent (the phone check of 18 Dec)
        if text.trim().chars().count() >= 3 {
            say(win, &w("rf_place_not_found"), false);
        }
        return;
    };
    let key = format!("{}|{}|{}", f.name, f.lat, f.lon);
    if key == st.found {
        return;
    }
    st.found = key;
    if let Some(id) = f.station {
        st.pin = id;
    }
    phone.map_go((f.lat, f.lon), 13.0);
    // with no location allowed and no Home, a place the person searched for is where Nearby looks
    if st.here.is_none() && st.k.labelled("home").is_none() {
        st.k.state.last_at = Some((f.lat, f.lon));
        let _ = st.k.save();
    }
    let _ = win;
}

/// The button on an empty list.
pub fn empty_tapped(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match win.get_tab() {
        tab::SAVED => {
            win.set_tab(tab::NEARBY);
            crate::show_tab(win, st, phone);
        }
        tab::FILLUPS => open_form(win, st, phone, "fillup", None),
        _ if st.at().is_none() => locate(win, st, phone),
        _ if win.get_charging() => crate::open_settings(win, st, phone, pages::CHARGER_MAPS),
        _ => crate::open_settings(win, st, phone, pages::FUEL_DATA),
    }
}

fn show_page(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    win.set_pg_star_shown(false);
    win.set_pg_calc_shown(false);
    win.set_pg_chart_shown(false);
    win.set_calc_shown(false);
    win.set_pg_subtitle(SharedString::new());
    win.set_pg_main(SharedString::new());
    win.set_pg_foot(model(Vec::new()));
    let now = phone.now();
    match st.page.clone() {
        PageKind::Station(id) => {
            let Some(v) = views::station(&st.k, &id, st.at(), now) else {
                page_back(win, st, phone);
                return;
            };
            win.set_pg_title(v.name.clone().into());
            win.set_pg_star_shown(true);
            win.set_pg_starred(v.saved);
            let mut items = vec![
                item(2, "", &v.address, "", ""),
                item(2, "", &v.line, "", ""),
            ];
            items.push(item(0, "", &v.prices_title, "", ""));
            for p in &v.prices {
                let mut it = item(6, &w("rf_your_fuel"), &p.name, &p.when, &p.price);
                it.chosen = p.yours;
                items.push(it);
            }
            if !v.fill_label.is_empty() {
                items.push(item(0, "", &w("rf_your_car"), "", ""));
                items.push(item(3, "", &v.fill_label, &v.worth, &v.fill_cost));
            }
            if !v.days.is_empty() {
                items.push(item(0, "", &w("rf_last_30_days"), "", ""));
                items.push(item(2, "", &v.low_high, "", ""));
                let days: Vec<plenty_ui::band::Day> = v
                    .days
                    .iter()
                    .map(|(d, p)| plenty_ui::band::Day {
                        when: d.clone(),
                        main: *p,
                        low: *p,
                        high: *p,
                        second: None,
                    })
                    .collect();
                let b = plenty_ui::band::band_chart(&w("rf_price_here"), "", &days, &|x| {
                    format!("{x:.1}")
                });
                show_band(win, &b);
                win.set_band_main_name(w("rf_price_here").into());
                win.set_band_second_name(SharedString::new());
                win.set_pg_chart_shown(true);
            }
            items.push(item(5, "drop_alert", &w("rf_alert_me_drop"), "", ""));
            items.push(item(5, "hide_brand", &w("rf_hide_brand"), "", ""));
            win.set_pg_items(model(items));
            win.set_pg_main(w("rf_directions").into());
            let mut foot = Vec::new();
            if !v.report.is_empty() {
                foot.push(item(5, "report", &w("rf_report_price"), "", ""));
            }
            foot.push(item(2, "", &v.credit, "", ""));
            win.set_pg_foot(model(foot));
        }
        PageKind::Charger(id) => {
            let Some(v) = views::charger(&st.k, &id, st.at()) else {
                page_back(win, st, phone);
                return;
            };
            win.set_pg_title(v.name.clone().into());
            win.set_pg_star_shown(true);
            win.set_pg_starred(v.saved);
            win.set_pg_calc_shown(true);
            let mut items = vec![
                item(2, "", &v.address, "", ""),
                item(2, "", &v.line, "", ""),
            ];
            items.push(item(0, "", &w("rf_plugs_title"), "", ""));
            items.extend(v.plugs.iter().map(|p| item(1, "", &p.name, &p.line, &p.kw)));
            if !v.time.is_empty() {
                items.push(item(0, "", &w("rf_your_car"), "", ""));
                items.push(item(3, "", &v.car_line, &v.detail, &v.time));
                items.push(item(5, "calc", &w("rf_change_numbers"), "", ""));
            }
            items.push(item(0, "", &w("rf_live"), "", ""));
            items.push(item(2, "", &v.live, "", ""));
            if !v.network.is_empty() {
                items.push(item(
                    5,
                    "network",
                    &fill("rf_open_network", &[&v.network]),
                    "",
                    "",
                ));
            }
            win.set_pg_items(model(items));
            win.set_pg_main(w("rf_directions").into());
            win.set_pg_foot(model(vec![
                item(5, "report", &w("rf_report_problem"), "", ""),
                item(2, "", &v.credit, "", ""),
            ]));
        }
        PageKind::Calc => {
            win.set_pg_title(w("rf_calculator").into());
            win.set_calc_shown(true);
            let (from, to, kw, _) = st.k.state.calc;
            win.set_calc_from(f32::from(from));
            win.set_calc_to(f32::from(to));
            let kws = [7.0, 22.0, 50.0, 150.0, 250.0, 350.0];
            win.set_calc_kws(strings(kws.iter().map(|k| trim(*k)).collect()));
            win.set_calc_kw(kws.iter().position(|k| *k == kw).unwrap_or(2) as i32);
            calc_result(win, st);
        }
        PageKind::State(id) => {
            let Some(p) = pages::state_page(&id) else {
                page_back(win, st, phone);
                return;
            };
            win.set_pg_title(p.title.clone().into());
            let mut items: Vec<PageItem> =
                p.outline.iter().map(|o| item(2, "", o, "", "")).collect();
            if !p.steps.is_empty() {
                items.push(item(0, "", &w("rf_how_to"), "", ""));
                for (i, s) in p.steps.iter().enumerate() {
                    items.push(item(7, "", s, "", &format!("{}.", i + 1)));
                }
            }
            items.push(item(5, "signup", &p.signup.1, "", ""));
            if let Some(n) = &p.server_note {
                items.push(item(2, "", n, "", ""));
            }
            items.push(item(2, "", &p.credit, "", ""));
            win.set_pg_items(model(items));
            if !p.fields.is_empty() {
                let has = !refuel_logic::refresh::phone_key(phone, &id).is_empty();
                win.set_pg_main(w(if has { "rf_change_key" } else { "rf_add_key" }).into());
            }
        }
        PageKind::None => page_back(win, st, phone),
    }
}

fn calc_result(win: &RefuelWindow, st: &mut Ui) {
    let kws = [7.0, 22.0, 50.0, 150.0, 250.0, 350.0];
    let from = win.get_calc_from().round().clamp(0.0, 100.0) as u8;
    let to = win.get_calc_to().round().clamp(0.0, 100.0) as u8;
    let kw = kws
        .get(win.get_calc_kw().max(0) as usize)
        .copied()
        .unwrap_or(50.0);
    let price_t = st.k.state.calc.3;
    st.k.state.calc = (from, to, kw, price_t);
    let _ = st.k.save();
    let car = st.k.current_car();
    let mut items = Vec::new();
    match car.as_ref().filter(|c| c.battery_kwh.is_some()) {
        Some(c) => {
            items.push(item(1, "", &w("rf_car"), "", &c.name));
            let dc = kw > 22.0;
            let charge = refuel::sums::Charge {
                battery_kwh: c.battery_kwh.unwrap_or(0.0),
                from,
                to,
                charger_kw: kw,
                car_kw: if dc {
                    c.dc_kw.unwrap_or(kw)
                } else {
                    c.ac_kw.unwrap_or(7.0)
                },
                dc,
                price: (price_t > 0).then_some(price_t),
            };
            let (time, a, b) = views::calc(&charge);
            items.push(item(
                3,
                "",
                &fill("rf_from_to", &[&from.to_string(), &to.to_string()]),
                &format!("{a}\n{b}"),
                &time,
            ));
            if price_t > 0 {
                items.push(item(
                    2,
                    "",
                    &fill("rf_at_price", &[&per_kwh(price_t)]),
                    "",
                    "",
                ));
            }
        }
        None => items.push(item(2, "", &w("rf_calc_needs_car"), "", "")),
    }
    win.set_pg_items(model(items));
}

/// The calculator's numbers changed.
pub fn calc_changed(win: &RefuelWindow, st: &mut Ui, _phone: &dyn AppPhone) {
    calc_result(win, st);
}

/// Opens the calculator, from a charger with its kW and price.
pub fn open_calc(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, site: Option<&str>) {
    let from_page = match &st.page {
        PageKind::Charger(id) if win.get_screen() == screen::PAGE => Some(id.clone()),
        _ => site.map(str::to_string),
    };
    if let Some(id) = from_page {
        if let Some(v) = views::charger(&st.k, &id, st.at()) {
            st.k.state.calc.2 = v.kw;
            st.k.state.calc.3 = v.price.unwrap_or(0);
        }
    }
    go_page(win, st, phone, PageKind::Calc);
}

/// Back from a page.
/// A station or charger beside the list: its page's own pieces, drawn into the right-hand side.
fn show_beside(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, kind: PageKind) {
    st.back_to.clear();
    st.page = kind;
    if st.map_open {
        phone.map_close();
        st.map_open = false;
    }
    win.set_side_empty(w("rf_side_empty").into());
    win.set_side_open(true);
    show_page(win, st, phone);
}

/// Closes what's beside the list (a tab change, or Back on a wide screen).
pub fn close_beside(win: &RefuelWindow, st: &mut Ui) {
    if win.get_side_open() {
        win.set_side_open(false);
        st.page = PageKind::None;
    }
}

pub fn page_back(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if win.get_screen() == screen::TABS && win.get_side_open() {
        close_beside(win, st);
        refresh(win, st, phone);
        return;
    }
    let (to, page) = st.back_to.pop().unwrap_or((screen::TABS, PageKind::None));
    st.page = page;
    win.set_screen(to);
    match to {
        screen::PAGE => show_page(win, st, phone),
        screen::SETTINGS => show_settings(win, st, phone),
        _ => refresh(win, st, phone),
    }
}

fn directions(st: &Ui, phone: &dyn AppPhone, at: (f64, f64), name: &str) {
    let _ = st;
    let q: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '+' })
        .collect();
    phone.open_link(&format!("geo:{},{}?q={},{}({q})", at.0, at.1, at.0, at.1));
}

/// A button or link on a page.
pub fn page_tapped(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    match (st.page.clone(), id) {
        (PageKind::Station(sid), "report") => {
            if let Some(v) = views::station(&st.k, &sid, None, phone.now()) {
                phone.open_link(&v.report);
            }
        }
        (PageKind::Station(sid), "drop_alert") => {
            let saved = match act::saved_id(&st.k, &sid) {
                Some(s) => s,
                None => {
                    let name = views::station(&st.k, &sid, None, phone.now())
                        .map(|v| v.name)
                        .unwrap_or_default();
                    match act::toggle_saved(
                        &mut st.k,
                        phone,
                        PlaceType::Station,
                        std::slice::from_ref(&sid),
                        &name,
                    ) {
                        Ok(Some(s)) => s,
                        _ => return,
                    }
                }
            };
            open_form(win, st, phone, "alert", None);
            for f in st.form.fields.iter_mut() {
                if f.key == "where" {
                    f.value = saved.clone();
                }
                if f.key == "under" {
                    f.label = w("rf_drops_by");
                    f.value = "5".into();
                }
            }
            st.form.kind = "alert_drop".into();
            show_form(win, st);
        }
        (PageKind::Station(sid), "hide_brand") => {
            let brand =
                st.k.stations()
                    .into_iter()
                    .find(|s| s.id == sid)
                    .map(|s| s.brand)
                    .unwrap_or_default();
            if !brand.is_empty() {
                let mut hidden = st.k.settings.list("list.hidden_brands");
                hidden.push(brand.clone());
                act::set(
                    &mut st.k,
                    phone,
                    "list.hidden_brands",
                    serde_json::json!(hidden),
                );
                say(win, &fill("rf_brand_hidden", &[&brand]), false);
            }
        }
        (PageKind::Charger(cid), "report") => {
            let url = match cid.strip_prefix("ocm:") {
                Some(n) => format!("https://openchargemap.org/site/poi/details/{n}"),
                None => {
                    let at = views::charger(&st.k, &cid, None)
                        .map(|v| v.at)
                        .unwrap_or((0.0, 0.0));
                    format!(
                        "https://www.openstreetmap.org/note/new#map=18/{}/{}",
                        at.0, at.1
                    )
                }
            };
            phone.open_link(&url);
        }
        (PageKind::Charger(cid), "network") => {
            let name = views::charger(&st.k, &cid, None)
                .map(|v| v.network)
                .unwrap_or_default();
            let q: String = name
                .chars()
                .map(|c| if c.is_alphanumeric() { c } else { '+' })
                .collect();
            phone.open_link(&format!("https://www.google.com/search?q={q}+charging+app"));
        }
        (PageKind::Charger(cid), "calc") => open_calc(win, st, phone, Some(&cid)),
        (PageKind::State(sid), "signup") => {
            if let Some(p) = pages::state_page(&sid) {
                phone.open_link(&p.signup.0);
            }
        }
        _ => {}
    }
}

/// The page's pinned button: Directions, or Add your key.
pub fn page_main(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match st.page.clone() {
        PageKind::Station(id) => {
            if let Some(v) = views::station(&st.k, &id, None, phone.now()) {
                directions(st, phone, v.at, &v.name);
            }
        }
        PageKind::Charger(id) => {
            if let Some(v) = views::charger(&st.k, &id, None) {
                directions(st, phone, v.at, &v.name);
            }
        }
        PageKind::State(id) => open_form(win, st, phone, &format!("key:{id}"), None),
        _ => {}
    }
}

/// ☆ on a station or charger.
pub fn page_star(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let (kind, id, name) = match st.page.clone() {
        PageKind::Station(id) => {
            let n = views::station(&st.k, &id, None, phone.now())
                .map(|v| v.name)
                .unwrap_or_default();
            (PlaceType::Station, id, n)
        }
        PageKind::Charger(id) => {
            let n = views::charger(&st.k, &id, None)
                .map(|v| v.name)
                .unwrap_or_default();
            (PlaceType::Charger, id, n)
        }
        _ => return,
    };
    let was = act::saved_id(&st.k, &id);
    match act::toggle_saved(&mut st.k, phone, kind, &[id], &name) {
        Ok(Some(new)) => {
            st.undo = Some((new, false));
            say(win, &w("rf_saved_undo"), true);
        }
        Ok(None) => {
            if let Some(old) = was {
                st.undo = Some((old, true));
            }
            say(win, &w("rf_removed_undo"), true);
        }
        Err(_) => say(win, &w("rf_couldnt_save"), false),
    }
    show_page(win, st, phone);
}

/// A state's page from Fuel data.
pub fn open_state(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, state: &str) {
    go_page(win, st, phone, PageKind::State(state.into()));
}

/// First open's Step 1: what do you drive?
pub fn step1(win: &RefuelWindow, st: &mut Ui) {
    let _ = st;
    win.set_s_step(fill("rf_step_of", &["1", "2"]).into());
    win.set_s_title(w("rf_what_drive").into());
    win.set_s_line(w("rf_what_drive_line").into());
    win.set_s_choices(strings(RunsOn::ALL.iter().map(|r| w(r.word())).collect()));
    win.set_s_chosen(0);
    win.set_screen(screen::STEP1);
}

/// Step 1's Next: Step 2 (your car) as a form.
pub fn step1_done(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let runs = RunsOn::ALL
        .get(win.get_s_chosen().max(0) as usize)
        .copied()
        .unwrap_or(RunsOn::Petrol);
    open_form(win, st, phone, "first", None);
    let mut fields = vec![field(NOTE, "", &fill("rf_step_of", &["2", "2"]), "")];
    fields.extend(car_fields(&Car {
        runs_on: runs,
        fuel: Fuel::for_runs_on(runs).first().copied(),
        ..Car::default()
    }));
    fields.retain(|f| {
        f.key != "name" && f.key != "fill" && f.key != "uses" && f.key != "ac" && f.key != "dc"
    });
    hide_runs(&mut fields);
    st.form.fields = fields;
    win.set_fm_title(w("rf_your_car").into());
    show_form(win, st);
}

/// First open's step 2 keeps step 1's answer (Runs on) without asking it again (it asked twice: the phone check).
fn hide_runs(fields: &mut [Field]) {
    for f in fields.iter_mut().filter(|f| f.key == "runs") {
        f.kind = HIDDEN;
    }
}

fn car_fields(c: &Car) -> Vec<Field> {
    let num = |v: Option<f64>| v.map(trim).unwrap_or_default();
    let mut f = vec![
        field(TEXT, "name", &w("rf_f_name"), &c.name),
        chips(
            "runs",
            &w("rf_f_runs_on"),
            RunsOn::ALL.iter().map(|r| w(r.word())).collect(),
            RunsOn::ALL
                .iter()
                .position(|r| *r == c.runs_on)
                .unwrap_or(0),
        ),
    ];
    if c.runs_on.fuel() {
        f.push(chips(
            "fuel",
            &w("rf_f_fuel"),
            Fuel::ALL.iter().map(|x| x.name().to_string()).collect(),
            c.fuel
                .and_then(|x| Fuel::ALL.iter().position(|y| *y == x))
                .unwrap_or(0),
        ));
        f.push(field(
            NUMBER,
            "tank",
            &w("rf_f_tank"),
            &num(c.tank_l.map(|t| t as f64)),
        ));
        f.push(field(
            NUMBER,
            "fill",
            &w("rf_f_fill"),
            &num(c.fill_l.map(|t| t as f64)),
        ));
        f.push(field(NUMBER, "uses", &w("rf_f_uses_l"), &num(c.uses_l100)));
    }
    if c.runs_on.plugs() {
        f.push(field(
            NUMBER,
            "battery",
            &w("rf_f_battery"),
            &num(c.battery_kwh),
        ));
        for p in Plug::CAR {
            let on = if c.plugs.contains(&p) { "on" } else { "" };
            f.push(field(SWITCH, &format!("plug:{}", p.code()), p.name(), on));
        }
        f.push(field(NUMBER, "ac", &w("rf_f_ac"), &num(c.ac_kw)));
        f.push(field(NUMBER, "dc", &w("rf_f_dc"), &num(c.dc_kw)));
    }
    f
}

fn get<'a>(form: &'a Form, key: &str) -> Option<&'a Field> {
    form.fields.iter().find(|f| f.key == key)
}

fn text(form: &Form, key: &str) -> String {
    get(form, key)
        .map(|f| f.value.trim().to_string())
        .unwrap_or_default()
}

fn number(form: &Form, key: &str) -> Option<f64> {
    text(form, key)
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
}

fn chosen(form: &Form, key: &str) -> usize {
    get(form, key)
        .map(|f| f.chosen.max(0) as usize)
        .unwrap_or(0)
}

fn car_from(form: &Form, old: Car) -> Car {
    let runs = RunsOn::ALL
        .get(chosen(form, "runs"))
        .copied()
        .unwrap_or(old.runs_on);
    let plugs: Vec<Plug> = Plug::CAR
        .into_iter()
        .filter(|p| text(form, &format!("plug:{}", p.code())) == "on")
        .collect();
    Car {
        name: {
            let n = text(form, "name");
            if n.is_empty() {
                w(if runs == RunsOn::Electric {
                    "rf_my_ev"
                } else {
                    "rf_my_car"
                })
            } else {
                n
            }
        },
        runs_on: runs,
        fuel: runs
            .fuel()
            .then(|| Fuel::ALL.get(chosen(form, "fuel")).copied())
            .flatten(),
        tank_l: number(form, "tank").map(|v| v.round() as i64),
        fill_l: number(form, "fill").map(|v| v.round() as i64),
        uses_l100: number(form, "uses"),
        battery_kwh: number(form, "battery"),
        plugs,
        ac_kw: number(form, "ac")
            .or(old.ac_kw)
            .or(runs.plugs().then_some(7.0)),
        dc_kw: number(form, "dc").or(old.dc_kw),
        ..old
    }
}

/// Opens a form: `car`, `fillup`, `alert`, `discount`, `key:<state>`, with a record to change.
pub fn open_form(
    win: &RefuelWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    kind: &str,
    edit: Option<&str>,
) {
    let rec = edit.and_then(|id| st.k.record(id));
    let mut fields = Vec::new();
    let title;
    match kind {
        "car" => {
            let c = match rec {
                Some(Record::Car(c)) => c,
                _ => Car::default(),
            };
            title = if edit.is_some() {
                c.name.clone()
            } else {
                w("rf_add_car")
            };
            fields = car_fields(&c);
        }
        "fillup" => {
            let f = match rec {
                Some(Record::Fillup(f)) => f,
                _ => Fillup::default(),
            };
            title = w(if edit.is_some() {
                "rf_edit_fillup"
            } else {
                "rf_add_fillup"
            });
            let cars = st.k.cars();
            let car_at = cars
                .iter()
                .position(|c| c.id == f.car)
                .or_else(|| {
                    let main = st.k.main_car().map(|c| c.id).unwrap_or_default();
                    cars.iter().position(|c| c.id == main)
                })
                .unwrap_or(0);
            fields.push(chips(
                "car",
                &w("rf_car"),
                cars.iter().map(|c| c.name.clone()).collect(),
                car_at,
            ));
            fields.push(Field {
                kind: SEGMENTED,
                key: "type".into(),
                options: vec![w("rf_section_fuel"), w("rf_charge")],
                chosen: if f.kind == FillType::Charge { 1 } else { 0 },
                ..Field::default()
            });
            let near = crate::list_now(st, phone, "")
                .1
                .first()
                .map(|c| c.name.clone())
                .unwrap_or_default();
            fields.push(field(
                TEXT,
                "where",
                &w("rf_f_where"),
                if f.place_name.is_empty() {
                    &near
                } else {
                    &f.place_name
                },
            ));
            let when = if f.at.is_empty() {
                jiff::Timestamp::from_millisecond(phone.now())
                    .map(|t| {
                        t.to_zoned(refuel_logic::phone::tz(phone))
                            .strftime("%Y-%m-%d %H:%M")
                            .to_string()
                    })
                    .unwrap_or_default()
            } else {
                refuel::fillups::when(&f)
                    .map(|z| z.strftime("%Y-%m-%d %H:%M").to_string())
                    .unwrap_or_default()
            };
            fields.push(when_field(&w("rf_f_when"), &when, h24(st, phone)));
            let amount = if f.amount > 0 {
                refuel::money::amount(f.amount)
            } else {
                String::new()
            };
            fields.push(field(NUMBER, "amount", &w("rf_f_litres"), &amount));
            fields.push(field(
                NUMBER,
                "price",
                &w("rf_f_price"),
                &if f.price > 0 {
                    price(f.price)
                } else {
                    String::new()
                },
            ));
            let mut total = field(
                NUMBER,
                "total",
                &w("rf_f_total"),
                &if f.total > 0 {
                    format!("{:.2}", f.total as f64 / 100.0)
                } else {
                    String::new()
                },
            );
            total.hint = w("rf_f_total_hint");
            fields.push(total);
            if st.k.settings.bool("fillups.odometer") {
                fields.push(field(
                    NUMBER,
                    "odo",
                    &w("rf_f_odometer"),
                    &f.odometer_km.map(|o| o.to_string()).unwrap_or_default(),
                ));
            }
            fields.push(field(
                SWITCH,
                "filled",
                &w("rf_f_filled"),
                if f.filled || edit.is_none() { "on" } else { "" },
            ));
            let discounts = st.k.discounts();
            let mut names = vec![w("rf_none")];
            names.extend(discounts.iter().map(|d| d.name.clone()));
            let at = f
                .discount
                .as_ref()
                .and_then(|id| discounts.iter().position(|d| &d.id == id))
                .map(|i| i + 1)
                .unwrap_or(0);
            fields.push(chips("discount", &w("rf_f_discount"), names, at));
        }
        "alert" => {
            let a = match rec {
                Some(Record::Alert(a)) => a,
                _ => Alert::default(),
            };
            title = w(if edit.is_some() {
                "rf_edit_alert"
            } else {
                "rf_add_alert"
            });
            let charging = a.kind == AlertKind::ChargingUnder;
            fields.push(field(NOTE, "", &w("rf_tell_me_when"), ""));
            fields.push(Field {
                kind: SEGMENTED,
                key: "what".into(),
                options: vec![w("rf_section_fuel"), w("rf_section_charging")],
                chosen: i32::from(charging),
                ..Field::default()
            });
            let main_fuel = st.k.main_car().and_then(|c| c.fuel).unwrap_or(Fuel::U91);
            fields.push(chips(
                "fuel",
                &w("rf_f_fuel"),
                Fuel::ALL.iter().map(|x| x.name().to_string()).collect(),
                Fuel::ALL
                    .iter()
                    .position(|x| Some(*x) == a.fuel.or(Some(main_fuel)))
                    .unwrap_or(0),
            ));
            fields.push(field(
                NUMBER,
                "under",
                &w("rf_price_under"),
                &if a.threshold > 0 {
                    price(a.threshold)
                } else {
                    String::new()
                },
            ));
            let places = ["home", "work", "anywhere"];
            fields.push(chips(
                "where",
                &w("rf_f_where"),
                vec![w("rf_near_home"), w("rf_near_work"), w("rf_anywhere")],
                places.iter().position(|p| *p == a.place).unwrap_or(0),
            ));
            fields.push(field(
                NUMBER,
                "within",
                &w("rf_f_within"),
                &trim(if a.radius_km > 0.0 { a.radius_km } else { 5.0 }),
            ));
            fields.push(field(NOTE, "", &w("rf_anywhere_note"), ""));
        }
        "discount" => {
            let d = match rec {
                Some(Record::Discount(d)) => d,
                _ => Discount::default(),
            };
            title = w(if edit.is_some() {
                "rf_edit_discount"
            } else {
                "rf_add_discount"
            });
            fields.push(field(TEXT, "name", &w("rf_f_name"), &d.name));
            fields.push(field(
                NUMBER,
                "cents",
                &w("rf_f_how_much"),
                &if d.cents_per_l > 0 {
                    price(d.cents_per_l)
                } else {
                    String::new()
                },
            ));
            let mut at = field(TEXT, "brands", &w("rf_f_at_brands"), &d.brands.join(", "));
            at.hint = w("rf_f_at_brands_hint");
            fields.push(at);
            fields.push(field(
                SWITCH,
                "once",
                &w("rf_f_once"),
                if d.once { "on" } else { "" },
            ));
        }
        k if k.starts_with("key:") => {
            let id = k.trim_start_matches("key:");
            let p = pages::state_page(id);
            title = p.as_ref().map(|p| p.title.clone()).unwrap_or_default();
            let names = ["key", "secret"];
            if let Some(p) = p {
                for (i, label) in p.fields.iter().enumerate() {
                    let n = names.get(i).copied().unwrap_or("key");
                    let has = !phone.secret(&key_name(id, n)).is_empty();
                    let mut f = field(TEXT, n, label, "");
                    f.hint = w(if has { "rf_key_kept" } else { "rf_key_paste" });
                    fields.push(f);
                }
                fields.push(field(NOTE, "", &w("rf_keys_stay"), ""));
            }
        }
        _ => title = w("rf_your_car"),
    }
    st.form = Form {
        kind: kind.to_string(),
        edit: edit.map(str::to_string),
        fields,
        changed: false,
    };
    win.set_fm_title(title.into());
    win.set_fm_problem(SharedString::new());
    let from = win.get_screen();
    if from != screen::FORM {
        st.back_to.push((from, st.page.clone()));
    }
    if st.map_open {
        phone.map_close();
        st.map_open = false;
    }
    win.set_screen(screen::FORM);
    show_form(win, st);
}

/// A form's choice row: its choices in the choice dialog (`chose` takes the answer as `form:<row>`).
pub fn form_choose(win: &RefuelWindow, st: &mut Ui, i: usize) {
    let Some(f) = st.form.fields.get(i) else {
        return;
    };
    st.choosing = format!("form:{i}");
    win.set_choice_title(f.label.clone().into());
    win.set_choice_options(strings(f.options.clone()));
    win.set_choice_index(f.chosen);
    win.set_dialog(1);
}

/// A saved thing's form: Delete asks first, then it goes to the bin with Undo.
pub fn form_delete(win: &RefuelWindow, st: &mut Ui) {
    let Some(id) = st.form.edit.clone() else {
        return;
    };
    st.asking = format!("delete:{id}");
    win.set_ask_title(w("rf_delete_title").into());
    win.set_ask_text(w("rf_delete_text").into());
    win.set_ask_yes(w("rf_delete").into());
    win.set_ask_no(w("cancel").into());
    win.set_ask_danger(true);
    win.set_dialog(9);
}

fn show_form(win: &RefuelWindow, st: &Ui) {
    win.set_fm_can_delete(
        st.form.edit.is_some()
            && ["fillup", "car", "alert", "discount"].contains(&st.form.kind.as_str()),
    );
    win.set_fm_fields(model(
        st.form
            .fields
            .iter()
            .map(|f| FormField {
                kind: f.kind,
                key: f.key.clone().into(),
                label: f.label.clone().into(),
                value: f.value.clone().into(),
                hint: f.hint.clone().into(),
                options: strings(f.options.clone()),
                chosen: f.chosen,
            })
            .collect(),
    ));
}

/// A field changed.
pub fn form_set(
    win: &RefuelWindow,
    st: &mut Ui,
    i: usize,
    value: Option<String>,
    choice: Option<usize>,
) {
    let mut redraw = false;
    if let Some(f) = st.form.fields.get_mut(i) {
        if let Some(v) = value {
            redraw = f.kind == SWITCH;
            f.value = v;
        }
        if let Some(c) = choice {
            f.chosen = c as i32;
            redraw = true;
        }
        st.form.changed = true;
        // a car's Runs on changes which fields it has
        if f.key == "runs" && choice.is_some() {
            let kind = st.form.kind.clone();
            let old = car_from(&st.form, Car::default());
            let mut fields = car_fields(&old);
            if kind == "first" {
                fields.insert(0, field(NOTE, "", &fill("rf_step_of", &["2", "2"]), ""));
                fields.retain(|f| {
                    f.key != "name"
                        && f.key != "fill"
                        && f.key != "uses"
                        && f.key != "ac"
                        && f.key != "dc"
                });
                hide_runs(&mut fields);
            }
            st.form.fields = fields;
        }
    }
    // the total is worked out from the amount and the price; the person can change it after
    let key = st
        .form
        .fields
        .get(i)
        .map(|f| f.key.clone())
        .unwrap_or_default();
    if st.form.kind == "fillup" && (key == "amount" || key == "price") {
        let amount = number(&st.form, "amount");
        let p = parse_price(&text(&st.form, "price"));
        if let (Some(a), Some(p)) = (amount, p) {
            let cents = refuel::fillups::worked_out(refuel::money::milli(a), p);
            // only the Total's own row changes: redrawing every field would take the typing focus away from the
            // Price after its first digit
            if let Some(j) = st.form.fields.iter().position(|f| f.key == "total") {
                let value = format!("{:.2}", cents as f64 / 100.0);
                if let Some(f) = st.form.fields.get_mut(j) {
                    f.value = value.clone();
                }
                let rows = win.get_fm_fields();
                if let Some(mut row) = slint::Model::row_data(&rows, j) {
                    row.value = value.into();
                    slint::Model::set_row_data(&rows, j, row);
                }
            }
        }
    }
    if redraw {
        show_form(win, st);
    }
}

/// Save on a form.
pub fn save_form(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let form = st.form.clone();
    let edit = form.edit.as_deref();
    let result: Result<Option<String>, String> = match form.kind.as_str() {
        "first" => {
            let c = car_from(&form, Car::default());
            act::first_car(
                &mut st.k,
                phone,
                c.runs_on,
                c.fuel,
                c.tank_l,
                c.plugs,
                c.battery_kwh,
            )
            .map(Some)
            .map_err(|e| e.0)
        }
        "car" => {
            let old = match edit.and_then(|id| st.k.record(id)) {
                Some(Record::Car(c)) => c,
                _ => Car {
                    order: st.k.cars().len() as i64,
                    ..Car::default()
                },
            };
            let c = car_from(&form, old);
            let first = st.k.cars().is_empty();
            match act::save(&mut st.k, phone, edit, Record::Car(c)) {
                Ok(id) => {
                    if first {
                        act::set_main(&mut st.k, phone, &id);
                    }
                    Ok(Some(id))
                }
                Err(e) => Err(e.0),
            }
        }
        "fillup" => {
            let cars = st.k.cars();
            let Some(car) = cars.get(chosen(&form, "car")) else {
                win.set_fm_problem(w("rf_add_car_first").into());
                return;
            };
            let charge = chosen(&form, "type") == 1;
            let tz = refuel_logic::phone::tz(phone);
            let at = jiff::civil::DateTime::strptime("%Y-%m-%d %H:%M", text(&form, "when"))
                .ok()
                .and_then(|d| d.to_zoned(tz).ok())
                .map(|z| z.to_string());
            let Some(at) = at else {
                win.set_fm_problem(w("rf_when_problem").into());
                return;
            };
            let (Some(amount), Some(p)) =
                (number(&form, "amount"), parse_price(&text(&form, "price")))
            else {
                win.set_fm_problem(w("rf_amount_problem").into());
                return;
            };
            let amount = refuel::money::milli(amount);
            let total = refuel::money::parse_dollars(&text(&form, "total"))
                .unwrap_or_else(|| refuel::fillups::worked_out(amount, p));
            let discounts = st.k.discounts();
            let disc = chosen(&form, "discount")
                .checked_sub(1)
                .and_then(|i| discounts.get(i))
                .map(|d| d.id.clone());
            let old = match edit.and_then(|id| st.k.record(id)) {
                Some(Record::Fillup(f)) => f,
                _ => Fillup::default(),
            };
            let f = Fillup {
                car: car.id.clone(),
                kind: if charge {
                    FillType::Charge
                } else {
                    FillType::Fuel
                },
                place_name: text(&form, "where"),
                at,
                amount,
                price: p,
                total,
                odometer_km: number(&form, "odo").map(|o| o.round() as i64),
                filled: text(&form, "filled") == "on",
                discount: disc,
                ..old
            };
            act::save_fillup(&mut st.k, phone, edit, f)
                .map(Some)
                .map_err(|e| e.0)
        }
        "alert" | "alert_drop" => {
            let drop = form.kind == "alert_drop";
            let charging = chosen(&form, "what") == 1;
            let Some(threshold) = parse_price(&text(&form, "under")) else {
                win.set_fm_problem(w("rf_amount_problem").into());
                return;
            };
            let place = if drop {
                text(&form, "where")
            } else {
                ["home", "work", "anywhere"]
                    .get(chosen(&form, "where"))
                    .copied()
                    .unwrap_or("home")
                    .to_string()
            };
            let fuel = Fuel::ALL.get(chosen(&form, "fuel")).copied();
            let mut a = match edit.and_then(|id| st.k.record(id)) {
                Some(Record::Alert(a)) => a,
                _ => Alert::default(),
            };
            a.kind = if drop {
                AlertKind::StationDrop
            } else if charging {
                AlertKind::ChargingUnder
            } else {
                AlertKind::AreaUnder
            };
            a.fuel = if charging { None } else { fuel };
            a.plug = None;
            a.threshold = threshold;
            a.radius_km = number(&form, "within").unwrap_or(5.0);
            let place_name = if drop {
                match st.k.record(&place) {
                    Some(Record::Place(p)) => p.name,
                    _ => String::new(),
                }
            } else {
                w(match place.as_str() {
                    "work" => "rf_work",
                    "anywhere" => "rf_where_you_are",
                    _ => "rf_home",
                })
            };
            a.place = place;
            a.name = refuel::alerts::name(&a, &place_name);
            act::save(&mut st.k, phone, edit, Record::Alert(a))
                .map(Some)
                .map_err(|e| e.0)
        }
        "discount" => {
            let Some(c) = parse_price(&text(&form, "cents")) else {
                win.set_fm_problem(w("rf_amount_problem").into());
                return;
            };
            let mut d = match edit.and_then(|id| st.k.record(id)) {
                Some(Record::Discount(d)) => d,
                _ => Discount::default(),
            };
            d.name = text(&form, "name");
            if d.name.is_empty() {
                d.name = w("rf_discount");
            }
            d.cents_per_l = c;
            d.brands = text(&form, "brands")
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            d.once = text(&form, "once") == "on";
            act::save(&mut st.k, phone, edit, Record::Discount(d))
                .map(Some)
                .map_err(|e| e.0)
        }
        k if k.starts_with("key:") => {
            let id = k.trim_start_matches("key:");
            for f in form.fields.iter().filter(|f| f.kind == TEXT) {
                if !f.value.trim().is_empty() {
                    phone.set_secret(&key_name(id, &f.key), f.value.trim());
                }
            }
            phone.run_job(refuel_logic::phone::jobs::REFRESH, true);
            say(win, &w("rf_key_saved"), false);
            Ok(None)
        }
        _ => Ok(None),
    };
    match result {
        Ok(id) => {
            st.form.changed = false;
            if form.kind == "first" {
                st.back_to.clear();
                win.set_screen(screen::TABS);
                win.set_tab(tab::MAP);
                refresh(win, st, phone);
                return;
            }
            if let Some(id) = id {
                st.undo = Some((id, false));
                say(win, &w("rf_saved_undo"), true);
            }
            page_back(win, st, phone);
        }
        Err(e) => {
            phone.log("form: couldn't save");
            win.set_fm_problem(fill("rf_save_problem", &[&e]).into());
        }
    }
}

/// Back from a form: Save your changes? when something changed.
pub fn form_back(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if st.form.kind == "first" {
        crate::screens::step1(win, st);
        return;
    }
    if st.form.changed {
        st.asking = "leave_form".into();
        win.set_ask_title(w("rf_save_changes").into());
        win.set_ask_text(SharedString::new());
        win.set_ask_yes(w("rf_save").into());
        win.set_ask_no(w("rf_dont_save").into());
        win.set_ask_danger(false);
        win.set_dialog(9);
        return;
    }
    page_back(win, st, phone);
}

/// The question's answer.
pub fn asked(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, yes: bool) {
    let what = std::mem::take(&mut st.asking);
    if crate::more::asked(win, phone, &what, yes) {
        return;
    }
    if what == "leave_form" {
        if yes {
            save_form(win, st, phone);
        } else {
            st.form.changed = false;
            page_back(win, st, phone);
        }
        return;
    }
    if let Some(id) = what
        .strip_prefix("unsave:")
        .or_else(|| what.strip_prefix("delete:"))
    {
        if yes {
            act::delete(&mut st.k, phone, id);
            st.undo = Some((id.to_string(), true));
            say(win, &w("rf_removed_undo"), true);
            if win.get_screen() == screen::FORM {
                // deleted from its own form: back to where the form was opened from
                st.form.changed = false;
                page_back(win, st, phone);
            } else if win.get_screen() == screen::SETTINGS {
                show_settings(win, st, phone);
            } else {
                refresh(win, st, phone);
            }
        }
    }
}

/// Settings rows that are Refuel's own lists: a car, a discount, an alert, a star, add one, a widget.
pub fn own_action(
    win: &RefuelWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    page: &str,
    id: &str,
    s: usize,
    r: usize,
) -> bool {
    match id {
        "rf_car" => {
            if let Some(c) = st.k.cars().get(r) {
                let cid = c.id.clone();
                open_form(win, st, phone, "car", Some(&cid));
            }
        }
        "rf_add_car" => open_form(win, st, phone, "car", None),
        "rf_discount" => {
            if let Some(d) = st.k.discounts().get(r) {
                let did = d.id.clone();
                open_form(win, st, phone, "discount", Some(&did));
            }
        }
        "rf_add_discount" => open_form(win, st, phone, "discount", None),
        "rf_alert" => {
            if let Some(a) = st.k.alerts().get(r) {
                let aid = a.id.clone();
                open_form(win, st, phone, "alert", Some(&aid));
            }
        }
        "rf_add_alert" => open_form(win, st, phone, "alert", None),
        "rf_set_home" | "rf_set_work" => {
            // three ways, so a person who never allows location can still set them
            let label = if id == "rf_set_home" { "home" } else { "work" };
            st.choosing = format!("place:{label}");
            win.set_choice_title(fill("rf_set_place_title", &[&place_name(label)]).into());
            win.set_choice_options(strings(vec![
                w("rf_place_here"),
                w("rf_place_map"),
                w("rf_place_search"),
            ]));
            let first = if phone.location_allowed() {
                0
            } else if st.view.is_some() {
                1
            } else {
                2
            };
            win.set_choice_index(first);
            win.set_dialog(1);
        }
        "rf_star" if page == pages::FUELS => {
            let all = Choice::all();
            let list: Vec<Choice> = all
                .iter()
                .copied()
                .filter(|c| c.charging() == (s == 1))
                .collect();
            if let Some(c) = list.get(r) {
                act::star(&mut st.k, &c.code());
                phone.run_job(refuel_logic::phone::jobs::SYNC, true);
            }
            show_settings(win, st, phone);
        }
        "rf_widget_cheapest" | "rf_widget_saved" => {
            let which = id.trim_start_matches("rf_widget_");
            if !phone.add_widget(which) {
                say(win, &w("rf_widgets_line"), false);
            }
        }
        _ => return false,
    }
    true
}

/// The bin, Refuel's records with their kind.
pub fn show_bin(win: &RefuelWindow, st: &Ui) {
    let items: Vec<BinItem> =
        st.k.bin()
            .into_iter()
            .map(|(_, r, _)| {
                let (title, line) = views::bin_line(&r);
                BinItem {
                    title: title.into(),
                    line: line.into(),
                }
            })
            .collect();
    win.set_bin_title(w("plenty_bin").into());
    win.set_bin_items(model(items));
    win.set_screen(screen::BIN);
}

/// Opened from a shortcut, a widget or a notification: `nearby`, `charging`, `calculator`, `station:<id>`.
pub fn opened(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, place: &str) {
    if !st.k.state.welcomed {
        return;
    }
    match place {
        "nearby" => {
            win.set_screen(screen::TABS);
            win.set_tab(tab::NEARBY);
        }
        "charging" => {
            act::choose(&mut st.k, "charging", false);
            win.set_screen(screen::TABS);
            win.set_tab(tab::NEARBY);
        }
        "saved" => {
            win.set_screen(screen::TABS);
            win.set_tab(tab::SAVED);
        }
        "fillup" => {
            open_form(win, st, phone, "fillup", None);
            return;
        }
        "calculator" => {
            open_calc(win, st, phone, None);
            return;
        }
        p if p.starts_with("station:") => {
            card_tapped(win, st, phone, p.trim_start_matches("station:"));
            return;
        }
        p if p == pages::FUEL_DATA => {
            crate::open_settings(win, st, phone, pages::FUEL_DATA);
            return;
        }
        _ => {}
    }
    refresh(win, st, phone);
}

/// Whether times show on a 24-hour clock (Format).
fn h24(st: &Ui, phone: &dyn AppPhone) -> bool {
    plenty_ui::region::Region::new(st.shared.region.clone(), &phone.country(), None, None)
        .use_24_hour()
}

fn parse_when(value: &str) -> Option<jiff::civil::DateTime> {
    jiff::civil::DateTime::strptime("%Y-%m-%d %H:%M", value.trim()).ok()
}

/// The When field: its value `2026-12-09 07:40`, and the date and the time in words on its two buttons.
fn when_field(label: &str, value: &str, h24: bool) -> Field {
    let mut f = field(PICK, "when", label, value);
    if let Some(d) = parse_when(value) {
        let date =
            plenty_ui::pick::Date::new(i32::from(d.year()), d.month() as u32, d.day() as u32);
        let time = plenty_ui::pick::Time::new(d.hour() as u32, d.minute() as u32);
        f.options = vec![date.shown().words, time.shown(h24).words];
    } else {
        f.options = vec![w("rf_pick_date"), w("rf_pick_time")];
    }
    f
}

fn show_date(win: &RefuelWindow, d: &plenty_ui::pick::Date) {
    let s = d.shown();
    win.set_dp_day(s.day.into());
    win.set_dp_month(s.month.into());
    win.set_dp_year(s.year.into());
    win.set_dp_words(s.words.into());
}

fn show_time(win: &RefuelWindow, t: &plenty_ui::pick::Time, h24: bool) {
    let s = t.shown(h24);
    win.set_tp_hour(s.hour.into());
    win.set_tp_minute(s.minute.into());
    win.set_tp_pm(s.pm);
    win.set_tp_words(s.words.into());
}

/// A When button: the date picker or the time picker, from the field's value.
pub fn pick_open(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, i: usize, time: bool) {
    let Some(f) = st.form.fields.get(i) else {
        return;
    };
    let now = jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| t.to_zoned(refuel_logic::phone::tz(phone)).datetime())
        .unwrap_or_default();
    let d = parse_when(&f.value).unwrap_or(now);
    let date = plenty_ui::pick::Date::new(i32::from(d.year()), d.month() as u32, d.day() as u32);
    let clock = plenty_ui::pick::Time::new(d.hour() as u32, d.minute() as u32);
    st.picking = Some((i, date, clock));
    let h = h24(st, phone);
    win.set_tp_h24(h);
    if time {
        show_time(win, &clock, h);
        win.set_dialog(14);
    } else {
        let region =
            plenty_ui::region::Region::new(st.shared.region.clone(), &phone.country(), None, None);
        let order = plenty_ui::pick::date_order(&region.date_format());
        win.set_dp_order(model(order.to_vec()));
        show_date(win, &date);
        win.set_dialog(13);
    }
}

/// A picker's arrows.
pub fn pick_step(win: &RefuelWindow, st: &mut Ui, time: bool, part: i32, by: i32) {
    let h = win.get_tp_h24();
    if let Some((_, date, clock)) = st.picking.as_mut() {
        if time {
            clock.step(part, by);
            show_time(win, clock, h);
        } else {
            date.step(part, by);
            show_date(win, date);
        }
    }
}

/// The time picker's am or pm.
pub fn pick_half(win: &RefuelWindow, st: &mut Ui, pm: bool) {
    let h = win.get_tp_h24();
    if let Some((_, _, clock)) = st.picking.as_mut() {
        clock.set_pm(pm);
        show_time(win, clock, h);
    }
}

/// Use (or Cancel) on a picker: the field takes the date and time.
pub fn pick_done(win: &RefuelWindow, st: &mut Ui, yes: bool) {
    let Some((i, date, clock)) = st.picking.take() else {
        return;
    };
    if !yes {
        return;
    }
    let value = format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        date.year, date.month, date.day, clock.hour, clock.minute
    );
    let h = win.get_tp_h24();
    if let Some(f) = st.form.fields.get_mut(i) {
        *f = when_field(&f.label.clone(), &value, h);
        st.form.changed = true;
    }
    show_form(win, st);
}
