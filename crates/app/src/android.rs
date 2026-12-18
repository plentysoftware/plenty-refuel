//! On Android: the app's start, the shell's hooks (a refresh and the alerts in the background, the two widgets) and
//! the phone's side of the logic's `Phone` and the screens' [`crate::AppPhone`], all through Plenty Core's shell,
//! the shared map (`plenty_shell::map`) included.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use plenty_shell::phone::Phone as ShellPhone;
use plenty_sync::calendar_bridge::Zone as _;
use plenty_sync::{AppInfo, Client, SystemClock};
use refuel_logic::keep::Kept;
use refuel_logic::phone::{jobs, Notice, Phone};
use refuel_logic::server::Server;
use refuel_logic::{views, w};
use slint::ComponentHandle as _;

use crate::RefuelWindow;

/// One hook at a time (a refresh and a widget's redraw never write the caches together).
static HOOKS: Mutex<()> = Mutex::new(());

/// Plenty Connect's client, made once.
static CLIENT: OnceLock<Option<Arc<Client>>> = OnceLock::new();

/// The household server's country maps and their token, and when they were last asked for (Plenty Connect 0.34.0's
/// maps, as Plenty Find uses them).
static MAPS: Mutex<(Option<plenty_sync::maptiles::Maps>, i64)> = Mutex::new((None, 0));

/// The client: its details in a store in the app's own folder (`connect`), signing with a Keystore key.
fn client(p: &ShellPhone) -> Option<Arc<Client>> {
    CLIENT
        .get_or_init(|| {
            let files = p.files()?;
            let store = Arc::new(plenty_store::Store::open(&files.join("connect")).ok()?);
            let key = plenty_shell::android::KeystoreKey::for_phone(
                p,
                &plenty_shell::key_alias(refuel_logic::APP),
            )
            .ok()?;
            let info = AppInfo {
                app: refuel_logic::APP.into(),
                version: refuel_logic::VERSION.into(),
                group: plenty_shell::phone::group(p),
                install: plenty_shell::phone::install(p),
            };
            Some(Arc::new(Client::new(
                info,
                Arc::new(plenty_sync::http::UreqHttp::new()),
                Arc::new(key),
                store,
                Arc::new(SystemClock),
            )))
        })
        .clone()
}

/// The household's server for a refresh: Plenty Connect's signed link, with what the server offers.
struct Connect {
    client: Arc<Client>,
    features: Vec<String>,
}

impl Server for Connect {
    fn features(&self) -> Vec<String> {
        self.features.clone()
    }
    fn get(&self, path: &str) -> Result<serde_json::Value, String> {
        self.client.call("GET", path, None).map_err(|e| e.message)
    }
}

/// The server, when this phone is joined and the server answers hello.
fn connect(p: &ShellPhone) -> Option<Connect> {
    let client = client(p).filter(|c| c.is_joined())?;
    let hello = client.hello().ok()?;
    let features = hello
        .get("features")
        .and_then(serde_json::Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    Some(Connect { client, features })
}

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
    fn client(&self) -> Option<Arc<Client>> {
        client(self.0)
    }
    fn map_copies(&self) -> Vec<(String, String, String)> {
        let maps = MAPS.lock().ok().and_then(|m| m.0.clone());
        let copying = COPYING
            .lock()
            .ok()
            .and_then(|c| c.as_ref().map(|x| (x.0.clone(), x.1, x.2)));
        let mut out = Vec::new();
        for c in maps
            .map(|m| m.countries)
            .unwrap_or_default()
            .into_iter()
            .filter(|c| c.ready)
        {
            let Some(path) = copy_path(self.0, &c.code) else {
                continue;
            };
            let state = match &copying {
                Some((code, done, total)) if *code == c.code => {
                    format!(
                        "fetching:{}",
                        if *total > 0 { done * 100 / total } else { 0 }
                    )
                }
                _ if path.exists() => "kept".into(),
                _ if plenty_sync::download::so_far(&path) > 0 => "part".into(),
                _ => String::new(),
            };
            out.push((
                c.code.clone(),
                plenty_ui::region::country_name(&c.code),
                state,
            ));
        }
        out
    }
    fn map_copy(&self, code: &str, act: &str) -> Result<(), String> {
        let path = copy_path(self.0, code).ok_or_else(|| w("rf_copy_failed"))?;
        match act {
            "get" => copy_start(self.0, code),
            "stop" => {
                if let Ok(g) = COPYING.lock() {
                    if let Some(x) = g.as_ref().filter(|x| x.0 == code) {
                        x.3.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                }
                Ok(())
            }
            _ => {
                let _ = std::fs::remove_file(&path);
                plenty_sync::download::forget(&path);
                Ok(())
            }
        }
    }
    fn map_style(&self, dark: bool, fallback: bool) -> String {
        let now = crate::now_ms();
        // a copy kept on this phone first: the map with no signal
        let kept: Vec<String> = MAPS
            .lock()
            .ok()
            .and_then(|m| m.0.clone())
            .map(|m| m.countries)
            .unwrap_or_default()
            .iter()
            .filter_map(|c| copy_path(self.0, &c.code).filter(|p| p.exists()))
            .map(|p| format!("pmtiles://file://{}", p.display()))
            .collect();
        if !kept.is_empty() {
            let glyphs = client(self.0)
                .filter(|c| c.is_joined())
                .and_then(|c| c.last_worked().or_else(|| c.home()).or_else(|| c.away()))
                .zip(MAPS.lock().ok().and_then(|m| m.0.clone()))
                .map(|(base, m)| plenty_sync::maptiles::server_files(&base, &m).glyphs)
                .unwrap_or_default();
            let files = plenty_sync::maptiles::Files {
                tiles: kept,
                glyphs,
            };
            return plenty_sync::maptiles::style(&files, dark, false);
        }
        let joined = client(self.0).filter(|c| c.is_joined());
        if let Some(c) = joined.clone() {
            // asked again at most once an hour, away from the screen; the next map opened uses the answer
            let due = MAPS.lock().map(|m| now - m.1 > 3_600_000).unwrap_or(false);
            if due {
                if let Ok(mut m) = MAPS.lock() {
                    m.1 = now;
                }
                std::thread::spawn(move || {
                    if let Ok(maps) = plenty_sync::maptiles::list(&c) {
                        if let Ok(mut m) = MAPS.lock() {
                            m.0 = Some(maps);
                        }
                    }
                });
            }
        }
        let base = joined.and_then(|c| c.last_worked().or_else(|| c.home()).or_else(|| c.away()));
        if let (Some(base), Ok(m)) = (base, MAPS.lock()) {
            if let Some(maps) = m.0.as_ref().filter(|x| x.token_ok(now)) {
                let files = plenty_sync::maptiles::server_files(&base, maps);
                if !files.tiles.is_empty() {
                    return plenty_sync::maptiles::style(&files, dark, false);
                }
            }
        }
        if fallback {
            plenty_ui::pins::style(&plenty_ui::pins::Tiles::OpenFreeMap, dark)
        } else {
            String::new()
        }
    }
    fn join_link_opened(&self) -> Option<String> {
        plenty_shell::widget::opened_link(self.0, "plentyconnect")
    }
    fn join_host(&self) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        let p: &'static ShellPhone = self.0;
        let host = plenty_shell::join::ShellJoin::new(
            p,
            &w("app_name"),
            move || client(p).is_some_and(|c| c.is_joined() && !c.needs_rejoin()),
            move |link, _now| {
                let c = client(p).ok_or_else(|| w("plenty_connect_bad_link"))?;
                let name = plenty_shell::phone::device_name(p);
                c.join(&link, &name, None).map_err(|e| e.message)?;
                let _ = slint::invoke_from_event_loop(|| {
                    let Some(win) = crate::window() else { return };
                    crate::with_state(|st, phone| crate::more::joined_now(&win, st, phone));
                });
                Ok(())
            },
        )
        .with_syncs(vec![w("rf_syncs")]);
        Some(Rc::new(host))
    }
    fn about_phone(&self) -> (String, i32, String) {
        let sdk = plenty_shell::phone::sdk(self.0);
        (
            crate::android_version(sdk),
            sdk,
            plenty_shell::phone::device_name(self.0),
        )
    }
    fn clear_sent(&self) {
        plenty_shell::privacy_round::clear_sent();
    }
    fn privacy_apply(&self, shared: &plenty_ui::shared::Shared) -> Option<String> {
        privacy_on(self.0, shared)
    }
    fn privacy(&self, now: i64) -> plenty_ui::privacy::Privacy {
        let offset = jiff::Timestamp::from_millisecond(now)
            .map(|t| i64::from(t.to_zoned(refuel_logic::phone::tz(self)).offset().seconds()) * 1000)
            .unwrap_or(0);
        plenty_shell::privacy_round::privacy(
            plenty_shell::privacy_round::online_pieces(true),
            plenty_shell::privacy_round::genuine(self.0),
            now,
            offset,
        )
    }
    fn device_name(&self) -> String {
        plenty_shell::phone::device_name(self.0)
    }
    fn backup_to_folder(&self, k: &Kept, tree: &str) -> Result<(), String> {
        backup_to_tree(self.0, k, tree)
    }
    fn share_files(&self, files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        let mut paths = Vec::new();
        for (name, mime, bytes) in files {
            let path = plenty_shell::files::shared_file(self.0, name)
                .ok_or_else(|| w("rf_move_failed"))?;
            std::fs::write(&path, bytes).map_err(|_| w("rf_move_failed"))?;
            paths.push((path, mime.clone()));
        }
        plenty_shell::files::share_files(self.0, &paths, "Plenty Refuel")
    }
    fn save_file(
        &self,
        name: &str,
        mime: &str,
        bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        let p: &'static ShellPhone = self.0;
        let _ =
            plenty_shell::files::pick(
                p,
                &plenty_shell::files::Pick::Create(mime.into(), name.into()),
                move |got| {
                    then(got.is_some_and(|address| {
                        plenty_shell::files::write(p, &address, &bytes).is_ok()
                    }))
                },
            );
    }
    fn nearby(&self) -> Option<(String, String)> {
        let host = plenty_shell::net::local_address(self.0)?.to_string();
        Some((host, plenty_shell::phone::package(self.0)?))
    }
    fn pick_file(&self, mime: &str, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        let p: &'static ShellPhone = self.0;
        let _ = plenty_shell::files::pick(
            p,
            &plenty_shell::files::Pick::Open(mime.into()),
            move |got| {
                then(
                    got.and_then(|address| plenty_shell::files::read(p, &address).ok())
                        .filter(|b| b.len() < 64 * 1024 * 1024),
                );
            },
        );
    }
    fn pick_folder(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Folder, move |got| {
            then(got)
        });
    }
    fn scan_code(&self, prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let _ = plenty_shell::files::pick(
            self.0,
            &plenty_shell::files::Pick::Code(prompt.into()),
            then,
        );
    }
    fn other_sync_status(&self) -> Option<plenty_ui::settings::OtherSync> {
        let keep = sync_keep(self.0)?;
        let now = crate::now_ms();
        let s = keep.status();
        let paired = keep
            .pairs(now)
            .into_iter()
            .map(|p| plenty_ui::settings::Paired {
                last: s.pair_sync.get(&p.id).copied().unwrap_or(0),
                problem: s.pair_problem.get(&p.id).cloned(),
                name: p.name,
            })
            .collect();
        Some(plenty_ui::settings::OtherSync {
            app: w("app_name"),
            phone: true,
            folder: false,
            paired,
            running: plenty_sync::phone::runner::running(&keep),
            folder_name: None,
            lock: keep.lock().name().into(),
            folder_last: 0,
            folder_problem: None,
            every: 60,
            now,
        })
    }
    fn pair(
        &self,
        scanned: Option<String>,
        show: Box<dyn Fn(String) + Send + Sync>,
        check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        stop: Arc<AtomicBool>,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        use plenty_sync::phone::runner::{pair_scan, pair_show, PairProblem};
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
                then(Err(w("plenty_sync_no_wifi")));
                return;
            };
            let name = plenty_shell::phone::device_name(p);
            let ask = |n: &str, c: &str| check(n.to_string(), c.to_string());
            let now = crate::now_ms;
            let r = match scanned {
                Some(text) => pair_scan(
                    &keep,
                    refuel_logic::devices::APP,
                    &name,
                    &wifi,
                    &text,
                    &ask,
                    &now,
                ),
                None => pair_show(
                    &keep,
                    refuel_logic::devices::APP,
                    &name,
                    &wifi,
                    &|l| show(l.to_string()),
                    &ask,
                    &stop,
                    &now,
                ),
            };
            then(
                r.map(|n| {
                    if n.is_empty() {
                        w("plenty_sync_phone")
                    } else {
                        n
                    }
                })
                .map_err(|e| match e {
                    PairProblem::NoWifi => w("plenty_sync_no_wifi"),
                    PairProblem::NotACode => w("plenty_sync_not_a_code"),
                    PairProblem::OtherApp(a) => refuel_logic::fill("plenty_sync_other_app", &[&a]),
                    PairProblem::CantConnect => w("plenty_sync_cant_connect"),
                    PairProblem::Itself => w("plenty_sync_itself"),
                    PairProblem::Stopped => String::new(),
                    PairProblem::NotPaired => w("plenty_sync_not_paired"),
                }),
            );
        });
    }
    fn other_sync(&self, manual: bool, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            let ran = other_sync_here(
                p,
                if manual {
                    plenty_sync::phone::runner::NOW_MS
                } else {
                    plenty_sync::phone::runner::BACKGROUND_MS
                },
                manual,
            );
            then(ran.problem);
        });
    }
    fn unpair(&self, row: usize) {
        if let Some(keep) = sync_keep(self.0) {
            if let Some(p) = keep.pairs(crate::now_ms()).into_iter().nth(row) {
                keep.remove_pair(&p.id, true, crate::now_ms());
            }
        }
    }
}

fn kept(p: &ShellPhone) -> Option<Kept> {
    Kept::open(&p.files()?.join("rust")).ok()
}

/// A backup into the folder the person picked (Android's document tree), keeping the newest 7 there.
fn backup_to_tree(p: &ShellPhone, k: &Kept, tree: &str) -> Result<(), String> {
    use plenty_sync::phone::folder::Folder;
    use std::io::Write;
    let android = Android(p);
    let bytes = refuel_logic::data::backup(k, &android)?;
    let folder = plenty_shell::files::TreeFolder::new(p, tree);
    let name = refuel_logic::data::backup_name(&android);
    let mut out = folder.write(None, &name).map_err(|e| e.to_string())?;
    out.write_all(&bytes).map_err(|e| e.to_string())?;
    drop(out);
    let mut names: Vec<String> = folder
        .list(None)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|l| l.name)
        .filter(|n| n.starts_with("plenty-refuel-") && n.ends_with(".zip"))
        .collect();
    names.sort();
    while names.len() > 7 {
        let old = names.remove(0);
        let _ = folder.remove(None, &old);
    }
    Ok(())
}

/// Other ways to sync's place (`<no-backup>/plenty_sync`), made once.
fn sync_keep(p: &ShellPhone) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
    static KEEP: OnceLock<Arc<plenty_sync::phone::keep::Keep>> = OnceLock::new();
    if let Some(k) = KEEP.get() {
        return Some(k.clone());
    }
    let dir = p.no_backup()?.join("plenty_sync");
    let sealer = plenty_shell::secret::KeystoreSealer::sync(p).ok()?;
    let keep = plenty_sync::phone::keep::Keep::new(dir, Box::new(sealer));
    Some(KEEP.get_or_init(|| Arc::new(keep)).clone())
}

/// One sync with the paired phones, here and now; then the next one is set.
fn other_sync_here(
    p: &ShellPhone,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    use plenty_sync::phone::runner::{self, App};
    let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
        return runner::Ran::default();
    };
    let Ok(_one) = HOOKS.lock() else {
        return runner::Ran::default();
    };
    let Some(k) = kept(p) else {
        return runner::Ran::default();
    };
    let joined = client(p).is_some_and(|c| c.is_joined());
    let store = refuel_logic::devices::Phones {
        store: &k.store,
        joined,
    };
    let name = plenty_shell::phone::device_name(p);
    let app = App {
        app: refuel_logic::devices::APP,
        name: &name,
        collections: vec![refuel::model::COLLECTION.to_string()],
        store: &store,
        phone: true,
        folder: false,
        files: false,
    };
    let open = |_: &str| -> Option<Box<dyn plenty_sync::phone::folder::Folder>> { None };
    let ran = runner::run(
        &keep,
        &app,
        &wifi,
        &open,
        &|| None,
        listen_ms,
        manual,
        &crate::now_ms,
    );
    if keep.is_set_up(crate::now_ms()) {
        let _ = plenty_shell::background::schedule(
            p,
            refuel_logic::devices::JOB,
            plenty_shell::background::When::Once(refuel_logic::devices::next_in(
                crate::now_ms(),
                60,
            )),
            false,
        );
    }
    ran
}

/// Background work: Other ways to sync, Plenty Connect's sync, a refresh (the server's prices first when joined,
/// then the states' own, then alerts), the charger lists, and a backup a day.
/// A country's map kept on this phone (Settings › Map and list › On this phone; Plenty Core 0.33.0's download
/// that carries on): the file, beside its `.part` while it comes.
fn copy_path(p: &ShellPhone, code: &str) -> Option<PathBuf> {
    p.files()
        .map(|f| f.join("rust").join("maps").join(format!("{code}.pmtiles")))
}

/// A copy being fetched: (country, bytes so far, the whole size, its Stop).
type Copying = (String, u64, u64, Arc<std::sync::atomic::AtomicBool>);

/// The copy being fetched now.
static COPYING: Mutex<Option<Copying>> = Mutex::new(None);

/// Starts (or carries on) fetching a country's map from the household's server, away from the screen.
fn copy_start(p: &'static ShellPhone, code: &str) -> Result<(), String> {
    if COPYING.lock().map(|c| c.is_some()).unwrap_or(true) {
        return Err(w("rf_copy_busy"));
    }
    // over Wi-Fi only (a country is hundreds of MB)
    if plenty_shell::net::local_address(p).is_none() {
        return Err(w("rf_copy_wifi"));
    }
    let c = client(p)
        .filter(|c| c.is_joined())
        .ok_or_else(|| w("rf_copy_no_server"))?;
    let base = c
        .last_worked()
        .or_else(|| c.home())
        .or_else(|| c.away())
        .ok_or_else(|| w("rf_copy_no_server"))?;
    let maps = MAPS
        .lock()
        .ok()
        .and_then(|m| m.0.clone())
        .ok_or_else(|| w("rf_copy_no_map"))?;
    let country = maps
        .countries
        .iter()
        .find(|x| x.code == code && x.ready)
        .cloned()
        .ok_or_else(|| w("rf_copy_no_map"))?;
    if !maps.token_ok(crate::now_ms()) {
        return Err(w("rf_copy_no_map"));
    }
    let to = copy_path(p, code).ok_or_else(|| w("rf_copy_failed"))?;
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir).map_err(|_| w("rf_copy_failed"))?;
    }
    let url = format!(
        "{}/api/v1/maps/t/{}/{}.pmtiles",
        base.trim_end_matches('/'),
        maps.token,
        code
    );
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    if let Ok(mut g) = COPYING.lock() {
        *g = Some((
            code.to_string(),
            plenty_sync::download::so_far(&to),
            country.bytes,
            stop.clone(),
        ));
    }
    let code = code.to_string();
    std::thread::spawn(move || {
        let http = plenty_sync::http::UreqHttp::new();
        let d = plenty_sync::download::Download {
            http: &http,
            url: &url,
            to: &to,
            size: (country.bytes > 0).then_some(country.bytes),
            stop: Some(&stop),
            headers: Vec::new(),
        };
        let r = plenty_sync::download::download(&d, &mut |done, total| {
            if let Ok(mut g) = COPYING.lock() {
                if let Some(x) = g.as_mut() {
                    x.1 = done;
                    x.2 = total.unwrap_or(x.2);
                }
            }
        });
        if let Ok(mut g) = COPYING.lock() {
            *g = None;
        }
        let said = match r {
            Ok(_) => refuel_logic::fill("rf_copy_done", &[&plenty_ui::region::country_name(&code)]),
            Err(plenty_sync::download::Failed::Stopped) => w("rf_copy_stopped"),
            Err(e) => refuel_logic::fill("rf_copy_problem", &[&e.to_string()]),
        };
        let _ = slint::invoke_from_event_loop(move || {
            let Some(win) = crate::window() else { return };
            crate::with_state(|st, phone| {
                crate::say(&win, &said, false);
                if win.get_screen() == crate::screen::SETTINGS {
                    crate::show_settings(&win, st, phone);
                }
            });
        });
    });
    Ok(())
}

/// The privacy round (Plenty Core 0.33.0): Refuel goes online and shares files (exports), so every online piece.
fn privacy_on(p: &ShellPhone, shared: &plenty_ui::shared::Shared) -> Option<String> {
    plenty_shell::privacy_round::start(p.files(), plenty_shell::privacy_round::online_pieces(true));
    plenty_shell::privacy_round::apply(shared)
}

fn background_hook(job: &str, p: &ShellPhone) -> bool {
    // the privacy round before a background job (offline mode, the proxy, What this app sent)
    if let Some(k) = kept(p) {
        let _ = privacy_on(p, &plenty_ui::shared::Shared::from_prefs(&k.state.shared));
    }
    if job == refuel_logic::devices::JOB {
        let _ = other_sync_here(p, plenty_sync::phone::runner::BACKGROUND_MS, false);
        return true;
    }
    let Ok(_one) = HOOKS.lock() else { return false };
    let Some(mut k) = kept(p) else { return true };
    let android = Android(p);
    if job.starts_with(jobs::SYNC) {
        if let Some(c) = client(p).filter(|c| c.is_joined()) {
            let _ = refuel_logic::sync::round(&c, &mut k, &android);
        }
    }
    let refresh = job.starts_with(jobs::REFRESH);
    let server = if refresh || job.starts_with(jobs::CHARGERS) {
        connect(p)
    } else {
        None
    };
    if refresh {
        let _ = match server.as_ref() {
            Some(s) => refuel_logic::refresh::run_with(&mut k, &android, s, None),
            None => refuel_logic::refresh::run(&mut k, &android, &[], None),
        };
    }
    if job.starts_with(jobs::CHARGERS) || refresh {
        let at = k
            .labelled("home")
            .and_then(|h| Some((h.lat?, h.lon?)))
            .or(k.state.last_at);
        if let Some(at) = at {
            let r = k.settings.num("list.radius_km").max(5.0);
            let srv = server.as_ref().map(|s| s as &dyn Server);
            let _ = refuel_logic::refresh::chargers_with(&mut k, &android, srv, at, r);
        }
    }
    // a backup a day into the app's own backups folder, the newest 7 kept, and into the folder the person picked
    if let Some(files) = p.files() {
        let dir = files.join("rust").join("backups");
        if refuel_logic::data::backup_due(crate::more::last_backup(&android), crate::now_ms()) {
            let _ = refuel_logic::data::daily_backup(&k, &android, &dir);
            if !k.state.backup_tree.is_empty() {
                let _ = backup_to_tree(p, &k, &k.state.backup_tree);
            }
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
