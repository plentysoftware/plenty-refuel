//! On Android: the app's start, the shell's hooks (a refresh and the alerts in the background, the two widgets) and
//! the phone's side of the logic's `Phone` and the screens' [`crate::AppPhone`], all through Plenty Core's shell,
//! the shared map (`plenty_shell::map`) included.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Mutex;
use std::time::Duration;

use plenty_shell::phone::Phone as ShellPhone;
use plenty_sync::calendar_bridge::Zone as _;
use refuel_logic::keep::Kept;
use refuel_logic::phone::{jobs, Notice, Phone};
use refuel_logic::{views, w};
use slint::ComponentHandle as _;

use crate::RefuelWindow;

/// One hook at a time (a refresh and a widget's redraw never write the caches together).
static HOOKS: Mutex<()> = Mutex::new(());

const CHEAPEST: &str = "org.plentysoftware.refuel.CheapestWidget";
const SAVED: &str = "org.plentysoftware.refuel.SavedWidget";

/// Refuel's channels (§7.11), made once each start.
fn channels(p: &ShellPhone) {
    use plenty_shell::notify::{make_channel, Channel, Importance};
    for (key, id) in refuel::settings::CHANNELS {
        let name = match key {
            "notify.alerts" => "rf_n_alerts",
            "notify.big_changes" => "rf_n_big",
            "notify.wa_tomorrow" => "rf_n_wa",
            "notify.source_problem" => "rf_n_source",
            _ => "rf_n_fillup",
        };
        let importance = if key == "notify.alerts" {
            Importance::High
        } else {
            Importance::Default
        };
        let _ = make_channel(p, &Channel::new(id, &w(name), importance));
    }
}

/// The shell's phone, as the logic and the screens ask of it.
struct Android<'a>(&'a ShellPhone);

fn random() -> u64 {
    use std::io::Read;
    let mut b = [0u8; 8];
    let ok = std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut b))
        .is_ok();
    if ok {
        u64::from_le_bytes(b)
    } else {
        crate::now_ms() as u64
    }
}

impl Phone for Android<'_> {
    fn now(&self) -> i64 {
        crate::now_ms()
    }
    fn zone(&self) -> String {
        plenty_shell::zone::PhoneZone::new(self.0).id()
    }
    fn seed(&self) -> u64 {
        random()
    }
    fn data_dir(&self) -> Option<PathBuf> {
        self.0.files().map(|f| f.join("rust"))
    }
    fn secret(&self, name: &str) -> String {
        plenty_shell::secret::get(self.0, name).unwrap_or_default()
    }
    fn set_secret(&self, name: &str, value: &str) {
        let v = (!value.is_empty()).then_some(value);
        let _ = plenty_shell::secret::keep(self.0, name, v);
    }
    fn fetch(&self, req: &refuel::sources::Request) -> Result<String, String> {
        crate::fetch(req)
    }
    fn on_wifi(&self) -> bool {
        plenty_shell::media::unmetered(self.0)
    }
    fn show(&self, n: &Notice) {
        let note = plenty_shell::notify::Notice {
            id: n.id,
            channel: n.channel.clone(),
            title: n.title.clone(),
            text: n.text.clone(),
            open: n.open.clone(),
            ..plenty_shell::notify::Notice::default()
        };
        let _ = plenty_shell::notify::show_notice(self.0, &note);
    }
    fn run_job(&self, job: &str, network: bool) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(5),
            network,
        );
    }
    fn every(&self, job: &str, minutes: i64) {
        let name = format!("{job}_every");
        if minutes > 0 {
            let _ = plenty_shell::background::schedule(
                self.0,
                &name,
                plenty_shell::background::When::Every(minutes.max(15)),
                true,
            );
        } else {
            let _ = plenty_shell::background::cancel(self.0, &name);
        }
    }
    fn widgets_changed(&self) {
        let _ = plenty_shell::widget::refresh(self.0, CHEAPEST);
        let _ = plenty_shell::widget::refresh(self.0, SAVED);
    }
    fn log(&self, line: &str) {
        self.0.log(line);
    }
}

impl crate::AppPhone for Android<'static> {
    fn open_link(&self, url: &str) {
        let _ = plenty_shell::files::open_link(self.0, url);
    }
    fn open_system(&self, page: &str) {
        let _ = plenty_shell::files::open_system(self.0, page);
    }
    fn secure_screen(&self, on: bool) {
        let _ = plenty_shell::files::secure_screen(self.0, on);
    }
    fn ask(&self, permission: &str) {
        let which = match permission {
            "notifications" if !plenty_shell::notify::allowed(self.0) => {
                plenty_shell::permission::NOTIFICATIONS
            }
            "location" => plenty_shell::location::PERMISSION,
            _ => return,
        };
        let _ = plenty_shell::permission::ask(self.0, &[which]);
    }
    fn notifications_allowed(&self) -> bool {
        plenty_shell::notify::allowed(self.0)
    }
    fn location_allowed(&self) -> bool {
        plenty_shell::location::allowed(self.0)
    }
    fn here(&self) -> Option<(f64, f64)> {
        if !plenty_shell::location::allowed(self.0) {
            return None;
        }
        plenty_shell::location::recent(self.0, Duration::from_secs(10 * 60)).map(|p| (p.lat, p.lon))
    }
    fn country(&self) -> String {
        plenty_shell::phone::country(self.0).unwrap_or_else(|| "AU".into())
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(bool) + Send>) {
        let title = plenty_ui::words::word("plenty_core_lock_fingerprint").to_string();
        let cancel = plenty_ui::words::word("cancel").to_string();
        let _ = plenty_shell::biometric::ask(self.0, &title, &cancel, move |a| {
            then(matches!(a, plenty_shell::biometric::Answer::Yes))
        });
    }
    fn add_widget(&self, which: &str) -> bool {
        let class = if which == "saved" { SAVED } else { CHEAPEST };
        plenty_shell::widget::can_pin(self.0) && plenty_shell::widget::request_pin(self.0, class)
    }
    fn opened_at(&self) -> Option<String> {
        if !plenty_shell::widget::took_new_intent(self.0) {
            return None;
        }
        plenty_shell::widget::opened_at(self.0, &[])
    }
    fn set_shortcuts(&self) {
        let list = [
            (
                "nearby",
                w("rf_tab_nearby"),
                "plenty_notification",
                "nearby",
            ),
            (
                "charging",
                w("rf_charging"),
                "plenty_notification",
                "charging",
            ),
            (
                "calculator",
                w("rf_calculator"),
                "plenty_notification",
                "calculator",
            ),
        ];
        let refs: Vec<(&str, &str, &str, &str)> = list
            .iter()
            .map(|(a, b, c, d)| (*a, b.as_str(), *c, *d))
            .collect();
        let _ = plenty_shell::widget::set_shortcuts(self.0, &refs);
    }
    fn map_open(&self, style: &str, at: (f64, f64), zoom: f64) {
        let _ = plenty_shell::map::open(self.0, style, at.0, at.1, zoom);
        if let Some(win) = crate::window() {
            let size = win.window().size();
            let _ = plenty_shell::map::place(
                self.0,
                0,
                0,
                i32::try_from(size.width).unwrap_or(0),
                i32::try_from(size.height).unwrap_or(0),
            );
        }
    }
    fn map_close(&self) {
        let _ = plenty_shell::map::close(self.0);
    }
    fn map_pins(&self, geojson: &str) {
        let _ = plenty_shell::map::pins(self.0, geojson, refuel_logic::ACCENT, 0x1C1C1E);
    }
    fn map_me(&self, at: Option<(f64, f64)>) {
        let _ = plenty_shell::map::me(self.0, at);
    }
    fn map_go(&self, at: (f64, f64), zoom: f64) {
        let _ = plenty_shell::map::go(self.0, at.0, at.1, zoom);
    }
    fn map_gesture(&self, kind: &str, a: f32, b: f32, c: f32) {
        let scale = crate::window()
            .map(|w| w.window().scale_factor())
            .unwrap_or(1.0);
        let _ = match kind {
            "drag" => plenty_shell::map::drag(self.0, a * scale, b * scale),
            "zoom" => plenty_shell::map::zoom(self.0, a, b * scale, c * scale),
            _ => plenty_shell::map::tap(self.0, a * scale, b * scale),
        };
    }
    fn map_event(&self) -> Option<String> {
        plenty_shell::map::event(self.0)
    }
}

fn kept(p: &ShellPhone) -> Option<Kept> {
    Kept::open(&p.files()?.join("rust")).ok()
}

/// Background work: a refresh (prices, then alerts), and the charger lists.
fn background_hook(job: &str, p: &ShellPhone) -> bool {
    let Ok(_one) = HOOKS.lock() else { return false };
    let Some(mut k) = kept(p) else { return true };
    let android = Android(p);
    if job.starts_with(jobs::REFRESH) {
        let _ = refuel_logic::refresh::run(&mut k, &android, &[], None);
    }
    if job.starts_with(jobs::CHARGERS) || job.starts_with(jobs::REFRESH) {
        let at = k
            .labelled("home")
            .and_then(|h| Some((h.lat?, h.lon?)))
            .or(k.state.last_at);
        if let Some(at) = at {
            let r = k.settings.num("list.radius_km").max(5.0);
            let _ = refuel_logic::refresh::chargers(&mut k, &android, at, r);
        }
    }
    true
}

fn notification_hook(_action: &str, _note: i32, _p: &ShellPhone) {}

/// The two widgets (§5.16): Cheapest nearby (near Home, else where Refuel was last opened) and Saved stations.
fn widget_hook(
    widget: i32,
    _tap: Option<&str>,
    p: &ShellPhone,
) -> Option<plenty_shell::widget::WidgetView> {
    let k = kept(p)?;
    let now = crate::now_ms();
    let provider = plenty_shell::widget::provider_of(p, widget).unwrap_or_default();
    if provider.ends_with("SavedWidget") {
        let rows: Vec<plenty_shell::widget::WidgetRow> = views::saved_widget(&k, now)
            .into_iter()
            .map(|(name, price, change)| {
                plenty_shell::widget::WidgetRow::new()
                    .text("rf_row_name", &name)
                    .text("rf_row_price", &format!("{price}  {change}"))
                    .open("rf_row_name", "")
            })
            .collect();
        return Some(
            plenty_shell::widget::WidgetView::new("rf_widget_saved")
                .text("rf_saved_title", &w("rf_widget_saved"))
                .rows("rf_saved_list", "rf_saved_row", rows)
                .empty("rf_saved_list", "rf_saved_title")
                .open("rf_saved_root", ""),
        );
    }
    let view = plenty_shell::widget::WidgetView::new("rf_widget_cheapest")
        .open("rf_widget_root", "nearby");
    Some(match views::cheapest_widget(&k, now) {
        Some(c) => {
            let next = |i: usize| {
                c.more
                    .get(i)
                    .map(|(n, pr)| format!("{n} · {pr}"))
                    .unwrap_or_default()
            };
            view.text("rf_widget_title", &format!("{} · {}", c.title, c.age))
                .text("rf_widget_price", &c.price)
                .text("rf_widget_where", &c.station)
                .text("rf_widget_next1", &next(0))
                .text("rf_widget_next2", &next(1))
        }
        None => view
            .text("rf_widget_title", &w("rf_widget_empty"))
            .text("rf_widget_price", "")
            .text("rf_widget_where", "")
            .text("rf_widget_next1", "")
            .text("rf_widget_next2", ""),
    })
}

fn door_hook(_p: &ShellPhone) -> Option<Box<dyn plenty_sync::family::Door + '_>> {
    None
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    if slint::android::init(app).is_err() {
        return;
    }
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    channels(phone);
    if let Ok(win) = RefuelWindow::new() {
        crate::run(&win, Rc::new(Android(phone)));
        let _ = slint::ComponentHandle::run(&win);
    }
}

plenty_shell::app_hooks! {
    background: background_hook,
    door: door_hook,
    notification: notification_hook,
    widget: widget_hook,
}
