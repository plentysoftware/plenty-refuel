//! Plenty Refuel in Rust (design handover 1.0.0, outline 1.0.0): the screens wired to the app logic
//! (`refuel-logic`), the engine (`refuel`) and Plenty Core's pieces. The phone is reached only through [`AppPhone`]
//! (the shell on Android).

use std::cell::RefCell;
use std::rc::Rc;

use plenty_ui::settings::{ids, Page, Value};
use plenty_ui::shared::{Ctx, Nav, Shared, Tapped};
use refuel::fuel::Choice;
use refuel_logic::keep::Kept;
use refuel_logic::phone::{jobs, Phone};
use refuel_logic::views::{self, Card, Where};
use refuel_logic::{act, fill, pages, w, ACCENT, BAR};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

// Slint's generated code isn't held to the app's lints
#[allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    missing_docs
)]
mod ui {
    slint::include_modules!();
}
pub use ui::*;

plenty_ui::slint_glue!(RefuelWindow, app_icon);
plenty_ui::colour_glue!(RefuelWindow, 11);
plenty_ui::lock_glue!(RefuelWindow);
plenty_ui::join_glue!(RefuelWindow);

#[cfg(target_os = "android")]
mod android;
mod more;
mod screens;

/// Refuel's own icons (`ui/icons`, from the design handover).
fn app_icon(name: &str) -> Option<&'static [u8]> {
    match name {
        "pump" => Some(include_bytes!("../ui/icons/pump.svg")),
        "car" => Some(include_bytes!("../ui/icons/car.svg")),
        "calculator" => Some(include_bytes!("../ui/icons/calculator.svg")),
        "fill-up" => Some(include_bytes!("../ui/icons/fill-up.svg")),
        "plug" => Some(include_bytes!("../ui/icons/plug.svg")),
        "discount" => Some(include_bytes!("../ui/icons/discount.svg")),
        _ => None,
    }
}

/// The app's own icon, for the Settings header card.
const APP_ICON: &[u8] = include_bytes!("../ui/logo.svg");

/// The tabs.
pub mod tab {
    /// Map.
    pub const MAP: i32 = 0;
    /// Nearby.
    pub const NEARBY: i32 = 1;
    /// Saved.
    pub const SAVED: i32 = 2;
    /// Trends.
    pub const TRENDS: i32 = 3;
    /// Fill-ups.
    pub const FILLUPS: i32 = 4;
}

/// The screens.
pub mod screen {
    /// The tabs.
    pub const TABS: i32 = 0;
    /// Settings.
    pub const SETTINGS: i32 = 1;
    /// First open.
    pub const FIRST_OPEN: i32 = 2;
    /// First open's Step 1.
    pub const STEP1: i32 = 3;
    /// The bin.
    pub const BIN: i32 = 6;
    /// A page (a station, a charger, the calculator, a state).
    pub const PAGE: i32 = 7;
    /// A form.
    pub const FORM: i32 = 8;
    /// Help (Plenty Core's page).
    pub const HELP: i32 = 10;
    /// Send feedback (Plenty Core's page).
    pub const FEEDBACK: i32 = 11;
}

/// What the screens need from the phone besides what the logic needs (the shell on Android).
pub trait AppPhone: Phone {
    /// Countries the household's server has, with their copy on this phone: (code, name, state: "" none, "part",
    /// "kept", "fetching:<percent>").
    fn map_copies(&self) -> Vec<(String, String, String)> {
        Vec::new()
    }
    /// A country's copy: "get" (or carry on), "stop", "drop".
    fn map_copy(&self, _code: &str, _act: &str) -> Result<(), String> {
        Err(w("rf_copy_no_server"))
    }
    /// The join link the app was opened with (`plentyconnect://join?…`), if any.
    fn join_link_opened(&self) -> Option<String> {
        None
    }
    /// Plenty Core's join flow's phone side (the shell's `ShellJoin`, with Refuel's own join); None off the phone.
    fn join_host(&self) -> Option<std::rc::Rc<dyn plenty_ui::join_start::Host>> {
        None
    }
    /// Send feedback's details: (Android's version, its API level, the phone's maker and model).
    fn about_phone(&self) -> (String, i32, String) {
        ("?".into(), 0, String::new())
    }
    /// The privacy round's settings applied (offline mode, the proxy, What this app sent); a proxy's problem.
    fn privacy_apply(&self, _shared: &Shared) -> Option<String> {
        None
    }
    /// What this app sent's Clear this list.
    fn clear_sent(&self) {}
    /// What Privacy and security and About show of the privacy round.
    fn privacy(&self, _now: i64) -> plenty_ui::privacy::Privacy {
        plenty_ui::privacy::Privacy::default()
    }
    /// Opens a link (the privacy policy, Help, a state's sign-up page, directions).
    fn open_link(&self, _url: &str) {}
    /// One of Android's own settings pages (`notifications`, `app`).
    fn open_system(&self, _page: &str) {}
    /// Hide from screenshots.
    fn secure_screen(&self, _on: bool) {}
    /// Asks for a permission (`notifications`, `location`).
    fn ask(&self, _permission: &str) {}
    /// Notifications are allowed.
    fn notifications_allowed(&self) -> bool {
        true
    }
    /// Location is allowed (while Refuel is open).
    fn location_allowed(&self) -> bool {
        false
    }
    /// Where the phone is, roughly (only while Refuel is open; never sent).
    fn here(&self) -> Option<(f64, f64)> {
        None
    }
    /// The phone's own dark mode is on.
    fn phone_dark(&self) -> bool {
        true
    }
    /// The phone's region.
    fn country(&self) -> String {
        "AU".into()
    }
    /// Android's fingerprint prompt for App lock.
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(bool) + Send>) {
        then(false);
    }
    /// Asks the home screen to place a widget (`cheapest`, `saved`).
    fn add_widget(&self, _which: &str) -> bool {
        false
    }
    /// Where the app was opened (a shortcut, a widget, a notification), once.
    fn opened_at(&self) -> Option<String> {
        None
    }
    /// Sets the icon's shortcuts (Nearby, Charging, Charge calculator).
    fn set_shortcuts(&self) {}
    /// The map's style: the household's own map when its server has the country (Plenty Connect's maps), else
    /// OpenFreeMap when `fallback` allows it, else "" (no map).
    fn map_style(&self, dark: bool, fallback: bool) -> String {
        if fallback {
            plenty_ui::pins::style(&plenty_ui::pins::Tiles::OpenFreeMap, dark)
        } else {
            String::new()
        }
    }
    /// Opens the shared map under the screen (a style address, a centre, a zoom).
    fn map_open(&self, _style: &str, _at: (f64, f64), _zoom: f64) {}
    /// Takes the map away.
    fn map_close(&self) {}
    /// The map's pins (GeoJSON).
    fn map_pins(&self, _geojson: &str) {}
    /// The person's dot.
    fn map_me(&self, _at: Option<(f64, f64)>) {}
    /// Moves the map to a point.
    fn map_go(&self, _at: (f64, f64), _zoom: f64) {}
    /// A drag, a pinch and a tap handed on (logical pixels).
    fn map_gesture(&self, _kind: &str, _a: f32, _b: f32, _c: f32) {}
    /// The map's next event line ("pin <id>", "moved …"), if any.
    fn map_event(&self) -> Option<String> {
        None
    }
    /// Plenty Connect's client, when the shell has one.
    fn client(&self) -> Option<std::sync::Arc<plenty_sync::Client>> {
        None
    }
    /// This phone's name (for joining).
    fn device_name(&self) -> String {
        "Phone".into()
    }
    /// Writes a backup into the folder the person picked (its address).
    fn backup_to_folder(&self, _k: &Kept, _tree: &str) -> Result<(), String> {
        Ok(())
    }
    /// Android's share sheet with files: (name, type, bytes) each.
    fn share_files(&self, _files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        Err(w("rf_move_failed"))
    }
    /// Opens one file the person picks: its bytes.
    /// Saves a file where the person chooses (Android's "create a document" picker): whether it was written.
    fn save_file(
        &self,
        _name: &str,
        _mime: &str,
        _bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        then(false);
    }
    /// This phone's address on the Wi-Fi and the app's package, for Send to a device nearby; None off the Wi-Fi.
    fn nearby(&self) -> Option<(String, String)> {
        None
    }
    fn pick_file(&self, _mime: &str, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        then(None);
    }
    /// Picks a folder (kept across restarts): its address.
    fn pick_folder(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Scans a QR code with the camera: its text.
    fn scan_code(&self, _prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Other ways to sync's state, for its pages.
    fn other_sync_status(&self) -> Option<plenty_ui::settings::OtherSync> {
        None
    }
    /// Pairs with another phone: shows a code (`scanned` None) or uses a scanned one; `check` asks the person to
    /// check the six digits; `then` hears the other phone's name, or the problem in words ("" when stopped).
    fn pair(
        &self,
        _scanned: Option<String>,
        _show: Box<dyn Fn(String) + Send + Sync>,
        _check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        _stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        then(Err(w("plenty_sync_no_wifi")));
    }
    /// A sync with the paired phones now; `then` hears the problem in words, if any.
    fn other_sync(&self, _manual: bool, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Unpairs the paired phone at `row`.
    fn unpair(&self, _row: usize) {}
}

thread_local! {
    /// The window, for answers that come back later on the screen's thread.
    static WINDOW: RefCell<Option<slint::Weak<RefuelWindow>>> = const { RefCell::new(None) };
    /// The state and the phone, for answers that come back later on the screen's thread.
    static STATE: RefCell<Option<(St, Rc<dyn AppPhone>)>> = const { RefCell::new(None) };
}

/// The window, while the app is open.
pub(crate) fn window() -> Option<RefuelWindow> {
    WINDOW.with(|w| w.borrow().as_ref().and_then(|w| w.upgrade()))
}

/// Runs `f` with the state and the phone (on the screen's thread), unless something else has the state.
pub(crate) fn with_state(f: impl FnOnce(&mut Ui, &dyn AppPhone)) {
    let got = STATE.with(|s| s.borrow().as_ref().map(|(st, p)| (st.clone(), p.clone())));
    if let Some((st, phone)) = got {
        if let Ok(mut s) = st.try_borrow_mut() {
            f(&mut s, phone.as_ref());
        }
    }
}

/// Everything the screens keep while the app is open.
pub struct Ui {
    pub(crate) k: Kept,
    pub(crate) nav: Nav,
    pub(crate) shared: Shared,
    /// The last save or delete, for Undo: (id, it was a delete).
    pub(crate) undo: Option<(String, bool)>,
    /// Where the phone is (only while open).
    pub(crate) here: Option<(f64, f64)>,
    /// The map's view, and the pin chosen on it.
    pub(crate) view: Option<plenty_ui::pins::View>,
    pub(crate) pin: String,
    pub(crate) map_open: bool,
    /// Other's menu is open.
    pub(crate) menu_open: bool,
    /// The page on screen 7, the form on screen 8.
    pub(crate) page: screens::PageKind,
    pub(crate) form: screens::Form,
    /// Where Back from a page goes (the screen and the page).
    pub(crate) back_to: Vec<(i32, screens::PageKind)>,
    /// Fill-ups' chosen car ("" for all), Trends' period (index).
    pub(crate) fill_car: String,
    pub(crate) period: usize,
    /// What a yes on the question does.
    pub(crate) asking: String,
    /// The answer to a pending choice that isn't a setting (a pill).
    pub(crate) choosing: String,
    /// Home or Work while the place search is open ("" otherwise).
    pub(crate) place_for: String,
    /// The join link last opened with, so it opens Join Plenty Connect once.
    pub(crate) join_link_seen: String,
    /// Choose what to export or bring in: the ticks, and which ("export", "import").
    pub(crate) parts: Vec<bool>,
    pub(crate) parts_for: String,
    /// Saved's cards chosen by holding (their ids).
    pub(crate) selected: Vec<String>,
    /// The form field a date or time picker is for, and what's being picked.
    pub(crate) picking: Option<(usize, plenty_ui::pick::Date, plenty_ui::pick::Time)>,
    /// What Map's search last went to.
    pub(crate) found: String,
}

impl Ui {
    fn ctx(&self, phone: &dyn AppPhone) -> Ctx {
        let today = jiff::Timestamp::from_millisecond(phone.now())
            .map(|t| t.to_zoned(refuel_logic::phone::tz(phone)).date())
            .unwrap_or(jiff::civil::date(2026, 1, 1));
        Ctx {
            app: {
                let mut a = pages::app();
                a.widgets = screens::widget_rows();
                a
            },
            bar: BAR,
            accent: ACCENT,
            phone_country: phone.country(),
            phone_first_day: None,
            today: (
                i32::from(today.year()),
                today.month() as u32,
                today.day() as u32,
            ),
            licence: "GPL-3.0".into(),
            credits: pages::credits(),
            internet: true,
            your_data: more::your_data(),
            lock: {
                let l = self.lock();
                (l.on, l.after_ms)
            },
            online: screens::online_rows(&self.k),
            privacy: phone.privacy(phone.now()),
        }
    }

    fn lists(&self, phone: &dyn AppPhone) -> pages::Lists {
        let main = self.k.main_car().map(|c| c.id).unwrap_or_default();
        pages::Lists {
            cars: self
                .k
                .cars()
                .into_iter()
                .map(|c| (c.name.clone(), c.line(), c.id == main))
                .collect(),
            discounts: self
                .k
                .discounts()
                .into_iter()
                .map(|d| {
                    let line = format!(
                        "{} · {}",
                        refuel::money::cents_word(d.cents_per_l),
                        if d.brands.is_empty() {
                            w("rf_every_station")
                        } else {
                            d.brands.join(", ")
                        }
                    );
                    (d.name, line)
                })
                .collect(),
            alerts: self
                .k
                .alerts()
                .into_iter()
                .map(|a| (a.name.clone(), String::new()))
                .collect(),
            sources: pages::SourceFacts {
                keys: refuel_logic::refresh::keys_here(phone),
                server_has: if more::joined(phone) {
                    self.k.asked().server_has
                } else {
                    Vec::new()
                },
                failing: self.k.asked().failing,
                nsw_line: None,
            },
            home: self
                .k
                .labelled("home")
                .map(|p| (p.name, act::ha(&self.k, "home"))),
            work: self
                .k
                .labelled("work")
                .map(|p| (p.name, act::ha(&self.k, "work"))),
        }
    }

    pub(crate) fn page(&self, phone: &dyn AppPhone) -> Page {
        let s = &self.k.settings;
        let lists = self.lists(phone);
        self.nav.page(&self.shared, &self.ctx(phone), &|id| {
            match id {
                ids::CONNECT => return Some(more::connect_page(self, phone)),
                ids::BACKUPS => return Some(more::backups_page(self, phone)),
                ids::PERMISSIONS => {
                    return Some(pages::permissions(
                        phone.location_allowed(),
                        phone.notifications_allowed(),
                    ))
                }
                _ => {}
            }
            if let Some(p) = more::other_sync_page(phone, id) {
                return Some(p);
            }
            pages::own_page(id, s, &lists).map(|mut p| {
                // Map and list › On this phone: each country the household's server has, kept here for no signal
                // (Plenty Core 0.33.0's download that carries on); a row's place is its country (`map_copy_tapped`)
                if id == pages::MAP_LIST {
                    let rows: Vec<plenty_ui::settings::Row> = phone
                        .map_copies()
                        .into_iter()
                        .map(|(_, name, state)| plenty_ui::settings::Row::Action {
                            title: name,
                            info: Some(match state.as_str() {
                                "kept" => w("rf_copy_kept"),
                                "part" => w("rf_copy_part"),
                                x if x.starts_with("fetching:") => {
                                    fill("rf_copy_fetching", &[x.trim_start_matches("fetching:")])
                                }
                                _ => w("rf_copy_none"),
                            }),
                            id: "map_copy",
                            value: Some(match state.as_str() {
                                "kept" => w("rf_copy_remove"),
                                "part" => w("rf_copy_carry_on"),
                                x if x.starts_with("fetching:") => w("rf_copy_stop"),
                                _ => w("rf_copy_keep"),
                            }),
                            danger: false,
                            icon: Some("download"),
                        })
                        .collect();
                    if !rows.is_empty() {
                        p.sections.push(plenty_ui::settings::Section {
                            label: Some(w("rf_copy_section")),
                            rows,
                        });
                    }
                }
                p
            })
        })
    }

    /// App lock, kept beside the shared settings.
    fn lock(&self) -> plenty_ui::lock::Lock {
        plenty_ui::lock::Lock::from_prefs(&self.k.state.shared)
    }

    /// Keeps the shared settings and App lock.
    fn keep_prefs(&mut self, lock: Option<&plenty_ui::lock::Lock>) {
        let l = lock.cloned().unwrap_or_else(|| self.lock());
        let mut m = self.shared.to_prefs();
        m.extend(l.to_prefs());
        self.k.state.shared = m;
        let _ = self.k.save();
    }

    /// The point lists and the map look around: here, else Home, else where Refuel was last opened.
    pub(crate) fn at(&self) -> Option<(f64, f64)> {
        self.here
            .or_else(|| self.k.labelled("home").and_then(|p| Some((p.lat?, p.lon?))))
            .or(self.k.state.last_at)
    }

    pub(crate) fn radius(&self) -> f64 {
        self.k.settings.num("list.radius_km").max(2.0)
    }
}

pub(crate) type St = Rc<RefCell<Ui>>;

pub(crate) fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

pub(crate) fn strings(v: Vec<String>) -> ModelRc<SharedString> {
    model(v.into_iter().map(SharedString::from).collect())
}

fn icon(n: &str) -> slint::Image {
    app_icon(n)
        .or_else(|| plenty_ui::icons::svg(n))
        .and_then(|b| slint::Image::load_from_svg_data(b).ok())
        .unwrap_or_default()
}

fn tabs() -> ModelRc<Tab> {
    let t = |label: &str, i: &str| Tab {
        label: w(label).into(),
        icon: icon(i),
        action: false,
    };
    model(vec![
        t("rf_tab_map", "place"),
        t("rf_tab_nearby", "list"),
        t("rf_tab_saved", "star"),
        t("rf_tab_trends", "history"),
        t("rf_tab_fillups", "pump"),
    ])
}

fn apply_look(win: &RefuelWindow, st: &Ui, phone: &dyn AppPhone) {
    apply_theme(win, &st.shared.choices, phone.phone_dark(), BAR, ACCENT);
}

pub(crate) fn card(c: &Card) -> CardData {
    CardData {
        id: c.id.clone().into(),
        initial: c.initial.clone().into(),
        name: c.name.clone().into(),
        line2: c.line2.clone().into(),
        line3: c.line3.clone().into(),
        big: c.big.clone().into(),
        small: c.small.clone().into(),
        struck: c.struck,
        tag: c.tag,
        grey: c.grey,
        label: false,
        selected: false,
    }
}

fn label_card(text: &str) -> CardData {
    CardData {
        name: text.into(),
        label: true,
        ..CardData::default()
    }
}

/// The fuel bar and Other's menu.
fn show_bar(win: &RefuelWindow, st: &Ui) {
    // about four chips fit beside Other; bigger touch targets leave room for three
    let fits = if st.shared.choices.big_touch { 3 } else { 4 };
    let (bar, menu) = views::fuel_bar(&st.k, fits);
    let more = |c: &views::Chip| MoreChip {
        id: c.id.clone().into(),
        label: c.label.clone().into(),
        chosen: c.chosen,
        bolt: c.bolt,
        starred: c.starred,
        section: c.section.clone().into(),
    };
    win.set_bar(model(bar.iter().map(more).collect()));
    win.set_menu(model(menu.iter().map(more).collect()));
    win.set_menu_open(st.menu_open);
    win.set_charging(act::chosen(&st.k).charging());
}

fn where_now(st: &Ui, phone: &dyn AppPhone, search: &str) -> Option<Where> {
    Some(Where {
        at: st.at()?,
        radius_km: st.radius(),
        search: search.to_string(),
        now: phone.now(),
    })
}

/// The list Nearby (and the map) show now, for the chosen fuel or charging.
pub(crate) fn list_now(st: &Ui, phone: &dyn AppPhone, search: &str) -> (String, Vec<Card>) {
    let Some(wh) = where_now(st, phone, search) else {
        return (String::new(), Vec::new());
    };
    match act::chosen(&st.k) {
        Choice::Fuel(f) => views::nearby_fuel(&st.k, f, &wh),
        c => views::nearby_charging(&st.k, c, &wh),
    }
}

fn clear_tab(win: &RefuelWindow) {
    win.set_pills(strings(Vec::new()));
    win.set_pill_chosen(-1);
    win.set_numbers(model(Vec::new()));
    win.set_units(strings(Vec::new()));
    win.set_band_spoken(SharedString::new());
    win.set_list_line(SharedString::new());
    win.set_cards(model(Vec::new()));
    win.set_tab_items(model(Vec::new()));
    win.set_empty_line(SharedString::new());
    win.set_empty_button(SharedString::new());
    win.set_empty_second(SharedString::new());
}

const PERIODS: [(&str, i64); 4] = [
    ("rf_7_days", 7),
    ("rf_30_days", 30),
    ("rf_3_months", 91),
    ("rf_12_months", 365),
];

fn show_tab(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let t = win.get_tab();
    let search = win.get_search().to_string();
    clear_tab(win);
    show_bar(win, st);
    let car = st.k.current_car();
    let chosen = act::chosen(&st.k);
    if t != tab::SAVED {
        st.selected.clear();
    }
    win.set_selecting(!st.selected.is_empty());
    win.set_select_count(fill("rf_n_chosen", &[&st.selected.len().to_string()]).into());
    match t {
        tab::MAP | tab::NEARBY => {
            win.set_tab_title(
                w(if t == tab::MAP {
                    "rf_tab_map"
                } else {
                    "rf_tab_nearby"
                })
                .into(),
            );
            win.set_search_hint(
                w(if t == tab::MAP {
                    "rf_search_place"
                } else if chosen.charging() {
                    "rf_search_chargers"
                } else {
                    "rf_search_stations"
                })
                .into(),
            );
            let (line, cards) = list_now(st, phone, &search);
            if t == tab::MAP {
                screens::show_map(win, st, phone, &cards);
                return;
            }
            let mut pills = Vec::new();
            if let Some(c) = car.as_ref() {
                pills.push(c.pill(chosen.charging()));
            }
            pills.push(fill("rf_within", &[&refuel::model::trim(st.radius())]));
            win.set_pills(strings(pills));
            win.set_list_line(line.into());
            if st.at().is_none() {
                win.set_empty_line(w("rf_no_place").into());
                win.set_empty_button(w("rf_allow_location").into());
                win.set_empty_second(w("rf_save_home").into());
            } else if chosen.charging() {
                win.set_empty_line(w("rf_nothing_near_chargers").into());
                win.set_empty_button(w("rf_open_charger_maps").into());
            } else {
                win.set_empty_line(w("rf_nothing_near").into());
                win.set_empty_button(w("rf_open_fuel_data").into());
            }
            win.set_cards(model(cards.iter().map(card).collect()));
        }
        tab::SAVED => {
            win.set_tab_title(w("rf_tab_saved").into());
            win.set_search_hint(w("rf_search_saved").into());
            let fuel = chosen
                .fuel()
                .or_else(|| car.as_ref().and_then(|c| c.fuel))
                .unwrap_or(refuel::fuel::Fuel::U91);
            let mut all = Vec::new();
            for (label, cards) in views::saved(&st.k, fuel, st.at(), &search, phone.now()) {
                all.push(label_card(&label));
                all.extend(cards.iter().map(|c| CardData {
                    selected: st.selected.contains(&c.id),
                    ..card(c)
                }));
            }
            win.set_cards(model(all));
            win.set_empty_line(w("rf_saved_empty").into());
            win.set_empty_button(w("rf_find_station").into());
        }
        tab::TRENDS => {
            win.set_tab_title(w("rf_tab_trends").into());
            win.set_search_hint(w("rf_search_place").into());
            screens::show_trends(win, st, phone);
        }
        _ => {
            win.set_tab_title(w("rf_tab_fillups").into());
            win.set_search_hint(w("rf_search_fillups").into());
            screens::show_fillups(win, st, phone, &search);
        }
    }
    if t != tab::MAP && st.map_open {
        phone.map_close();
        st.map_open = false;
    }
}

pub(crate) fn refresh(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    apply_look(win, st, phone);
    if win.get_screen() == screen::TABS {
        show_tab(win, st, phone);
    } else if st.map_open {
        phone.map_close();
        st.map_open = false;
    }
}

pub(crate) fn show_settings(win: &RefuelWindow, st: &Ui, phone: &dyn AppPhone) {
    let p = st.page(phone);
    let main = st.nav.depth() == 0;
    win.set_settings_title(p.title.clone().into());
    win.set_settings_header(if main {
        w("app_home_name").into()
    } else {
        p.title.clone().into()
    });
    win.set_settings_line(p.description.clone().into());
    let s = &st.k.settings;
    let lists = st.lists(phone);
    let icon = st.nav.header_icon(&st.shared, &st.ctx(phone), &|id| {
        pages::own_page(id, s, &lists)
    });
    let (img, has, is_app) = settings_header_icon(&icon, APP_ICON);
    win.set_settings_header_icon(img);
    win.set_settings_has_header_icon(has);
    win.set_settings_header_is_app(is_app);
    win.set_settings_sections(settings_sections(&p));
}

/// Join Plenty Connect: Plenty Core's one flow over everything (Plenty Core 0.33.0).
pub(crate) fn open_join(win: &RefuelWindow, phone: &dyn AppPhone) {
    if let Some(host) = phone.join_host() {
        join_open(win, host);
    }
}

/// Opened with a join link (`plentyconnect://join?…`): Join Plenty Connect opens with the link in its box. Each link
/// once.
fn join_link_opened(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(link) = phone.join_link_opened() else {
        return;
    };
    if st.join_link_seen == link || plenty_sync::link::JoinLink::read(&link).is_none() {
        return;
    }
    st.join_link_seen = link.clone();
    open_join(win, phone);
    plenty_join_with(|f| f.typed(&link));
    plenty_join_show(win);
}

/// Help: Refuel's own questions, then the family's.
fn open_help(win: &RefuelWindow) {
    let own: Vec<(String, String)> = (1..=5)
        .map(|i| (w(&format!("rf_help_q{i}")), w(&format!("rf_help_a{i}"))))
        .collect();
    let items: Vec<HelpItem> = plenty_ui::help::items(&own)
        .into_iter()
        .map(|(q, a)| HelpItem {
            question: q.into(),
            answer: a.into(),
        })
        .collect();
    win.set_help_items(model(items));
    win.set_screen(screen::HELP);
}

/// Android's version from its API level ("16" for 36), for Send feedback's details.
pub(crate) fn android_version(sdk: i32) -> String {
    match sdk {
        36 => "16",
        35 => "15",
        34 => "14",
        33 => "13",
        31 | 32 => "12",
        30 => "11",
        29 => "10",
        28 => "9",
        26 | 27 => "8",
        _ => "?",
    }
    .into()
}

/// What Send feedback's tick box adds.
fn feedback_details(phone: &dyn AppPhone) -> String {
    let (android, sdk, phone_name) = phone.about_phone();
    plenty_ui::feedback::details(
        &w("app_name"),
        Some(refuel_logic::VERSION),
        None,
        &android,
        sdk,
        "",
        &phone_name,
    )
}

pub(crate) fn say(win: &RefuelWindow, text: &str, undo: bool) {
    win.set_message_undo(undo);
    win.set_message(text.into());
}

/// Settings opened at a page (or the main page with "").
pub(crate) fn open_settings(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, page: &str) {
    st.nav = Nav::default();
    if !page.is_empty() {
        st.nav.open(page);
    }
    win.set_screen(screen::SETTINGS);
    if st.map_open {
        phone.map_close();
        st.map_open = false;
    }
    show_settings(win, st, phone);
}

fn settings_tapped(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, s: usize, r: usize) {
    let page = st.page(phone);
    let Some(row) = page.sections.get(s).and_then(|x| x.rows.get(r)).cloned() else {
        return;
    };
    // Map and list › On this phone: the row is its country
    if matches!(
        row.base(),
        plenty_ui::settings::Row::Action { id: "map_copy", .. }
    ) {
        let page = st.page(phone);
        let first = page
            .sections
            .get(s)
            .and_then(|sec| {
                sec.rows.iter().position(|x| {
                    matches!(x, plenty_ui::settings::Row::Action { id: "map_copy", .. })
                })
            })
            .unwrap_or(0);
        if let Some((code, _, state)) = phone.map_copies().get(r.saturating_sub(first)).cloned() {
            let act = match state.as_str() {
                "kept" => "drop",
                x if x.starts_with("fetching:") => "stop",
                _ => "get",
            };
            match phone.map_copy(&code, act) {
                Ok(()) if act == "get" => say(win, &w("rf_copy_started"), false),
                Ok(()) => {}
                Err(e) => say(win, &e, false),
            }
            if st.map_open {
                phone.map_close();
                st.map_open = false;
            }
        }
        show_settings(win, st, phone);
        return;
    }
    if let plenty_ui::settings::Row::Action { id, .. } = row.base() {
        let id: &str = id;
        if screens::own_action(win, st, phone, &page.id, id, s, r) {
            return;
        }
    }
    if let plenty_ui::settings::Row::Page { page: p, .. } = row.base() {
        if let Some(state) = p.strip_prefix("refuel_state_") {
            screens::open_state(win, st, phone, state);
            return;
        }
    }
    match st.nav.tap(&row) {
        Tapped::Opened => show_settings(win, st, phone),
        Tapped::Choose {
            title,
            options,
            chosen,
        } => {
            st.choosing.clear();
            win.set_choice_title(title.into());
            win.set_choice_options(strings(options));
            win.set_choice_index(chosen as i32);
            win.set_dialog(1);
        }
        Tapped::Set(key, v) => set_value(win, st, phone, &key, &v),
        Tapped::Action(id) if more::other_sync_action(win, st, phone, &id, r) => {}
        Tapped::Action(id) => settings_action(win, st, phone, &id),
        Tapped::Colour => {
            if let plenty_ui::settings::Row::Colour {
                title,
                key,
                palette,
                chosen,
                ..
            } = row.base().clone()
            {
                open_colour(win, &title, key, &palette, chosen);
            }
        }
        Tapped::Open(url) => phone.open_link(&url),
        Tapped::Join => open_join(win, phone),
        Tapped::Move(m) => more::moved(win, st, phone, m),
        Tapped::Nothing => {}
    }
}

fn set_value(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str, v: &Value) {
    if let Some(label) = key
        .strip_prefix("places.")
        .and_then(|k| k.strip_suffix("_ha"))
    {
        act::set_ha(&mut st.k, phone, label, matches!(v, Value::Bool(true)));
    } else if st.shared.set(key, v) {
        st.keep_prefs(None);
        if key == "plenty_secure_screen" {
            phone.secure_screen(matches!(v, Value::Bool(true)));
        }
        if key == "plenty_offline" || key == "plenty_proxy" {
            if let Some(problem) = phone.privacy_apply(&st.shared) {
                say(win, &problem, false);
            }
        }
    } else if pages::set(&mut st.k.settings, key, v) {
        // Remind me to log a fill-up turns its notifications on too (they're off until asked for)
        if key == "fillups.remind" && matches!(v, Value::Bool(true)) {
            act::set(
                &mut st.k,
                phone,
                "notify.fillup_reminder",
                serde_json::Value::Bool(true),
            );
        }
        let json = match v {
            Value::Bool(b) => serde_json::Value::Bool(*b),
            Value::Int(i) => serde_json::Value::from(*i),
            Value::Text(t) => serde_json::Value::String(t.clone()),
        };
        act::set(&mut st.k, phone, key, json);
    }
    let _ = st.k.save();
    apply_look(win, st, phone);
    show_settings(win, st, phone);
}

fn settings_action(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    match id {
        // What this app sent's Clear this list (the privacy round)
        x if x == plenty_ui::privacy::CLEAR_SENT => {
            phone.clear_sent();
            show_settings(win, st, phone);
        }
        // Plenty Core 0.33.0's own Help and Send feedback pages (Help opened the GitHub README, Send feedback the mail
        // chooser straight away)
        "help" => open_help(win),
        "help_web" => phone.open_link(&plenty_ui::help::web_page(&pages::app())),
        "android_notifications" => phone.open_system("notifications"),
        "plenty_bin" | "bin" | "recycle_bin" => screens::show_bin(win, st),
        "app_lock" => {
            let lock = st.lock();
            let purpose = if lock.on {
                plenty_ui::lock::Purpose::TurnOff
            } else {
                plenty_ui::lock::Purpose::TurnOn
            };
            open_lock(win, purpose, &lock);
        }
        "sync_now" => {
            say(win, &w("plenty_connect_syncing"), false);
            phone.run_job(jobs::SYNC, true);
            phone.run_job(jobs::REFRESH, true);
        }
        // every way in to joining opens Plenty Core's one flow (Use Plenty Connect, or Scan and Paste)
        "paste" | "scan" | "join" => open_join(win, phone),
        "leave" | "leave_all" => more::leave_ask(win, st, id == "leave_all"),
        "notifications" => {
            if phone.notifications_allowed() {
                phone.open_system("notifications");
            } else {
                phone.ask("notifications");
            }
        }
        "location" => {
            if phone.location_allowed() {
                phone.open_system("app");
            } else {
                phone.ask("location");
            }
        }
        "android_permissions" => phone.open_system("app"),
        "plenty_software" => phone.open_link(plenty_ui::actions::WEBSITE),
        "feedback" => {
            win.set_fb_details(feedback_details(phone).into());
            win.set_screen(screen::FEEDBACK);
        }
        "privacy_link" => phone.open_link("https://apps.plentysoftware.org/privacy/"),
        "made_by" | "source" => phone.open_link("https://github.com/plentysoftware/plenty-refuel"),
        "reset_settings" => {
            st.k.settings = refuel::settings::Settings::default();
            let _ = st.k.save();
            show_settings(win, st, phone);
        }
        other if more::data_action(win, st, phone, other) => {}
        _ => phone.log(&format!("settings: {id} not here yet")),
    }
}

/// Undo: a save goes (to the bin if it was sent), a delete comes back.
fn undo(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if let Some((id, was_delete)) = st.undo.take() {
        if was_delete {
            act::put_back(&mut st.k, phone, &id);
        } else {
            act::undo(&mut st.k, phone, &id);
        }
    }
    win.set_message(SharedString::new());
    refresh(win, st, phone);
}

/// Starts the app on the window.
pub fn run(win: &RefuelWindow, phone: Rc<dyn AppPhone>) {
    let dir = phone
        .data_dir()
        .unwrap_or_else(|| std::env::temp_dir().join("refuel"));
    let Ok(k) = Kept::open(&dir) else {
        phone.log("start: the store couldn't open");
        return;
    };
    let shared = Shared::from_prefs(&k.state.shared);
    // the privacy round at the start (Plenty Core 0.33.0)
    let _ = phone.privacy_apply(&shared);
    let st: St = Rc::new(RefCell::new(Ui {
        k,
        nav: Nav::default(),
        shared,
        undo: None,
        here: None,
        view: None,
        pin: String::new(),
        map_open: false,
        menu_open: false,
        page: screens::PageKind::None,
        form: screens::Form::default(),
        back_to: Vec::new(),
        fill_car: String::new(),
        period: 1,
        asking: String::new(),
        choosing: String::new(),
        place_for: String::new(),
        join_link_seen: String::new(),
        parts: Vec::new(),
        parts_for: String::new(),
        selected: Vec::new(),
        picking: None,
        found: String::new(),
    }));
    words(win);
    win.set_tabs(tabs());
    {
        let mut s = st.borrow_mut();
        phone.secure_screen(s.shared.hide_screens);
        if s.k.state.welcomed {
            win.set_screen(screen::TABS);
            let opens = s.k.settings.text("list.opens_on");
            win.set_tab(if opens == "nearby" {
                tab::NEARBY
            } else {
                tab::MAP
            });
        } else {
            win.set_screen(screen::FIRST_OPEN);
        }
        s.here = phone.here();
        if let Some(h) = s.here {
            s.k.state.last_at = Some(h);
            let _ = s.k.save();
        }
        refresh(win, &mut s, phone.as_ref());
    }
    // a refresh soon after opening, then on the person's schedule; Plenty Connect's sync every 15 minutes once joined
    phone.run_job(jobs::REFRESH, true);
    if more::joined(phone.as_ref()) {
        phone.every(jobs::SYNC, 15);
        phone.run_job(jobs::SYNC, true);
    }
    {
        let s = st.borrow();
        let every =
            s.k.settings
                .num("sources.refresh")
                .min(s.k.settings.num("alerts.interval"))
                .max(15.0);
        phone.every(jobs::REFRESH, every as i64);
        phone.every(jobs::CHARGERS, 24 * 60);
    }
    wire(win, &st, &phone);
    STATE.with(|s| *s.borrow_mut() = Some((st.clone(), phone.clone())));
    WINDOW.with(|w| *w.borrow_mut() = Some(win.as_weak()));
    {
        let weak = win.as_weak();
        wire_colour(win, move |key, colour| {
            let Some(win) = weak.upgrade() else { return };
            with_state(|s, phone| {
                s.shared.set(key, &Value::Int(i64::from(colour)));
                s.keep_prefs(None);
                apply_look(&win, s, phone);
                show_settings(&win, s, phone);
            });
        });
    }
    {
        let (st_get, st_put, w2, p2) = (st.clone(), st.clone(), win.as_weak(), phone.clone());
        wire_lock(
            win,
            move || st_get.try_borrow().map(|s| s.lock()).unwrap_or_default(),
            move |lock, outcome| {
                let Ok(mut s) = st_put.try_borrow_mut() else {
                    return;
                };
                s.keep_prefs(Some(&lock));
                if let Some(win) = w2.upgrade() {
                    if let Some(plenty_ui::lock::Outcome::On(said)) = outcome {
                        win.set_message(said.as_str().into());
                    }
                    if win.get_screen() == screen::SETTINGS {
                        show_settings(&win, &s, p2.as_ref());
                    }
                }
            },
            {
                let p3 = phone.clone();
                move |then| p3.ask_fingerprint(then)
            },
        );
    }
    phone.set_shortcuts();
    {
        let mut s = st.borrow_mut();
        let lock = s.lock();
        if lock.locks(phone.now()) {
            open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
        }
        if let Some(place) = phone.opened_at() {
            screens::opened(win, &mut s, phone.as_ref(), &place);
        }
        join_link_opened(win, &mut s, phone.as_ref());
    }
    // the map's events each fifth of a second; the lists from the cache every 30 seconds
    let timer = slint::Timer::default();
    {
        let (weak, st, phone) = (win.as_weak(), st.clone(), phone.clone());
        let mut ticks: u32 = 0;
        timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(200),
            move || {
                let (Some(win), Ok(mut s)) = (weak.upgrade(), st.try_borrow_mut()) else {
                    return;
                };
                ticks = ticks.wrapping_add(1);
                while let Some(line) = phone.map_event() {
                    screens::map_event(&win, &mut s, phone.as_ref(), &line);
                }
                if let Some(place) = phone.opened_at() {
                    screens::opened(&win, &mut s, phone.as_ref(), &place);
                }
                if ticks.is_multiple_of(5) {
                    join_link_opened(&win, &mut s, phone.as_ref());
                }
                if ticks.is_multiple_of(150) {
                    if let Some(h) = phone.here() {
                        s.here = Some(h);
                        phone.map_me(Some(h));
                    }
                    if win.get_screen() == screen::TABS && !s.menu_open {
                        show_tab(&win, &mut s, phone.as_ref());
                    }
                }
            },
        );
    }
    std::mem::forget(timer);
}

fn words(win: &RefuelWindow) {
    let fo = plenty_ui::first_open::one_screen_join(&w("app_name"), &w("rf_promise"));
    win.set_fo_title(fo.title.into());
    win.set_fo_body(fo.body.into());
    win.set_fo_main(w("rf_start_fresh").into());
    win.set_fo_second(w("rf_bring_in_backup").into());
    win.set_fo_third(w("rf_join_connect").into());
    win.set_fo_link(w("rf_privacy_link").into());
    win.set_w_save(w("rf_save").into());
    win.set_w_settings(w("settings").into());
    win.set_w_cheapest(w("rf_cheapest").into());
    win.set_w_closest(w("rf_closest").into());
    win.set_w_calculator(w("rf_calculator").into());
    win.set_w_locate(w("rf_go_to_me").into());
    win.set_w_add_fillup(w("rf_add_fillup").into());
    win.set_w_next(w("rf_next").into());
    win.set_w_skip(w("rf_skip").into());
    win.set_w_save_place(w("rf_save_place").into());
    win.set_more_label(w("rf_other").into());
    win.set_menu_footer(w("rf_menu_footer").into());
    win.set_calc_from_label(w("rf_charge_now").into());
    win.set_calc_to_label(w("rf_charge_to").into());
    win.set_bin_explain(w("plenty_bin_explain").replace("%1$d", "30").into());
    win.set_bin_nothing(w("plenty_bin_nothing").into());
    win.set_bin_empty_label(w("plenty_bin_empty").into());
    win.set_bin_restore(w("plenty_bin_restore").into());
    win.set_w_move_earlier(w("rf_move_earlier").into());
    win.set_w_move_later(w("rf_move_later").into());
    win.set_w_delete(w("rf_delete_to_bin").into());
    win.set_w_delete_one(w("rf_delete").into());
    win.set_w_stop_selecting(w("rf_stop_selecting").into());
    win.set_w_cancel(w("cancel").into());
    win.set_w_close(w("rf_close").into());
    win.set_pick_date_title(w("rf_pick_date").into());
    win.set_pick_time_title(w("rf_pick_time").into());
}

fn wire(win: &RefuelWindow, st: &St, phone: &Rc<dyn AppPhone>) {
    macro_rules! on {
        ($name:ident, |$w:ident, $s:ident, $p:ident $(, $a:ident : $t:ty)*| $body:block) => {{
            let (weak, st, phone) = (win.as_weak(), st.clone(), phone.clone());
            win.$name(move |$($a: $t),*| {
                let Some($w) = weak.upgrade() else { return Default::default() };
                let Ok(mut guard) = st.try_borrow_mut() else { return Default::default() };
                let $s: &mut Ui = &mut guard;
                let $p: &dyn AppPhone = phone.as_ref();
                $body
            });
        }};
    }
    on!(on_refresh, |win, st, phone| {
        refresh(&win, st, phone);
    });
    on!(on_undo, |win, st, phone| {
        undo(&win, st, phone);
    });
    on!(on_tab_chosen, |win, st, phone, i: i32| {
        screens::close_beside(&win, st);
        win.set_tab(i);
        win.set_search(SharedString::new());
        st.menu_open = false;
        refresh(&win, st, phone);
    });
    on!(on_settings_opened, |win, st, phone| {
        open_settings(&win, st, phone, "");
    });
    on!(on_searched, |win, st, phone, t: SharedString| {
        if win.get_tab() == tab::MAP {
            screens::map_search(&win, st, phone, &t);
        }
        show_tab(&win, st, phone);
    });
    on!(on_bar_chosen, |win, st, phone, id: SharedString| {
        act::choose(&mut st.k, &id, false);
        show_tab(&win, st, phone);
    });
    on!(on_bar_more, |win, st, phone| {
        st.menu_open = true;
        show_bar(&win, st);
        let _ = phone;
    });
    on!(on_menu_look, |win, st, phone, id: SharedString| {
        act::choose(&mut st.k, &id, true);
        st.menu_open = false;
        show_tab(&win, st, phone);
    });
    on!(on_menu_star, |win, st, phone, id: SharedString| {
        act::star(&mut st.k, &id);
        phone.run_job(jobs::SYNC, true);
        show_bar(&win, st);
    });
    on!(on_menu_closed, |win, st, phone| {
        st.menu_open = false;
        show_tab(&win, st, phone);
    });
    on!(on_pill_tapped, |win, st, phone, i: i32| {
        screens::pill_tapped(&win, st, phone, i.max(0) as usize);
    });
    on!(on_card_tapped, |win, st, phone, id: SharedString| {
        screens::card_tapped(&win, st, phone, &id);
    });
    on!(on_card_held, |win, st, phone, id: SharedString| {
        screens::card_held(&win, st, phone, &id);
    });
    on!(on_empty_second_tapped, |win, st, phone| {
        screens::set_place(&win, st, phone, "home", 2);
    });
    on!(on_empty_tapped, |win, st, phone| {
        screens::empty_tapped(&win, st, phone);
    });
    on!(on_calculator_opened, |win, st, phone| {
        screens::open_calc(&win, st, phone, None);
    });
    on!(on_map_moved, |win, st, phone, dx: f32, dy: f32| {
        let _ = (win, st);
        phone.map_gesture("drag", dx, dy, 0.0);
    });
    on!(on_map_zoomed, |win, st, phone, f: f32, x: f32, y: f32| {
        let _ = (win, st);
        phone.map_gesture("zoom", f, x, y);
    });
    on!(on_map_tapped, |win, st, phone, x: f32, y: f32| {
        let _ = (win, st);
        phone.map_gesture("tap", x, y, 0.0);
    });
    on!(on_map_locate, |win, st, phone| {
        screens::locate(&win, st, phone);
    });
    on!(on_add_tapped, |win, st, phone| {
        screens::open_form(&win, st, phone, "fillup", None);
    });
    on!(on_fo_start, |win, st, phone| {
        let _ = phone;
        screens::step1(&win, st);
    });
    on!(on_fo_backup, |win, st, phone| {
        open_settings(&win, st, phone, ids::YOUR_DATA);
    });
    on!(on_fo_join, |win, st, phone| {
        let _ = st;
        open_join(&win, phone);
    });
    on!(on_link_done, |win, st, phone, text: SharedString| {
        // the dialog now only searches for a place (joining is Plenty Core's flow)
        if !st.place_for.is_empty() {
            screens::place_searched(&win, st, phone, &text);
        }
    });
    on!(on_help_web, |win, st, phone| {
        settings_action(&win, st, phone, "help_web");
    });
    on!(on_fb_sent, |win,
                     st,
                     phone,
                     email: bool,
                     message: SharedString,
                     add: bool| {
        let _ = st;
        let form = plenty_ui::feedback::Form::new(&pages::app(), &feedback_details(phone));
        let link = if email {
            form.email(&message, add)
        } else {
            form.github(&message, add)
        };
        match link {
            Some(l) => phone.open_link(&l),
            None => say(&win, &w("plenty_core_feedback_empty"), false),
        }
    });
    on!(on_qr_closed, |win, st, phone| {
        let _ = (win, st, phone);
        more::code_closed();
    });
    on!(on_pt_toggled, |win, st, phone, i: i32, on: bool| {
        let _ = (win, phone);
        more::parts_toggled(st, i.max(0) as usize, on);
    });
    on!(on_pt_done, |win, st, phone| {
        more::parts_done(&win, st, phone);
    });
    on!(on_bar_arranged, |win,
                          st,
                          phone,
                          id: SharedString,
                          by: i32| {
        for _ in 0..by.unsigned_abs().min(8) {
            act::move_star(&mut st.k, &id, by < 0);
        }
        phone.run_job(jobs::SYNC, true);
        show_bar(&win, st);
    });
    on!(on_sel_close, |win, st, phone| {
        screens::select_close(&win, st, phone);
    });
    on!(on_sel_move, |win, st, phone, earlier: bool| {
        screens::select_move(&win, st, phone, earlier);
    });
    on!(on_sel_delete, |win, st, phone| {
        screens::select_delete(&win, st, phone);
    });
    on!(on_fm_pick, |win, st, phone, i: i32, time: bool| {
        screens::pick_open(&win, st, phone, i.max(0) as usize, time);
    });
    on!(on_dp_stepped, |win, st, phone, part: i32, by: i32| {
        let _ = phone;
        screens::pick_step(&win, st, false, part, by);
    });
    on!(on_tp_stepped, |win, st, phone, part: i32, by: i32| {
        let _ = phone;
        screens::pick_step(&win, st, true, part, by);
    });
    on!(on_tp_half, |win, st, phone, pm: bool| {
        let _ = phone;
        screens::pick_half(&win, st, pm);
    });
    on!(on_pick_done, |win, st, phone, yes: bool| {
        let _ = phone;
        screens::pick_done(&win, st, yes);
    });
    on!(on_fo_privacy, |win, st, phone| {
        let _ = (win, st);
        phone.open_link("https://apps.plentysoftware.org/privacy/");
    });
    on!(on_s1_done, |win, st, phone| {
        screens::step1_done(&win, st, phone);
    });
    on!(on_s_skip, |win, st, phone| {
        act::welcomed(&mut st.k);
        win.set_screen(screen::TABS);
        refresh(&win, st, phone);
    });
    on!(on_page_back, |win, st, phone| {
        screens::page_back(&win, st, phone);
    });
    on!(on_pg_tapped, |win, st, phone, id: SharedString| {
        screens::page_tapped(&win, st, phone, &id);
    });
    on!(on_pg_main_tapped, |win, st, phone| {
        screens::page_main(&win, st, phone);
    });
    on!(on_pg_star, |win, st, phone| {
        screens::page_star(&win, st, phone);
    });
    on!(on_calc_moved, |win, st, phone| {
        screens::calc_changed(&win, st, phone);
    });
    on!(on_calc_kw_chosen, |win, st, phone, _i: i32| {
        screens::calc_changed(&win, st, phone);
    });
    on!(on_fm_text, |win, st, phone, i: i32, t: SharedString| {
        let _ = phone;
        screens::form_set(&win, st, i.max(0) as usize, Some(t.to_string()), None);
    });
    on!(on_fm_chip, |win, st, phone, i: i32, j: i32| {
        let _ = phone;
        screens::form_set(&win, st, i.max(0) as usize, None, Some(j.max(0) as usize));
    });
    on!(on_fm_choose, |win, st, phone, i: i32| {
        let _ = phone;
        screens::form_choose(&win, st, i.max(0) as usize);
    });
    on!(on_fm_delete, |win, st, phone| {
        let _ = phone;
        screens::form_delete(&win, st);
    });
    on!(on_fm_switch, |win, st, phone, i: i32, on: bool| {
        let _ = phone;
        let v = if on { "on".to_string() } else { String::new() };
        screens::form_set(&win, st, i.max(0) as usize, Some(v), None);
    });
    on!(on_fm_save, |win, st, phone| {
        screens::save_form(&win, st, phone);
    });
    on!(on_form_back, |win, st, phone| {
        screens::form_back(&win, st, phone);
    });
    on!(on_asked, |win, st, phone, yes: bool| {
        screens::asked(&win, st, phone, yes);
    });
    on!(on_settings_back, |win, st, phone| {
        if st.nav.back() {
            show_settings(&win, st, phone);
        } else {
            win.set_screen(if st.k.state.welcomed {
                screen::TABS
            } else {
                screen::FIRST_OPEN
            });
            refresh(&win, st, phone);
        }
    });
    on!(
        on_settings_searched,
        |win, st, phone, text: SharedString| {
            st.nav.query = text.to_string();
            show_settings(&win, st, phone);
        }
    );
    on!(on_settings_tapped, |win, st, phone, s: i32, r: i32| {
        settings_tapped(&win, st, phone, s.max(0) as usize, r.max(0) as usize);
    });
    on!(
        on_settings_toggled,
        |win, st, phone, s: i32, r: i32, _on: bool| {
            settings_tapped(&win, st, phone, s.max(0) as usize, r.max(0) as usize);
        }
    );
    on!(on_chose, |win, st, phone, i: i32| {
        if !st.choosing.is_empty() {
            screens::chose(&win, st, phone, i);
        } else {
            let pick = (i >= 0).then_some(i as usize);
            if let Some((key, v)) = st.nav.chose(pick) {
                set_value(&win, st, phone, &key, &v);
            }
        }
    });
    on!(on_bin_restored, |win, st, phone, i: i32| {
        if let Some((id, _, _)) = st.k.bin().get(i.max(0) as usize).cloned() {
            act::put_back(&mut st.k, phone, &id);
        }
        screens::show_bin(&win, st);
    });
    on!(on_bin_empty, |win, st, phone| {
        let _ = st.k.store.empty_bin(phone.now(), true);
        screens::show_bin(&win, st);
    });
}

/// Now, in ms since 1970.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Sends one request for the logic (https only, with its headers): the answer's text.
pub fn fetch(req: &refuel::sources::Request) -> Result<String, String> {
    let headers: Vec<(&str, &str)> = req
        .headers
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let limits = plenty_sync::http::FetchLimits {
        connect: std::time::Duration::from_secs(8),
        total: std::time::Duration::from_secs(90),
        max_bytes: 48 * 1024 * 1024,
    };
    plenty_sync::http::fetch_limited(&req.url, limits, &headers)
        .map_err(|e| e.to_string())
        .and_then(|b| String::from_utf8(b).map_err(|_| w("rf_bad_answer")))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake(std::path::PathBuf);
    impl Phone for Fake {
        fn now(&self) -> i64 {
            1_797_382_800_000
        }
        fn zone(&self) -> String {
            "Australia/Brisbane".into()
        }
        fn seed(&self) -> u64 {
            1
        }
        fn data_dir(&self) -> Option<std::path::PathBuf> {
            Some(self.0.clone())
        }
    }
    impl AppPhone for Fake {}

    #[test]
    fn the_app_starts_and_every_tab_and_settings_page_shows() {
        let dir = std::env::temp_dir().join(format!("refuel-app-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let Ok(win) = RefuelWindow::new() else {
            // no window system here: the screens are checked on the phone
            return;
        };
        let phone: Rc<dyn AppPhone> = Rc::new(Fake(dir.clone()));
        run(&win, phone.clone());
        assert_eq!(win.get_screen(), screen::FIRST_OPEN);
        win.invoke_fo_start();
        assert_eq!(win.get_screen(), screen::STEP1);
        win.invoke_s1_done();
        assert_eq!(win.get_screen(), screen::FORM);
        win.invoke_fm_save();
        for t in 0..5 {
            win.invoke_tab_chosen(t);
        }
        win.invoke_settings_opened();
        assert_eq!(win.get_screen(), screen::SETTINGS);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
