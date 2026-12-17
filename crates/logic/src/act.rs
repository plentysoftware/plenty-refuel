//! The changes people make (design handover §5, §7): cars from first open and Your cars, the fuel bar's stars and
//! look-once choice, saving stations, chargers and places, discounts, alerts and fill-ups, deleting to the bin with
//! Undo (family answer 36) and bringing back. After each change a sync is asked for soon and the widgets redrawn.

use refuel::fuel::{Choice, Fuel, Plug, RunsOn};
use refuel::model::{Car, Discount, Fillup, Place, PlaceType, Record, COLLECTION};
use serde_json::{json, Value};

use crate::keep::{Kept, Problem};
use crate::phone::{jobs, Phone};

/// A new id for a record made on this phone: the prefix, then random and a count (unique across phones).
pub fn next_id(k: &mut Kept, phone: &dyn Phone, prefix: &str) -> String {
    k.state.n += 1;
    let r = phone.seed() ^ (phone.now() as u64).rotate_left(17);
    let id = format!("{prefix}{r:016x}{:x}", k.state.n);
    let _ = k.save();
    id
}

fn changed(k: &mut Kept, phone: &dyn Phone) {
    let _ = k;
    phone.run_job(jobs::SYNC, true);
    phone.widgets_changed();
}

/// Keeps a record: under `id` when it's an edit, else a new id. Gives the id (for Undo).
pub fn save(
    k: &mut Kept,
    phone: &dyn Phone,
    id: Option<&str>,
    r: Record,
) -> Result<String, Problem> {
    let id = match id.filter(|i| !i.is_empty()) {
        Some(i) => i.to_string(),
        None => {
            let prefix = format!("{}_", r.kind());
            next_id(k, phone, &prefix)
        }
    };
    k.put(&id, &r, phone.now())?;
    changed(k, phone);
    Ok(id)
}

/// Undo a save straight after it: a record never sent goes without a trace; one already sent goes to the bin.
pub fn undo(k: &mut Kept, phone: &dyn Phone, id: &str) {
    let sent = k
        .store
        .get(COLLECTION, id)
        .ok()
        .flatten()
        .is_some_and(|s| s.rev > 0);
    if sent {
        let _ = k.store.delete(COLLECTION, id, phone.now());
    } else {
        let _ = k.store.forget(COLLECTION, id);
    }
    changed(k, phone);
}

/// Delete: to the bin, with Undo. Deleting the main car makes the next car the main one.
pub fn delete(k: &mut Kept, phone: &dyn Phone, id: &str) {
    let _ = k.store.delete(COLLECTION, id, phone.now());
    if k.settings.text("cars.main") == id {
        let next = k.cars().first().map(|c| c.id.clone()).unwrap_or_default();
        k.settings.set("cars.main", json!(next));
        let _ = k.save();
    }
    changed(k, phone);
}

/// Bring it back from the bin.
pub fn put_back(k: &mut Kept, phone: &dyn Phone, id: &str) {
    let _ = k.store.put_back(COLLECTION, id);
    changed(k, phone);
}

/// Ends first open.
pub fn welcomed(k: &mut Kept) {
    k.state.welcomed = true;
    let _ = k.save();
}

/// The fuel bar codes a car stars (§5.10): its fuel, and Charging when it takes a plug.
pub fn car_stars(car: &Car) -> Vec<String> {
    let mut v = Vec::new();
    if car.runs_on.fuel() {
        if let Some(f) = car.fuel {
            v.push(Choice::Fuel(f).code());
        }
    }
    if car.runs_on.plugs() {
        v.push(Choice::Charging.code());
    }
    v
}

/// Stars the main car's choices (when Star my main car's fuels by itself is on), keeping others starred after them.
fn follow_main_car(k: &mut Kept) {
    if !k.settings.bool("fuels.follow_main_car") {
        return;
    }
    let Some(car) = k.main_car() else {
        return;
    };
    let mut starred = car_stars(&car);
    for s in k.settings.list("fuels.starred") {
        if !starred.contains(&s) {
            starred.push(s);
        }
    }
    k.settings.set("fuels.starred", json!(starred));
}

/// Step 2's Done (§5.10): the car, saved as the main car (only when no car is kept yet: one brought in from a
/// backup or another device stays main), its fuel and Charging starred.
pub fn first_car(
    k: &mut Kept,
    phone: &dyn Phone,
    runs_on: RunsOn,
    fuel: Option<Fuel>,
    tank_l: Option<i64>,
    plugs: Vec<Plug>,
    battery_kwh: Option<f64>,
) -> Result<String, Problem> {
    let name = refuel::words::w(match runs_on {
        RunsOn::Electric => "rf_my_ev",
        _ => "rf_my_car",
    });
    let first = k.cars().is_empty();
    let car = Car {
        name,
        runs_on,
        fuel: fuel.filter(|_| runs_on.fuel()),
        tank_l: tank_l.filter(|_| runs_on.fuel()),
        plugs: if runs_on.plugs() { plugs } else { Vec::new() },
        battery_kwh: battery_kwh.filter(|_| runs_on.plugs()),
        dc_kw: if runs_on == RunsOn::Electric {
            Some(150.0)
        } else {
            None
        },
        ac_kw: if runs_on.plugs() { Some(7.0) } else { None },
        is_main: first,
        ..Car::default()
    };
    let id = save(k, phone, None, Record::Car(car))?;
    if first {
        set_main(k, phone, &id);
    }
    k.state.welcomed = true;
    let _ = k.save();
    Ok(id)
}

/// Makes a car the main car.
pub fn set_main(k: &mut Kept, phone: &dyn Phone, id: &str) {
    k.settings.set("cars.main", json!(id));
    follow_main_car(k);
    let _ = k.save();
    changed(k, phone);
}

/// Stars or unstars a choice in the fuel bar (§5.1); gives whether it's now starred.
pub fn star(k: &mut Kept, code: &str) -> bool {
    let mut v = k.settings.list("fuels.starred");
    let on = if v.iter().any(|c| c == code) {
        v.retain(|c| c != code);
        false
    } else {
        v.push(code.to_string());
        true
    };
    k.settings.set("fuels.starred", json!(v));
    let _ = k.save();
    on
}

/// Moves a starred choice one place earlier (`earlier`) or later.
pub fn move_star(k: &mut Kept, code: &str, earlier: bool) {
    let mut v = k.settings.list("fuels.starred");
    if let Some(i) = v.iter().position(|c| c == code) {
        let j = if earlier {
            i.checked_sub(1)
        } else {
            Some(i + 1).filter(|j| *j < v.len())
        };
        if let Some(j) = j {
            v.swap(i, j);
        }
    }
    k.settings.set("fuels.starred", json!(v));
    let _ = k.save();
}

/// Chooses a chip (a starred one, or one looked at once from Other).
pub fn choose(k: &mut Kept, code: &str, once: bool) {
    k.state.chosen = code.to_string();
    let starred = k.settings.list("fuels.starred").iter().any(|c| c == code);
    k.state.look_once = if once && !starred {
        code.to_string()
    } else {
        String::new()
    };
    let _ = k.save();
}

/// The chosen choice: the one picked, else the first starred, else U91.
pub fn chosen(k: &Kept) -> Choice {
    Choice::parse(&k.state.chosen)
        .or_else(|| {
            k.settings
                .list("fuels.starred")
                .first()
                .and_then(|c| Choice::parse(c))
        })
        .unwrap_or(Choice::Fuel(Fuel::U91))
}

/// Whether a station or charger (by its source id) is saved: its record id.
pub fn saved_id(k: &Kept, source_id: &str) -> Option<String> {
    k.places()
        .into_iter()
        .find(|p| p.source_ids.iter().any(|s| s == source_id))
        .map(|p| p.id)
}

/// The ☆ on a station or charger: saves it, or (when saved) sends it to the bin. Gives the saved id, or none.
pub fn toggle_saved(
    k: &mut Kept,
    phone: &dyn Phone,
    kind: PlaceType,
    source_ids: &[String],
    name: &str,
) -> Result<Option<String>, Problem> {
    if let Some(id) = source_ids.iter().find_map(|s| saved_id(k, s)) {
        delete(k, phone, &id);
        return Ok(None);
    }
    let order = k.places().iter().map(|p| p.order).max().unwrap_or(0) + 1;
    let p = Place {
        kind,
        source_ids: source_ids.to_vec(),
        name: name.to_string(),
        order,
        ..Place::default()
    };
    save(k, phone, None, Record::Place(p)).map(Some)
}

/// Saves a place (Home, Work or one from search) at a position.
pub fn save_place(
    k: &mut Kept,
    phone: &dyn Phone,
    name: &str,
    label: Option<&str>,
    lat: f64,
    lon: f64,
) -> Result<String, Problem> {
    let existing = label.and_then(|l| k.labelled(l)).map(|p| p.id);
    let order = k.places().iter().map(|p| p.order).max().unwrap_or(0) + 1;
    let p = Place {
        kind: PlaceType::Place,
        name: name.to_string(),
        lat: Some(lat),
        lon: Some(lon),
        label: label.map(str::to_string),
        order,
        ..Place::default()
    };
    save(k, phone, existing.as_deref(), Record::Place(p))
}

/// Saved's Move earlier / Move later.
pub fn move_place(k: &mut Kept, phone: &dyn Phone, id: &str, earlier: bool) {
    let mut all = k.places();
    let Some(i) = all.iter().position(|p| p.id == id) else {
        return;
    };
    let j = if earlier {
        i.checked_sub(1)
    } else {
        Some(i + 1).filter(|j| *j < all.len())
    };
    let Some(j) = j else {
        return;
    };
    all.swap(i, j);
    let now = phone.now();
    for (n, p) in all.into_iter().enumerate() {
        if p.order != n as i64 {
            let id = p.id.clone();
            let p = Place {
                order: n as i64,
                ..p
            };
            let _ = k.put(&id, &Record::Place(p), now);
        }
    }
    changed(k, phone);
}

/// Saves a fill-up; a once-only discount it used is marked used.
pub fn save_fillup(
    k: &mut Kept,
    phone: &dyn Phone,
    id: Option<&str>,
    f: Fillup,
) -> Result<String, Problem> {
    if let Some(d) = f.discount.as_deref() {
        if let Some(Record::Discount(disc)) = k.record(d) {
            if disc.once && disc.used_at.is_none() {
                let used = Discount {
                    used_at: Some(phone.now()),
                    ..disc
                };
                k.put(d, &Record::Discount(used), phone.now())?;
            }
        }
    }
    save(k, phone, id, Record::Fillup(f))
}

/// A setting changed (Refuel's own keys); a main car change re-stars.
pub fn set(k: &mut Kept, phone: &dyn Phone, key: &str, v: Value) {
    k.settings.set(key, v);
    if key == "cars.main" || key == "fuels.follow_main_car" {
        follow_main_car(k);
    }
    let _ = k.save();
    if key == "sources.refresh" || key == "alerts.interval" {
        let every = k
            .settings
            .num("sources.refresh")
            .min(k.settings.num("alerts.interval"))
            .max(15.0);
        phone.every(jobs::REFRESH, every as i64);
    }
    changed(k, phone);
}

/// Whether the Home or Work place (`label`) shows in Home Assistant (`ha: true` on its record; off by default).
pub fn ha(k: &Kept, label: &str) -> bool {
    k.labelled(label)
        .and_then(|p| p.extra.get("ha").and_then(Value::as_bool))
        .unwrap_or(false)
}

/// Settings' Show in Home Assistant switch on Home or Work: sets `ha` on that place's record (Plenty Connect's Home
/// Assistant sensors read it). False when the place isn't set yet.
pub fn set_ha(k: &mut Kept, phone: &dyn Phone, label: &str, on: bool) -> bool {
    let Some(mut p) = k.labelled(label) else {
        return false;
    };
    let id = p.id.clone();
    if on {
        p.extra.insert("ha".into(), Value::Bool(true));
    } else {
        p.extra.remove("ha");
    }
    let ok = k.put(&id, &Record::Place(p), phone.now()).is_ok();
    changed(k, phone);
    ok
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct Fake(Cell<i64>);
    impl Phone for Fake {
        fn now(&self) -> i64 {
            self.0.set(self.0.get() + 1);
            self.0.get()
        }
        fn zone(&self) -> String {
            "Australia/Brisbane".into()
        }
        fn seed(&self) -> u64 {
            7
        }
        fn data_dir(&self) -> Option<std::path::PathBuf> {
            None
        }
    }

    #[test]
    fn first_car_stars_its_fuel_and_charging() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let p = Fake(Cell::new(1000));
        let id = first_car(
            &mut k,
            &p,
            RunsOn::Phev,
            Some(Fuel::U91),
            Some(55),
            vec![Plug::Type2],
            Some(13.0),
        )
        .unwrap();
        assert_eq!(k.main_car().unwrap().id, id);
        assert_eq!(k.settings.list("fuels.starred"), vec!["u91", "charging"]);
        assert!(k.state.welcomed);
        assert_eq!(chosen(&k), Choice::Fuel(Fuel::U91));
        assert!(star(&mut k, "lpg"));
        move_star(&mut k, "lpg", true);
        assert_eq!(
            k.settings.list("fuels.starred"),
            vec!["u91", "lpg", "charging"]
        );
        assert!(!star(&mut k, "lpg"));
        choose(&mut k, "e85", true);
        assert_eq!(k.state.look_once, "e85");
        assert_eq!(chosen(&k).code(), "e85");
    }

    #[test]
    fn first_open_keeps_a_main_car_already_there() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let p = Fake(Cell::new(1000));
        let kept = first_car(
            &mut k,
            &p,
            RunsOn::Petrol,
            Some(Fuel::U91),
            Some(45),
            Vec::new(),
            None,
        )
        .unwrap();
        p.0.set(2000);
        let again = first_car(
            &mut k,
            &p,
            RunsOn::Electric,
            None,
            None,
            vec![Plug::Ccs2],
            Some(60.0),
        )
        .unwrap();
        assert_ne!(kept, again);
        assert_eq!(k.main_car().unwrap().id, kept);
        assert_eq!(k.cars().iter().filter(|c| c.is_main).count(), 1);
    }

    #[test]
    fn saving_a_station_twice_bins_it_and_undo_forgets() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let p = Fake(Cell::new(1000));
        let ids = vec!["qld:1".to_string()];
        let id = toggle_saved(&mut k, &p, PlaceType::Station, &ids, "United Condon")
            .unwrap()
            .unwrap();
        assert_eq!(saved_id(&k, "qld:1"), Some(id.clone()));
        assert_eq!(
            toggle_saved(&mut k, &p, PlaceType::Station, &ids, "United Condon").unwrap(),
            None
        );
        assert_eq!(k.places().len(), 0);
        assert_eq!(k.bin().len(), 1);
        put_back(&mut k, &p, &id);
        assert_eq!(k.places().len(), 1);
        let home = save_place(&mut k, &p, "Home", Some("home"), -19.25, 146.8).unwrap();
        let again = save_place(&mut k, &p, "Home", Some("home"), -19.26, 146.8).unwrap();
        assert_eq!(home, again);
        assert!(!ha(&k, "home"));
        assert!(set_ha(&mut k, &p, "home", true));
        assert!(ha(&k, "home"));
        assert_eq!(
            k.record(&home).map(|r| r.to_value()["ha"].clone()),
            Some(json!(true))
        );
        assert!(!set_ha(&mut k, &p, "work", true));
        move_place(&mut k, &p, &home, true);
        assert_eq!(k.places()[0].id, home);
        undo(&mut k, &p, &home);
        assert!(k.labelled("home").is_none());
    }

    #[test]
    fn a_once_discount_is_used_by_a_fillup() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let p = Fake(Cell::new(1000));
        let d = Discount {
            name: "Docket".into(),
            cents_per_l: 40,
            once: true,
            ..Discount::default()
        };
        let did = save(&mut k, &p, None, Record::Discount(d)).unwrap();
        let f = Fillup {
            discount: Some(did.clone()),
            ..Fillup::default()
        };
        save_fillup(&mut k, &p, None, f).unwrap();
        assert!(k.discounts()[0].used_at.is_some());
        assert_eq!(k.fillups().len(), 1);
    }
}
