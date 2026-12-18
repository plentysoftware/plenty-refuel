//! Plenty Core's pages, filled for Refuel (design handover §7.15, §7.16, §9.6): Your data (Choose what to export or
//! bring in with ticks, Transfer between devices, fill-ups as CSV both ways), Backups (a backup a day, the newest 7,
//! a copy in a folder the person picks), joining Plenty Connect and its page with **Prices from your server**, and
//! Other ways to sync (pairing with a code, Sync now).

use plenty_ui::settings::{make, Page, Row, Section};
use refuel_logic::phone::jobs;
use refuel_logic::{data, fill, w};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::{strings, AppPhone, RefuelWindow, Ui};

/// The person on this phone as Plenty Connect knows them is joined.
pub fn joined(phone: &dyn AppPhone) -> bool {
    phone.client().is_some_and(|c| c.is_joined())
}

/// The start of every id this phone makes (the server's device prefix once joined).
pub fn prefix(phone: &dyn AppPhone) -> String {
    phone.client().and_then(|c| c.prefix()).unwrap_or_default()
}

/// Asks a question (dialog 9); `what` is what a yes does.
fn ask(
    win: &RefuelWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    text: &str,
    yes: &str,
    danger: bool,
) {
    st.asking = what.to_string();
    win.set_ask_title(title.into());
    win.set_ask_text(text.into());
    win.set_ask_yes(yes.into());
    win.set_ask_no(w("cancel").into());
    win.set_ask_danger(danger);
    win.set_dialog(9);
}

/// The answer to one of this file's questions; true when it was one.
pub fn asked(win: &RefuelWindow, phone: &dyn AppPhone, what: &str, yes: bool) -> bool {
    match what {
        "pair" => pair_answered(yes),
        "stored" => {}
        "leave_one" | "leave_all" => {
            if yes {
                leave(win, phone, what == "leave_all");
            }
        }
        _ => return false,
    }
    true
}

// ---------------------------------------------------------------- Your data and Backups

/// Your data's own section (§7.16): Other apps and files.
pub fn your_data() -> Vec<Section> {
    vec![make::section(
        Some(&w("rf_other_apps_files")),
        vec![
            make::action(&w("rf_export_csv"), None, "rf_export_csv", None, false),
            make::action(&w("rf_import_csv"), None, "rf_import_csv", None, false),
        ],
    )]
}

/// Choose what to export (or bring in): the parts with ticks (dialog 19).
fn open_parts(win: &RefuelWindow, st: &mut Ui, what: &str) {
    st.parts_for = what.to_string();
    st.parts = vec![true; data::PARTS.len()];
    win.set_pt_title(
        w(if what == "export" {
            "plenty_data_choose_export"
        } else {
            "plenty_data_choose_import"
        })
        .into(),
    );
    win.set_pt_main(
        w(if what == "export" {
            "rf_export"
        } else {
            "rf_bring_in"
        })
        .into(),
    );
    win.set_pt_labels(strings(data::PARTS.iter().map(|(_, k)| w(k)).collect()));
    win.set_pt_on(ModelRc::new(VecModel::from(st.parts.clone())));
    win.set_dialog(19);
}

/// A tick changed.
pub fn parts_toggled(st: &mut Ui, i: usize, on: bool) {
    if let Some(p) = st.parts.get_mut(i) {
        *p = on;
    }
}

fn chosen_parts(st: &Ui) -> Vec<&'static str> {
    data::PARTS
        .iter()
        .enumerate()
        .filter(|(i, _)| st.parts.get(*i).copied().unwrap_or(false))
        .map(|(_, (p, _))| *p)
        .collect()
}

/// Export or Bring in on the ticks dialog.
pub fn parts_done(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let parts = chosen_parts(st);
    if parts.is_empty() {
        return;
    }
    if st.parts_for == "export" {
        let text = data::export_file(&st.k, &parts);
        if let Err(e) = phone.share_files(&[(
            data::file_name(phone, "plentyrefuel"),
            "application/octet-stream".into(),
            text.into_bytes(),
        )]) {
            crate::say(win, &e, false);
        }
    } else {
        bring_in(win, phone, Some(parts), false);
    }
}

/// Picks a file and brings it in: a backup or export file (`only`: the parts ticked), or a fill-ups CSV.
fn bring_in(win: &RefuelWindow, phone: &dyn AppPhone, only: Option<Vec<&'static str>>, csv: bool) {
    let weak = win.as_weak();
    phone.pick_file(
        if csv { "text/*" } else { "*/*" },
        Box::new(move |got| {
            let _ = slint::invoke_from_event_loop(move || {
                let (Some(win), Some(bytes)) = (weak.upgrade(), got) else {
                    return;
                };
                crate::with_state(|st, phone| {
                    take_in(&win, st, phone, &bytes, only.as_deref(), csv)
                });
            });
        }),
    );
}

/// A picked file, or what a device nearby sent, brought in: a spreadsheet of fill-ups, or a backup.
fn take_in(
    win: &RefuelWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    bytes: &[u8],
    only: Option<&[&'static str]>,
    csv: bool,
) {
    let said = if csv {
        let text = String::from_utf8_lossy(bytes).to_string();
        data::csv_import(&mut st.k, phone, &prefix(phone), &text)
    } else {
        match data::restore(&mut st.k, phone, bytes, only) {
            Ok(n) => fill("rf_restored", &[&n.to_string()]),
            Err(e) => e,
        }
    };
    phone.run_job(jobs::SYNC, true);
    phone.widgets_changed();
    crate::say(win, &said, false);
    if win.get_screen() == crate::screen::SETTINGS {
        crate::show_settings(win, st, phone);
    } else {
        if win.get_screen() == crate::screen::FIRST_OPEN && !st.k.records().is_empty() {
            refuel_logic::act::welcomed(&mut st.k);
            win.set_screen(crate::screen::TABS);
        }
        crate::refresh(win, st, phone);
    }
}

/// Transfer between devices' buttons and Your data's What's stored (Plenty Core 0.32.0's `Tapped::Move`): each does
/// what it says (Save to a folder shared the file and Send to a device nearby opened another page before).
pub fn moved(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, m: plenty_ui::transfer::Move) {
    use plenty_ui::transfer::Move;
    match m {
        Move::Save => match data::backup(&st.k, phone) {
            Ok(zip) => phone.save_file(
                &data::backup_name(phone),
                "application/zip",
                zip,
                Box::new(|ok| {
                    later(move |win, _st, _phone| {
                        if ok {
                            crate::say(win, &w("rf_move_saved"), false);
                        }
                    });
                }),
            ),
            Err(e) => crate::say(win, &e, false),
        },
        Move::Share => {
            let _ = data_action(win, st, phone, "move_share");
        }
        Move::FromFile => bring_in(win, phone, None, false),
        Move::Nearby => send_nearby(win, st, phone),
        Move::Scan => phone.scan_code(
            &w("plenty_move_scan"),
            Box::new(|code| {
                let Some(code) = code else { return };
                later(move |win, _st, _phone| receive_nearby(win, &code));
            }),
        ),
        Move::WhatsStored => {
            let k = &st.k;
            let count = |kind: &str| {
                k.records()
                    .iter()
                    .filter(|r| r.kind() == kind)
                    .count()
                    .to_string()
            };
            let own = vec![
                fill("rf_stored_cars", &[&count("car")]),
                fill("rf_stored_fillups", &[&count("fillup")]),
                fill("rf_stored_places", &[&count("place")]),
            ];
            let dir = phone.data_dir();
            let (title, text) = plenty_ui::transfer::whats_stored(dir.as_deref(), &own);
            ask(win, st, "stored", &title, &text, &w("ok"), false);
            win.set_ask_no(slint::SharedString::new());
        }
    }
}

/// Send to a device nearby: everything offered once over the Wi-Fi, its code shown for the other device to scan.
fn send_nearby(win: &RefuelWindow, st: &Ui, phone: &dyn AppPhone) {
    let Some((host, package)) = phone.nearby() else {
        crate::say(win, &w("plenty_move_no_wifi"), false);
        return;
    };
    let zip = match data::backup(&st.k, phone) {
        Ok(z) => z,
        Err(e) => {
            crate::say(win, &e, false);
            return;
        }
    };
    let app = w("app_home_name");
    match refuel_logic::plenty_backup::lan::send(&host, &package, &app, zip) {
        Ok((offer, sender)) => {
            win.set_qr_title(w("plenty_move_nearby").into());
            if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&offer.link(), 6) {
                let buf =
                    slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
                win.set_qr_code(slint::Image::from_rgba8(buf));
            }
            win.set_qr_hint(fill("plenty_move_nearby_hint", &[&app]).into());
            win.set_dialog(12);
            std::thread::spawn(move || {
                let sent = sender.join().unwrap_or(false);
                later(move |win, _st, _phone| {
                    if win.get_dialog() == 12
                        && win.get_qr_title().as_str() == w("plenty_move_nearby")
                    {
                        win.set_dialog(0);
                    }
                    if sent {
                        crate::say(win, &w("plenty_move_nearby_done"), false);
                    }
                });
            });
        }
        Err(_) => crate::say(win, &w("plenty_move_no_wifi"), false),
    }
}

/// Scan another device's code: what it offers, fetched over the Wi-Fi and brought in as a backup file would be.
fn receive_nearby(win: &RefuelWindow, code: &str) {
    let Some(offer) = refuel_logic::plenty_backup::lan::Offer::parse(code.trim()) else {
        crate::say(win, &w("rf_move_failed"), false);
        return;
    };
    crate::say(win, &w("rf_move_receiving"), false);
    std::thread::spawn(move || {
        let mut got = Vec::new();
        let ok = refuel_logic::plenty_backup::lan::receive(&offer, &mut got).is_ok();
        later(move |win, st, phone| {
            if ok && !got.is_empty() {
                take_in(win, st, phone, &got, None, false);
            } else {
                crate::say(win, &w("rf_move_failed"), false);
            }
        });
    });
}

/// Your data's, Transfer between devices' and Backups' actions; true when it was one of them.
pub fn data_action(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) -> bool {
    match id {
        "choose_export" => open_parts(win, st, "export"),
        "choose_import" => open_parts(win, st, "import"),
        "backup_now" | "move_share" => match data::backup(&st.k, phone) {
            Ok(zip) => {
                if let Some(dir) = phone.data_dir() {
                    let _ = data::daily_backup(&st.k, phone, &dir.join("backups"));
                }
                if let Err(e) =
                    phone.share_files(&[(data::backup_name(phone), "application/zip".into(), zip)])
                {
                    crate::say(win, &e, false);
                }
            }
            Err(e) => crate::say(win, &e, false),
        },
        "move_from_file" | "restore" | "backup_restore" => bring_in(win, phone, None, false),
        "rf_export_csv" => {
            let csv = data::csv(&st.k).into_bytes();
            if let Err(e) = phone.share_files(&[(
                data::file_name(phone, "csv").replace("plenty-refuel-", "plenty-refuel-fill-ups-"),
                "text/csv".into(),
                csv,
            )]) {
                crate::say(win, &e, false);
            }
        }
        "rf_import_csv" => bring_in(win, phone, None, true),
        "backup_folder" | "choose_folder" => pick_backup_folder(win, phone),
        _ => return false,
    }
    true
}

/// Picks the folder backups go to (kept on this phone only), and puts a first copy there now.
fn pick_backup_folder(win: &RefuelWindow, phone: &dyn AppPhone) {
    let weak = win.as_weak();
    phone.pick_folder(Box::new(move |got| {
        let _ = slint::invoke_from_event_loop(move || {
            let (Some(win), Some(tree)) = (weak.upgrade(), got) else {
                return;
            };
            crate::with_state(|st, phone| {
                st.k.state.backup_tree = tree.clone();
                let _ = st.k.save();
                let said = match phone.backup_to_folder(&st.k, &tree) {
                    Ok(()) => w("rf_backup_folder_set"),
                    Err(e) => e,
                };
                crate::say(&win, &said, false);
                crate::show_settings(&win, st, phone);
            });
        });
    }));
}

/// A picked folder's name from Android's address for it.
fn folder_name(tree: &str) -> String {
    let id = tree
        .rsplit('/')
        .next()
        .unwrap_or(tree)
        .replace("%3A", ":")
        .replace("%2F", "/")
        .replace("%20", " ");
    let name = id.rsplit(['/', ':']).find(|s| !s.is_empty()).unwrap_or("");
    if name.is_empty() || name == "primary" {
        w("rf_phone_storage")
    } else {
        name.to_string()
    }
}

/// When the newest backup in the app's own folder was made (ms), or 0.
pub fn last_backup(phone: &dyn refuel_logic::phone::Phone) -> i64 {
    phone
        .data_dir()
        .and_then(|d| std::fs::read_dir(d.join("backups")).ok())
        .and_then(|d| {
            d.filter_map(|e| e.ok()?.metadata().ok()?.modified().ok())
                .max()
        })
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Settings › Backups: Plenty Core's page with what Refuel has (a backup a day, the newest 7 kept, a second copy in
/// a folder the person picks, and Back up now).
pub fn backups_page(st: &Ui, phone: &dyn AppPhone) -> Page {
    let tree = &st.k.state.backup_tree;
    let mut p = plenty_ui::settings::backups(&plenty_ui::settings::Backups {
        folder: (!tree.is_empty()).then(|| folder_name(tree)),
        every: "DAILY".into(),
        password: false,
        joined: false,
        to_connect: false,
        last: last_backup(phone),
        now: phone.now(),
        problem: None,
        keep: 7,
    });
    p.description = w("rf_backups_desc");
    for s in &mut p.sections {
        s.rows.retain(|r| matches!(r, Row::Action { .. }));
    }
    p.sections.retain(|s| !s.rows.is_empty());
    p.sections.push(Section {
        label: None,
        rows: vec![make::note(&w("rf_backups_note"))],
    });
    p
}

// ---------------------------------------------------------------- Plenty Connect

/// "Disconnect this app" and "Disconnect all Plenty apps": asks first.
pub fn leave_ask(win: &RefuelWindow, st: &mut Ui, all: bool) {
    let (title, text) = if all {
        (
            w("plenty_connect_leave_all"),
            w("plenty_connect_leave_all_info"),
        )
    } else {
        (
            w("plenty_connect_leave"),
            w("plenty_connect_leave_one_confirm").replace("%1$s", &w("plenty_connect")),
        )
    };
    ask(
        win,
        st,
        if all { "leave_all" } else { "leave_one" },
        &title,
        &text,
        &title,
        true,
    );
}

/// Leaves the server (away from the screen), then says so. What's on this phone stays.
fn leave(win: &RefuelWindow, phone: &dyn AppPhone, all: bool) {
    let Some(c) = phone.client() else {
        return;
    };
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let r = c.leave(all).map_err(|e| e.message);
        let _ = slint::invoke_from_event_loop(move || {
            let Some(win) = weak.upgrade() else {
                return;
            };
            crate::with_state(|st, phone| {
                if r.is_ok() {
                    phone.every(jobs::SYNC, 0);
                }
                let said = r
                    .map(|_| w("plenty_connect_left_keep"))
                    .unwrap_or_else(|e| e);
                crate::say(&win, &said, false);
                crate::show_settings(&win, st, phone);
            });
        });
    });
}

/// The paste-a-link dialog (dialog 8).
pub fn open_link_dialog(win: &RefuelWindow) {
    win.set_link_title(w("rf_join_connect").into());
    win.set_link_hint(w("plenty_connect_paste").into());
    win.set_link_text(SharedString::new());
    win.set_link_problem(SharedString::new());
    win.set_dialog(8);
}

/// A join link pasted or scanned: joins, then a first sync and the server's prices.
pub fn link_done(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str) {
    let Some(link) = plenty_sync::link::JoinLink::parse(text) else {
        win.set_link_problem(w("plenty_connect_bad_link").into());
        return;
    };
    let Some(client) = phone.client() else {
        win.set_link_problem(w("plenty_connect_bad_link").into());
        return;
    };
    match client.join(&link, &phone.device_name(), None) {
        Ok(_) => {
            win.set_dialog(0);
            let _ = client.hello();
            phone.every(jobs::SYNC, 15);
            phone.run_job(jobs::SYNC, true);
            phone.run_job(jobs::REFRESH, true);
            crate::say(win, &w("rf_joined"), false);
            if !st.k.state.welcomed {
                crate::screens::step1(win, st);
            } else if win.get_screen() == crate::screen::SETTINGS {
                crate::show_settings(win, st, phone);
            } else {
                crate::refresh(win, st, phone);
            }
        }
        Err(e) => win.set_link_problem(e.message.into()),
    }
}

/// Scans a join code with the camera.
pub fn scan_join(phone: &dyn AppPhone) {
    phone.scan_code(
        &w("plenty_connect_scan"),
        Box::new(move |code| {
            let Some(code) = code else { return };
            later(move |win, st, phone| {
                open_link_dialog(win);
                win.set_link_text(code.as_str().into());
                link_done(win, st, phone, &code);
            });
        }),
    );
}

/// Settings › Plenty Connect: Plenty Core's page from the client, then Refuel's **Prices from your server** (which
/// states it has, and Use the server's prices first) and what stays on this phone.
pub fn connect_page(st: &Ui, phone: &dyn AppPhone) -> Page {
    use plenty_ui::settings::{Connect, Encrypted, SyncNow};
    let c = phone.client();
    let joined = c.as_ref().is_some_and(|c| c.is_joined());
    let asked = st.k.asked();
    let encrypted = match c.as_ref() {
        Some(c) if c.needs_rejoin() => Encrypted::Rejoin,
        Some(c) if c.is_key_checked() => Encrypted::Yes,
        Some(c) if c.is_encrypted() => Encrypted::Unchecked,
        _ => Encrypted::No,
    };
    let mut p = plenty_ui::settings::connect(&Connect {
        description: None,
        note: None,
        joined,
        needs_rejoin: c.as_ref().is_some_and(|c| c.needs_rejoin()),
        server: c.as_ref().and_then(|c| c.server_name()),
        person: c.as_ref().and_then(|c| c.person_name()),
        device: c.as_ref().and_then(|c| c.device_name()),
        home: c.as_ref().and_then(|c| c.home()),
        away: c.as_ref().and_then(|c| c.away()),
        encrypted,
        last_sync: asked.synced,
        now: phone.now(),
        last_problem: Some(asked.sync_problem.clone()).filter(|p| !p.is_empty()),
        sync_now: SyncNow::Idle,
        waiting_for: None,
        every: 15,
        kinds: Vec::new(),
        stays_here: vec![
            w("rf_stays_keys"),
            w("rf_stays_maps"),
            w("rf_stays_settings"),
        ],
        welcome_back: None,
    });
    if joined {
        let server = c
            .as_ref()
            .and_then(|c| c.server_name())
            .unwrap_or_else(|| w("plenty_connect"));
        let names: Vec<String> = refuel::sources::fuel_sources()
            .iter()
            .filter(|s| asked.server_has.iter().any(|h| h == s.id))
            .flat_map(|s| s.states.iter().map(|x| x.code().to_string()))
            .collect();
        let line = if names.is_empty() {
            w("rf_server_prices_none")
        } else {
            fill("rf_server_prices_from", &[&server, &names.join(", ")])
        };
        let rows = vec![
            make::note(&line),
            make::toggle(
                &w("rf_server_prices_first"),
                Some(&w("rf_server_prices_first_info")),
                "connect.server_prices_first",
                st.k.settings.bool("connect.server_prices_first"),
                None,
            ),
        ];
        let at = p.sections.len().min(1);
        p.sections.insert(
            at,
            Section {
                label: Some(w("rf_server_prices")),
                rows,
            },
        );
    }
    p
}

// ---------------------------------------------------------------- Other ways to sync

/// Pairing: stops the code being shown, and the person's answer to "Check the code".
#[derive(Default)]
pub struct Pairing {
    pub stop: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    pub answer: Option<std::sync::mpsc::Sender<bool>>,
    pub running: bool,
}

thread_local! {
    static PAIRING: std::cell::RefCell<Pairing> = std::cell::RefCell::new(Pairing::default());
}

fn pairing<R>(f: impl FnOnce(&mut Pairing) -> R) -> R {
    PAIRING.with(|p| f(&mut p.borrow_mut()))
}

/// Other ways to sync's pages (Plenty Core's), or None.
pub fn other_sync_page(phone: &dyn AppPhone, id: &str) -> Option<Page> {
    use plenty_ui::settings::{self, ids};
    if ![ids::OTHER_SYNC, settings::PHONE, "pair"].contains(&id) {
        return None;
    }
    let mut o = phone.other_sync_status()?;
    o.running = o.running || pairing(|p| p.running);
    Some(match id {
        ids::OTHER_SYNC => settings::other_sync(&o),
        settings::PHONE => settings::phone_sync(&o),
        _ => settings::pair_page(&w("app_name")),
    })
}

/// Later on the screen's thread, with the window and the state.
fn later(f: impl FnOnce(&RefuelWindow, &mut Ui, &dyn AppPhone) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        let Some(win) = crate::window() else { return };
        crate::with_state(|st, phone| f(&win, st, phone));
    });
}

/// Other ways to sync's actions; true when it was one of them.
pub fn other_sync_action(
    win: &RefuelWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
    row: usize,
) -> bool {
    match id {
        "phone_sync_now" => sync_now(win, st, phone),
        "open_phone" => {
            st.nav.open(plenty_ui::settings::PHONE);
            crate::show_settings(win, st, phone);
        }
        "pair" => {
            st.nav.open("pair");
            crate::show_settings(win, st, phone);
        }
        "pair_show" => pair(phone, None),
        "pair_scan" => {
            phone.scan_code(
                &w("plenty_sync_scan_prompt"),
                Box::new(move |code| {
                    let Some(code) = code else { return };
                    later(move |win, _st, phone| {
                        crate::say(win, &w("plenty_sync_connecting"), false);
                        pair(phone, Some(code));
                    });
                }),
            );
        }
        "unpair" => {
            phone.unpair(row);
            crate::show_settings(win, st, phone);
        }
        _ => return false,
    }
    true
}

/// Sync now with the paired phones.
pub fn sync_now(win: &RefuelWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if pairing(|p| p.running) {
        return;
    }
    pairing(|p| p.running = true);
    crate::say(win, &w("plenty_sync_syncing"), false);
    crate::show_settings(win, st, phone);
    phone.other_sync(
        true,
        Box::new(move |problem| {
            later(move |win, st, phone| {
                pairing(|p| p.running = false);
                crate::say(
                    win,
                    &problem.unwrap_or_else(|| w("plenty_sync_done")),
                    false,
                );
                if win.get_screen() == crate::screen::SETTINGS {
                    crate::show_settings(win, st, phone);
                } else {
                    crate::refresh(win, st, phone);
                }
            });
        }),
    );
}

fn pair(phone: &dyn AppPhone, scanned: Option<String>) {
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    if scanned.is_none() {
        if let Some(old) = pairing(|p| p.stop.replace(stop.clone())) {
            old.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
    let check: Box<dyn Fn(String, String) -> bool + Send + Sync> = Box::new(|name, code| {
        let (tx, rx) = std::sync::mpsc::channel::<bool>();
        later(move |win, st, _phone| {
            pairing(|p| p.answer = Some(tx));
            win.set_dialog(0);
            let (title, body, yes, no) = plenty_ui::settings::pair_check(&name, &code);
            ask(win, st, "pair", &title, &body, &yes, false);
            win.set_ask_no(no.into());
        });
        rx.recv_timeout(std::time::Duration::from_secs(180))
            .unwrap_or(false)
    });
    phone.pair(
        scanned,
        Box::new(|link| {
            later(move |win, _st, _phone| {
                win.set_qr_title(w("plenty_sync_pair_title").into());
                if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&link, 6) {
                    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                        &px, wd, ht,
                    );
                    win.set_qr_code(slint::Image::from_rgba8(buf));
                }
                win.set_qr_hint(fill("plenty_sync_qr_hint", &[&w("app_name")]).into());
                win.set_dialog(12);
            });
        }),
        check,
        stop,
        Box::new(|r| {
            later(move |win, st, phone| {
                pairing(|p| {
                    p.stop = None;
                    p.answer = None;
                });
                if win.get_dialog() == 12 {
                    win.set_dialog(0);
                }
                match r {
                    Ok(name) => {
                        if st.nav.stack.last().map(String::as_str) == Some("pair") {
                            st.nav.stack.pop();
                        }
                        crate::say(win, &fill("plenty_sync_paired_with", &[&name]), false);
                        crate::show_settings(win, st, phone);
                        sync_now(win, st, phone);
                    }
                    Err(problem) if problem.is_empty() => {}
                    Err(problem) => crate::say(win, &problem, false),
                }
            });
        }),
    );
}

/// The code was closed: nobody can use it any more.
pub fn code_closed() {
    if let Some(stop) = pairing(|p| p.stop.take()) {
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The answer to "Check the code".
fn pair_answered(yes: bool) {
    if let Some(tx) = pairing(|p| p.answer.take()) {
        let _ = tx.send(yes);
    }
}
