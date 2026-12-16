//! What Refuel keeps on the phone: its records in Plenty Core's store (one collection, `refuel`), the settings file
//! (`refuel-settings.json`), the app's own state (`refuel-app.json`), and the caches in `cache/` (stations, prices,
//! charger sites, price history, the NSW call budget, when each source was last asked). Caches are never records:
//! never synced, never in backups (§9.3, §9.4). Every read of the store is fresh, so a sync is always seen.

use std::path::{Path, PathBuf};

use plenty_store::Store;
use refuel::chargers::Site;
use refuel::history::{Change, History};
use refuel::model::{Alert, Car, Discount, Fillup, Place, Record, COLLECTION};
use refuel::prices::{Price, Station};
use refuel::settings::Settings;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};

/// The app's own state, beside the store.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct State {
    /// First open is done.
    pub welcomed: bool,
    /// A count for new ids.
    pub n: u64,
    /// The choice looked at once from Other (a fuel bar code), until another is chosen.
    pub look_once: String,
    /// The chosen choice in the fuel bar (a code: `U91`, `charging`, `plug:ccs2`).
    pub chosen: String,
    /// The car chosen on Nearby (an id; "" for the main car).
    pub car: String,
    /// Where Refuel was last opened (grid-free, stays on the phone): for widgets when there's no Home.
    pub last_at: Option<(f64, f64)>,
    /// The person's shared Plenty Core settings (look, accessibility, region), as Plenty Core keeps them.
    pub shared: serde_json::Map<String, Value>,
    /// The backup folder the person picked (Android's address for it), or "" for the app's own folder.
    pub backup_tree: String,
    /// The person Plenty Connect knows on this phone, once joined ("" before).
    pub person: String,
    /// The calculator's last numbers: from %, to %, charger kW, price (tenths a kWh).
    pub calc: (u8, u8, f64, i64),
}

impl State {
    fn read(v: &Value) -> State {
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let f = |k: &str| v.get(k).and_then(Value::as_f64);
        State {
            welcomed: v.get("welcomed").and_then(Value::as_bool).unwrap_or(false),
            n: v.get("n").and_then(Value::as_u64).unwrap_or(0),
            look_once: s("lookOnce"),
            chosen: s("chosen"),
            car: s("car"),
            last_at: f("lastLat").zip(f("lastLon")),
            shared: v
                .get("shared")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default(),
            backup_tree: s("backupTree"),
            person: s("person"),
            calc: {
                let from = f("calcFrom").map(|x| x.clamp(0.0, 100.0) as u8);
                let to = f("calcTo").map(|x| x.clamp(0.0, 100.0) as u8);
                // a file written before the person set the numbers (0 to 0) means the defaults, 20 to 80
                let (from, to) = match (from, to) {
                    (Some(a), Some(b)) if a < b => (a, b),
                    _ => (20, 80),
                };
                (
                    from,
                    to,
                    f("calcKw").filter(|k| *k > 0.0).unwrap_or(50.0),
                    v.get("calcPrice").and_then(Value::as_i64).unwrap_or(0),
                )
            },
        }
    }

    fn to_value(&self) -> Value {
        json!({
            "welcomed": self.welcomed,
            "n": self.n,
            "lookOnce": self.look_once,
            "chosen": self.chosen,
            "car": self.car,
            "lastLat": self.last_at.map(|p| p.0),
            "lastLon": self.last_at.map(|p| p.1),
            "shared": self.shared,
            "backupTree": self.backup_tree,
            "person": self.person,
            "calcFrom": self.calc.0,
            "calcTo": self.calc.1,
            "calcKw": self.calc.2,
            "calcPrice": self.calc.3,
        })
    }
}

/// When each source was last asked, and which failed (`cache/sources.json`).
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct Asked {
    /// (source, ms) of the last try that worked.
    #[serde(default)]
    pub last: Vec<(String, i64)>,
    /// Sources whose last try failed.
    #[serde(default)]
    pub failing: Vec<String>,
    /// NSW's access token and when it runs out (ms). A cache, never a record.
    #[serde(default)]
    pub nsw_token: Option<(String, i64)>,
    /// Charger squares asked (square key, source, ms).
    #[serde(default)]
    pub squares: Vec<(String, String, i64)>,
    /// When Plenty Connect's sync last worked (ms), and its last problem.
    #[serde(default)]
    pub synced: i64,
    /// The last sync's problem in plain words.
    #[serde(default)]
    pub sync_problem: String,
    /// The states the household's server has prices for (`qld`, `wa`…), as it last said.
    #[serde(default)]
    pub server_has: Vec<String>,
    /// Each state's last answer time from the server (`QLD`, ms): the next asks only for what changed since.
    #[serde(default)]
    pub server_since: Vec<(String, i64)>,
    /// The day WA's tomorrow prices were last said (`2026-12-17`, WA's date).
    #[serde(default)]
    pub wa_said: String,
    /// When Remind me to log a fill-up last said so (ms).
    #[serde(default)]
    pub remind_said: i64,
}

impl Asked {
    /// When `source` was last asked (0: never).
    pub fn last_of(&self, source: &str) -> i64 {
        self.last
            .iter()
            .find(|(s, _)| s == source)
            .map(|(_, t)| *t)
            .unwrap_or(0)
    }

    /// Notes a try at `source`.
    pub fn note(&mut self, source: &str, ok: bool, now: i64) {
        self.failing.retain(|s| s != source);
        if ok {
            self.last.retain(|(s, _)| s != source);
            self.last.push((source.to_string(), now));
        } else {
            self.failing.push(source.to_string());
        }
    }
}

/// Everything kept, open.
pub struct Kept {
    /// The store.
    pub store: Store,
    /// Refuel's settings.
    pub settings: Settings,
    /// The app's own state.
    pub state: State,
    dir: PathBuf,
}

/// Why something couldn't be kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem(pub String);

/// The cache files.
pub mod cache {
    /// Every station seen (all states).
    pub const STATIONS: &str = "stations.json";
    /// Every price now.
    pub const PRICES: &str = "prices.json";
    /// Charger sites, merged.
    pub const CHARGERS: &str = "chargers.json";
    /// Price history (changes only).
    pub const HISTORY: &str = "history.json";
    /// The NSW call budget.
    pub const NSW_BUDGET: &str = "nsw-budget.json";
    /// When sources were asked.
    pub const ASKED: &str = "sources.json";
}

impl Kept {
    /// The folder everything is kept in.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Opens (or makes) what's kept in `dir`.
    pub fn open(dir: &Path) -> Result<Kept, Problem> {
        std::fs::create_dir_all(dir.join("cache")).map_err(|e| Problem(e.to_string()))?;
        let store = Store::open(&dir.join("store")).map_err(|e| Problem(e.to_string()))?;
        let settings = std::fs::read_to_string(dir.join("refuel-settings.json"))
            .map(|t| Settings::read(&t))
            .unwrap_or_default();
        let state = std::fs::read_to_string(dir.join("refuel-app.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .map(|v| State::read(&v))
            .unwrap_or_else(|| State::read(&Value::Null));
        Ok(Kept {
            store,
            settings,
            state,
            dir: dir.to_path_buf(),
        })
    }

    /// Writes the settings file and the state (written whole, through a temporary file).
    pub fn save(&self) -> Result<(), Problem> {
        write_whole(
            &self.dir.join("refuel-settings.json"),
            &self.settings.to_json(),
        )?;
        write_whole(
            &self.dir.join("refuel-app.json"),
            &self.state.to_value().to_string(),
        )
    }

    /// A cache file, read (missing or unreadable: the default).
    pub fn cached<T: DeserializeOwned + Default>(&self, name: &str) -> T {
        std::fs::read_to_string(self.dir.join("cache").join(name))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// Writes a cache file whole.
    pub fn cache<T: Serialize>(&self, name: &str, v: &T) -> Result<(), Problem> {
        let text = serde_json::to_string(v).map_err(|e| Problem(e.to_string()))?;
        write_whole(&self.dir.join("cache").join(name), &text)
    }

    /// Every station kept.
    pub fn stations(&self) -> Vec<Station> {
        self.cached(cache::STATIONS)
    }

    /// Every price kept.
    pub fn prices(&self) -> Vec<Price> {
        self.cached(cache::PRICES)
    }

    /// Every charger site kept.
    pub fn chargers(&self) -> Vec<Site> {
        self.cached(cache::CHARGERS)
    }

    /// The price history.
    pub fn history(&self) -> History {
        History::from_rows(&self.cached::<Vec<Change>>(cache::HISTORY))
    }

    /// Keeps the price history.
    pub fn keep_history(&self, h: &History) -> Result<(), Problem> {
        self.cache(cache::HISTORY, &h.rows())
    }

    /// When sources were asked.
    pub fn asked(&self) -> Asked {
        self.cached(cache::ASKED)
    }

    /// The NSW budget.
    pub fn nsw_budget(&self) -> refuel::budget::CallBudget {
        std::fs::read_to_string(self.dir.join("cache").join(cache::NSW_BUDGET))
            .map(|t| refuel::budget::nsw_read(&t))
            .unwrap_or_else(|_| refuel::budget::nsw())
    }

    /// Keeps the NSW budget.
    pub fn keep_nsw_budget(&self, b: &refuel::budget::CallBudget) -> Result<(), Problem> {
        write_whole(
            &self.dir.join("cache").join(cache::NSW_BUDGET),
            &b.to_json(),
        )
    }

    /// Every record in the collection, read (records that can't be read are left alone, never a crash).
    pub fn records(&self) -> Vec<Record> {
        self.store
            .list(COLLECTION)
            .unwrap_or_default()
            .into_iter()
            .filter(|s| !s.deleted)
            .filter_map(|s| Some(Record::from_value(s.data).ok()?.with_id(&s.id)))
            .collect()
    }

    /// The cars, in their order.
    pub fn cars(&self) -> Vec<Car> {
        let mut v: Vec<Car> = self
            .records()
            .into_iter()
            .filter_map(|r| match r {
                Record::Car(c) => Some(c),
                _ => None,
            })
            .collect();
        v.sort_by(|a, b| a.order.cmp(&b.order).then(a.name.cmp(&b.name)));
        v
    }

    /// The main car: Settings' main car, else the one marked main, else the first.
    pub fn main_car(&self) -> Option<Car> {
        let all = self.cars();
        let main = self.settings.text("cars.main");
        all.iter()
            .find(|c| !main.is_empty() && c.id == main)
            .or_else(|| all.iter().find(|c| c.is_main))
            .or_else(|| all.first())
            .cloned()
    }

    /// The car chosen on Nearby, else the main car.
    pub fn current_car(&self) -> Option<Car> {
        self.cars()
            .into_iter()
            .find(|c| c.id == self.state.car)
            .or_else(|| self.main_car())
    }

    /// Saved stations, chargers and places, in their order.
    pub fn places(&self) -> Vec<Place> {
        let mut v: Vec<Place> = self
            .records()
            .into_iter()
            .filter_map(|r| match r {
                Record::Place(p) => Some(p),
                _ => None,
            })
            .collect();
        v.sort_by_key(|p| p.order);
        v
    }

    /// The discounts.
    pub fn discounts(&self) -> Vec<Discount> {
        self.records()
            .into_iter()
            .filter_map(|r| match r {
                Record::Discount(d) => Some(d),
                _ => None,
            })
            .collect()
    }

    /// The alerts.
    pub fn alerts(&self) -> Vec<Alert> {
        self.records()
            .into_iter()
            .filter_map(|r| match r {
                Record::Alert(a) => Some(a),
                _ => None,
            })
            .collect()
    }

    /// The fill-ups.
    pub fn fillups(&self) -> Vec<Fillup> {
        self.records()
            .into_iter()
            .filter_map(|r| match r {
                Record::Fillup(f) => Some(f),
                _ => None,
            })
            .collect()
    }

    /// One record.
    pub fn record(&self, id: &str) -> Option<Record> {
        let s = self
            .store
            .get(COLLECTION, id)
            .ok()
            .flatten()
            .filter(|s| !s.deleted)?;
        Some(Record::from_value(s.data).ok()?.with_id(id))
    }

    /// Keeps a record under `id` (it's marked to be sent).
    pub fn put(&self, id: &str, r: &Record, now: i64) -> Result<(), Problem> {
        self.store
            .put(COLLECTION, id, r.to_value(), now)
            .map_err(|e| Problem(e.to_string()))
    }

    /// What's in the bin from Refuel: (id, record, when binned).
    pub fn bin(&self) -> Vec<(String, Record, i64)> {
        self.store
            .bin(COLLECTION)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|s| {
                let r = Record::from_value(s.data).ok()?.with_id(&s.id);
                Some((s.id, r, s.deleted_at.unwrap_or(0)))
            })
            .collect()
    }

    /// The saved place labelled `home` or `work`.
    pub fn labelled(&self, label: &str) -> Option<Place> {
        self.places()
            .into_iter()
            .find(|p| p.label.as_deref() == Some(label) && p.lat.is_some())
    }
}

fn write_whole(path: &Path, text: &str) -> Result<(), Problem> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text).map_err(|e| Problem(e.to_string()))?;
    std::fs::rename(&tmp, path).map_err(|e| Problem(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use refuel::fuel::{Fuel, RunsOn};

    #[test]
    fn records_state_and_caches_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::open(dir.path()).unwrap();
        let car = Car {
            name: "Family hybrid".into(),
            runs_on: RunsOn::Phev,
            fuel: Some(Fuel::U91),
            tank_l: Some(55),
            ..Car::default()
        };
        k.put("c1", &Record::Car(car), 1).unwrap();
        k.put(
            "x",
            &Record::Other(
                json!({"kind": "later", "a": 1})
                    .as_object()
                    .unwrap()
                    .clone(),
            ),
            1,
        )
        .unwrap();
        assert_eq!(k.cars().len(), 1);
        assert_eq!(k.main_car().unwrap().id, "c1");
        assert_eq!(k.records().len(), 2);
        let st = Station {
            id: "qld:1".into(),
            name: "United Condon".into(),
            ..Station::default()
        };
        k.cache(cache::STATIONS, &vec![st]).unwrap();
        assert_eq!(k.stations()[0].name, "United Condon");
        let mut h = History::default();
        h.see("qld:1", Fuel::U91, 1929, 10);
        h.see("qld:1", Fuel::U91, 1899, 20);
        k.keep_history(&h).unwrap();
        assert_eq!(k.history().rows().len(), 2);
        let mut a = Asked::default();
        a.note("qld", true, 5);
        a.note("nsw", false, 5);
        k.cache(cache::ASKED, &a).unwrap();
        assert_eq!(k.asked().last_of("qld"), 5);
        assert_eq!(k.asked().failing, vec!["nsw".to_string()]);
        let mut k2 = k;
        k2.state.welcomed = true;
        k2.state.calc = (10, 90, 150.0, 610);
        k2.settings.set("list.sort", json!("distance"));
        k2.save().unwrap();
        drop(k2);
        let back = Kept::open(dir.path()).unwrap();
        assert!(back.state.welcomed);
        assert_eq!(back.state.calc, (10, 90, 150.0, 610));
        assert_eq!(back.settings.text("list.sort"), "distance");
    }
}
