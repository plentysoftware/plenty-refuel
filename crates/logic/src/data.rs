//! Your data and Backups (design handover §7.16, §9.6): Refuel's backup (Plenty Core's Export everything zip: every
//! record and the settings that travel), bringing one back (adding only what isn't there), the export file
//! (`PLENTYREFUEL1:` with the parts chosen: Cars, Saved, Discounts, Alerts, Fill-ups, Settings), and fill-ups as CSV
//! both ways (Plenty Core's formula guard on the way out). State keys, the caches and phone-only settings are never
//! in any of them (§9.3). Daily backups go to the app's own `backups` folder, the newest 7 kept.

use std::io::Cursor;

use plenty_backup::csv::{line, Quote};
use plenty_backup::everything::{self, Entry as ZipEntry, Info, Part};
use plenty_store::binfile;
use refuel::model::{Car, Record, COLLECTION};
use serde_json::{json, Value};

use crate::keep::Kept;
use crate::phone::{tz, Phone};

/// The parts of the export file, in Choose what to export's order: (part, its word).
pub const PARTS: [(&str, &str); 6] = [
    ("cars", "rf_part_cars"),
    ("saved", "rf_part_saved"),
    ("discounts", "rf_part_discounts"),
    ("alerts", "rf_part_alerts"),
    ("fillups", "rf_part_fillups"),
    ("settings", "rf_part_settings"),
];

/// Which part a record belongs to.
fn part_of(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "car" => "cars",
        "place" => "saved",
        "discount" => "discounts",
        "alert" => "alerts",
        "fillup" => "fillups",
        _ => return None,
    })
}

/// A file's name for now, with the app's name in front ("plenty-refuel-2026-12-17-0302.zip").
pub fn file_name(phone: &dyn Phone, ext: &str) -> String {
    let stamp = jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| t.to_zoned(tz(phone)).strftime("%Y-%m-%d-%H%M").to_string())
        .unwrap_or_default();
    format!("plenty-refuel-{stamp}.{ext}")
}

/// The backup file's name for now.
pub fn backup_name(phone: &dyn Phone) -> String {
    file_name(phone, "zip")
}

/// Refuel's backup: every record (with its id), the recycle bin (Plenty Core's `bin.json`, each with its deletion
/// day) and the settings that travel.
pub fn backup(k: &Kept, phone: &dyn Phone) -> Result<Vec<u8>, String> {
    let records: Vec<Value> = k
        .store
        .list(COLLECTION)
        .unwrap_or_default()
        .into_iter()
        .map(|s| json!({"id": s.id, "share": s.share, "deleted": s.deleted, "data": s.data}))
        .collect();
    let now = phone.now();
    let data = serde_json::to_vec(&json!({"collection": COLLECTION, "records": records}))
        .map_err(|e| e.to_string())?;
    let settings = Value::Object(k.settings.travelling())
        .to_string()
        .into_bytes();
    let parts = vec![
        Part::new("data:refuel", &["data"], move || {
            Ok(ZipEntry::bytes("data/refuel.json", data))
        }),
        Part::new("settings", &["settings"], move || {
            Ok(ZipEntry::bytes("settings.json", settings))
        }),
        everything::bin_part(|| {
            binfile::write(&k.store, &[COLLECTION], now).map_err(|e| e.to_string())
        }),
    ];
    let info = Info {
        app: crate::APP_ID.into(),
        app_name: crate::w("app_name"),
        version: Some(crate::VERSION.into()),
        made: phone.now(),
    };
    let mut out = Cursor::new(Vec::new());
    everything::write(&mut out, parts, &info).map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

/// Takes in settings that travel (phone-only keys stay as they are here).
fn take_settings(k: &mut Kept, v: &Value) {
    if let Some(m) = v.as_object() {
        for (key, val) in m {
            if !refuel::settings::PHONE_ONLY.contains(&key.as_str()) {
                k.settings.set(key, val.clone());
            }
        }
    }
}

/// Adds one record under its id unless one is there already; true when added.
fn add_record(k: &Kept, phone: &dyn Phone, id: &str, d: &Value, binned: bool) -> bool {
    if id.is_empty()
        || id.len() > 128
        || k.store.get(COLLECTION, id).ok().flatten().is_some()
        || Record::from_value(d.clone()).is_err()
    {
        return false;
    }
    if k.store.put(COLLECTION, id, d.clone(), phone.now()).is_err() {
        return false;
    }
    if binned {
        let _ = k.store.delete(COLLECTION, id, phone.now());
    }
    true
}

/// A backup's `bin.json` with only the parts ticked (all of it when `only` is None).
fn bin_of(bytes: &[u8], only: Option<&[&str]>) -> Vec<u8> {
    let Some(o) = only else {
        return bytes.to_vec();
    };
    let Ok(mut v) = serde_json::from_slice::<Value>(bytes) else {
        return bytes.to_vec();
    };
    if let Some(items) = v.get_mut("bin").and_then(Value::as_array_mut) {
        items.retain(|i| {
            let kind = i
                .get("data")
                .and_then(|d| d.get("kind"))
                .and_then(Value::as_str)
                .unwrap_or("");
            part_of(kind).is_some_and(|p| o.contains(&p))
        });
    }
    serde_json::to_vec(&v).unwrap_or_default()
}

/// Brings a backup back (a zip), or an export file (`PLENTYREFUEL1:`): records that aren't here are added, and the
/// bin's go back into the bin with their own deletion day (Plenty Core's `bin.json`; a backup made before it kept
/// them in `data/refuel.json` marked as deleted, and those still come back to the bin); settings are taken in. `only` limits an export file to the parts ticked. Gives how many
/// records were added.
pub fn restore(
    k: &mut Kept,
    phone: &dyn Phone,
    bytes: &[u8],
    only: Option<&[&str]>,
) -> Result<usize, String> {
    let text = std::str::from_utf8(bytes).unwrap_or("");
    if text
        .trim_start_matches('\u{feff}')
        .trim_start()
        .starts_with(refuel::export::TAG)
    {
        return import_file(k, phone, text, only);
    }
    let mut data = Vec::new();
    let Some(opened) =
        everything::open(Cursor::new(bytes), &mut data).map_err(|e| e.to_string())?
    else {
        return Err(crate::w("rf_not_an_export"));
    };
    let v: Value = serde_json::from_slice(&data).map_err(|_| crate::w("rf_not_an_export"))?;
    let mut added = 0;
    for r in v
        .get("records")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let (Some(id), Some(d)) = (r.get("id").and_then(Value::as_str), r.get("data")) else {
            continue;
        };
        let kind = d.get("kind").and_then(Value::as_str).unwrap_or("");
        if only.is_some_and(|o| !part_of(kind).is_some_and(|p| o.contains(&p))) {
            continue;
        }
        // a backup made before bin.json kept the bin's records here, marked as deleted
        let binned = r.get("deleted").and_then(Value::as_bool) == Some(true);
        if add_record(k, phone, id, d, binned) {
            added += 1;
        }
    }
    if let Some(bin) = opened.bin() {
        added +=
            binfile::restore(&k.store, &bin_of(bin, only), &[COLLECTION], phone.now()).unwrap_or(0);
    }
    let _ = k.save();
    Ok(added)
}

/// The export file with the parts chosen (`cars`, `saved`, `discounts`, `alerts`, `fillups`, `settings`).
pub fn export_file(k: &Kept, parts: &[&str]) -> String {
    let mut by_part: Vec<(&str, Value)> = Vec::new();
    for (p, _) in PARTS {
        if !parts.contains(&p) {
            continue;
        }
        let v = if p == "settings" {
            Value::Object(k.settings.travelling())
        } else {
            Value::Array(
                k.store
                    .list(COLLECTION)
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|s| !s.deleted)
                    .filter(|s| {
                        part_of(s.data.get("kind").and_then(Value::as_str).unwrap_or("")) == Some(p)
                    })
                    .map(|s| {
                        let mut d = s.data;
                        if let Some(m) = d.as_object_mut() {
                            m.insert("id".into(), Value::String(s.id));
                        }
                        d
                    })
                    .collect(),
            )
        };
        by_part.push((p, v));
    }
    refuel::export::write_file(&by_part)
}

/// Brings in an export file: only the parts ticked (all when `only` is None), adding only records that aren't here.
fn import_file(
    k: &mut Kept,
    phone: &dyn Phone,
    text: &str,
    only: Option<&[&str]>,
) -> Result<usize, String> {
    let v = refuel::export::read_file(text)?;
    let mut added = 0;
    for (p, _) in PARTS {
        if only.is_some_and(|o| !o.contains(&p)) {
            continue;
        }
        let Some(part) = v.get(p) else { continue };
        if p == "settings" {
            take_settings(k, part);
            continue;
        }
        for r in part.as_array().cloned().unwrap_or_default() {
            let id = r
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let mut d = r;
            if let Some(m) = d.as_object_mut() {
                m.remove("id");
            }
            if add_record(k, phone, &id, &d, false) {
                added += 1;
            }
        }
    }
    let _ = k.save();
    Ok(added)
}

/// Whether a daily backup is due (the last over 24 hours ago).
pub fn backup_due(last: i64, now: i64) -> bool {
    now - last >= refuel::prices::DAY
}

/// Writes a daily backup into `dir`, keeping the newest 7.
pub fn daily_backup(k: &Kept, phone: &dyn Phone, dir: &std::path::Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let bytes = backup(k, phone)?;
    std::fs::write(dir.join(backup_name(phone)), bytes).map_err(|e| e.to_string())?;
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with("plenty-refuel-") && n.ends_with(".zip"))
        .collect();
    names.sort();
    while names.len() > 7 {
        let old = names.remove(0);
        let _ = std::fs::remove_file(dir.join(old));
    }
    Ok(())
}

/// Fill-ups as CSV (§9.6), each cell through Plenty Core's formula guard.
pub fn csv(k: &Kept) -> String {
    let mut fills = k.fillups();
    fills.sort_by(|a, b| a.at.cmp(&b.at));
    refuel::export::rows(&fills, &k.cars())
        .iter()
        .map(|r| line(r, Quote::WhenNeeded))
        .collect()
}

/// Brings in fill-ups from a CSV: only what isn't there; a car named that isn't here is added. Gives what to say
/// ("Added 24 fill-ups").
pub fn csv_import(k: &mut Kept, phone: &dyn Phone, prefix: &str, text: &str) -> String {
    let mut cars = k.cars();
    let got = refuel::export::read_csv(text, &cars, &k.fillups());
    for mut f in got.added.clone() {
        if let Some(name) = f.car.strip_prefix('?').map(str::to_string) {
            let id = match cars
                .iter()
                .find(|c| c.name.eq_ignore_ascii_case(&name))
                .map(|c| c.id.clone())
            {
                Some(id) => id,
                None => {
                    let id = crate::act::next_id(k, phone, prefix);
                    let car = Car {
                        name: if name.is_empty() {
                            crate::w("rf_car")
                        } else {
                            name.clone()
                        },
                        ..Car::default()
                    };
                    if k.put(&id, &Record::Car(car.clone()), phone.now()).is_err() {
                        continue;
                    }
                    cars.push(Car {
                        id: id.clone(),
                        ..car
                    });
                    id
                }
            };
            f.car = id;
        }
        let id = crate::act::next_id(k, phone, prefix);
        let _ = k.put(&id, &Record::Fillup(f), phone.now());
    }
    phone.run_job(crate::phone::jobs::SYNC, true);
    refuel::export::import_words(&got)
}

#[cfg(test)]
mod tests {
    use super::*;
    use refuel::model::Fillup;
    use std::path::PathBuf;

    struct P;
    impl Phone for P {
        fn now(&self) -> i64 {
            1_797_382_800_000
        }
        fn zone(&self) -> String {
            "Australia/Brisbane".into()
        }
        fn seed(&self) -> u64 {
            7
        }
        fn data_dir(&self) -> Option<PathBuf> {
            None
        }
    }

    fn filled() -> (tempfile::TempDir, Kept) {
        let d = tempfile::tempdir().unwrap();
        let mut k = Kept::open(d.path()).unwrap();
        let car = Car {
            name: "Ute".into(),
            ..Car::default()
        };
        k.put("c1", &Record::Car(car), 1).unwrap();
        let f = Fillup {
            car: "c1".into(),
            at: "2026-12-09T07:40:00+10:00[Australia/Brisbane]".into(),
            amount: 41_200,
            price: 1929,
            total: 7947,
            filled: true,
            place_name: "=SUM(A1)".into(),
            ..Fillup::default()
        };
        k.put("f1", &Record::Fillup(f), 1).unwrap();
        k.settings.set("list.radius_km", json!(10));
        k.settings.set("sources.refresh", json!(60));
        let _ = k.save();
        (d, k)
    }

    #[test]
    fn backup_then_restore_adds_only_what_is_missing() {
        let (_d, k) = filled();
        let zip = backup(&k, &P).unwrap();
        let b = tempfile::tempdir().unwrap();
        let mut k2 = Kept::open(b.path()).unwrap();
        assert_eq!(restore(&mut k2, &P, &zip, None).unwrap(), 2);
        assert_eq!(
            restore(&mut k2, &P, &zip, None).unwrap(),
            0,
            "only what isn't there"
        );
        assert!(restore(&mut k2, &P, b"not a zip", None).is_err());
        assert_eq!(k2.fillups().len(), 1);
        let dir = b.path().join("backups");
        for _ in 0..9 {
            daily_backup(&k2, &P, &dir).unwrap();
        }
        assert!(std::fs::read_dir(&dir).unwrap().count() <= 7);
        assert!(backup_due(0, P.now()));
        assert!(backup_name(&P).starts_with("plenty-refuel-2026-"));
    }

    #[test]
    fn the_bin_goes_in_the_backup_and_comes_back_to_the_bin() {
        let (_d, mut k) = filled();
        crate::act::delete(&mut k, &P, "f1");
        assert_eq!(k.bin().len(), 1);
        let zip = backup(&k, &P).unwrap();
        let b = tempfile::tempdir().unwrap();
        let mut k2 = Kept::open(b.path()).unwrap();
        assert_eq!(
            restore(&mut k2, &P, &zip, None).unwrap(),
            2,
            "the bin's fill-up too"
        );
        let bin = k2.bin();
        assert_eq!(bin.len(), 1, "the binned fill-up is back in the bin");
        assert_eq!(bin[0].0, "f1");
        assert!(k2.fillups().is_empty(), "and not in the fill-ups");
        // in Plenty Core's bin.json, not in the data file
        let mut data = Vec::new();
        let opened = everything::open(Cursor::new(&zip), &mut data)
            .unwrap()
            .unwrap();
        assert!(opened.bin().is_some());
        assert!(!String::from_utf8(data).unwrap().contains("\"f1\""));
        // only the parts ticked
        let c = tempfile::tempdir().unwrap();
        let mut k3 = Kept::open(c.path()).unwrap();
        assert_eq!(restore(&mut k3, &P, &zip, Some(&["cars"])).unwrap(), 1);
        assert!(k3.bin().is_empty());
    }

    #[test]
    fn a_backup_from_before_bin_json_still_brings_its_bin_back() {
        let car = Record::Car(Car {
            name: "Ute".into(),
            ..Car::default()
        });
        let fill = Record::Fillup(Fillup {
            car: "c1".into(),
            at: "2026-12-09T07:40:00+10:00[Australia/Brisbane]".into(),
            amount: 41_200,
            ..Fillup::default()
        });
        let data = serde_json::to_vec(&json!({"collection": COLLECTION, "records": [
            {"id": "c1", "share": null, "deleted": false, "data": car.to_value()},
            {"id": "f1", "share": null, "deleted": true, "data": fill.to_value()},
        ]}))
        .unwrap();
        let parts = vec![Part::new("data:refuel", &["data"], move || {
            Ok(ZipEntry::bytes("data/refuel.json", data))
        })];
        let info = Info {
            app: crate::APP_ID.into(),
            app_name: "Plenty Refuel".into(),
            version: Some("0.1.0".into()),
            made: P.now(),
        };
        let mut zip = Cursor::new(Vec::new());
        everything::write(&mut zip, parts, &info).unwrap();
        let b = tempfile::tempdir().unwrap();
        let mut k = Kept::open(b.path()).unwrap();
        assert_eq!(restore(&mut k, &P, &zip.into_inner(), None).unwrap(), 2);
        assert_eq!(
            k.bin().len(),
            1,
            "the old file's binned fill-up is in the bin"
        );
        assert!(k.fillups().is_empty());
    }

    #[test]
    fn the_export_file_carries_only_the_parts_chosen() {
        let (_d, k) = filled();
        let f = export_file(&k, &["cars", "settings"]);
        assert!(f.starts_with(refuel::export::TAG));
        let b = tempfile::tempdir().unwrap();
        let mut k2 = Kept::open(b.path()).unwrap();
        assert_eq!(restore(&mut k2, &P, f.as_bytes(), None).unwrap(), 1);
        assert_eq!(k2.cars()[0].name, "Ute");
        assert!(k2.fillups().is_empty(), "fill-ups weren't chosen");
        assert_eq!(k2.settings.num("list.radius_km"), 10.0);
        assert_ne!(
            k2.settings.num("sources.refresh"),
            60.0,
            "phone-only settings never travel"
        );
        let all = export_file(&k, &["cars", "fillups"]);
        let c = tempfile::tempdir().unwrap();
        let mut k3 = Kept::open(c.path()).unwrap();
        assert_eq!(
            restore(&mut k3, &P, all.as_bytes(), Some(&["fillups"])).unwrap(),
            1,
            "only the parts ticked come in"
        );
        assert!(k3.cars().is_empty());
    }

    #[test]
    fn fillups_csv_out_is_guarded_and_in_adds_only_new_ones() {
        let (_d, k) = filled();
        let text = csv(&k);
        assert!(text.starts_with("date,car,type,place"));
        assert!(text.contains("'=SUM(A1)"), "formula guard on");
        let b = tempfile::tempdir().unwrap();
        let mut k2 = Kept::open(b.path()).unwrap();
        assert_eq!(csv_import(&mut k2, &P, "", &text), "Added 1 fill-up");
        assert_eq!(
            k2.cars()[0].name,
            "Ute",
            "a car named that wasn't here is added"
        );
        assert_eq!(k2.fillups()[0].car, k2.cars()[0].id);
        assert!(csv_import(&mut k2, &P, "", &text).starts_with("Added 0"));
    }
}
