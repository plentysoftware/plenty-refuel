//! The records in the `refuel` collection (design handover §9.2): one collection, a `kind` in each record's data,
//! field names exactly as the handover gives them. Every record keeps the fields it doesn't know (`extra`), so a
//! newer phone's fields survive an older one; `null` clears and a missing field is left alone (the store's merge).
//! Amounts are thousandths (litres or kWh), prices tenths of a cent, totals whole cents.
//!
//! ```
//! use refuel::model::Record;
//! let json = r#"{"kind":"car","name":"Family hybrid","runs_on":"phev","fuel":"u91","tank_l":55,"future":7}"#;
//! let Record::Car(c) = Record::read(json).unwrap() else { unreachable!() };
//! assert_eq!(c.fill_litres(), 50, "90% of 55 L, rounded");
//! assert!(Record::Car(c).to_json().contains("\"future\":7"));
//! ```

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::fuel::{Fuel, Plug, RunsOn};
use crate::money::{Cents, Milli, Tenths};

/// The collection's name on Plenty Connect.
pub const COLLECTION: &str = "refuel";

/// Unknown fields, kept as they came.
pub type Extra = Map<String, Value>;

/// A car (handover §7.2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Car {
    /// The record's id (not in its data; set by the store).
    #[serde(skip)]
    pub id: String,
    /// Its name ("Family hybrid").
    #[serde(default)]
    pub name: String,
    /// What it runs on.
    #[serde(default)]
    pub runs_on: RunsOn,
    /// Its fuel, when it takes fuel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fuel: Option<Fuel>,
    /// Tank size, whole litres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tank_l: Option<i64>,
    /// Usual fill-up, whole litres (none: 90% of the tank).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill_l: Option<i64>,
    /// Uses about, L/100 km.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uses_l100: Option<f64>,
    /// Uses about, kWh/100 km.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uses_kwh100: Option<f64>,
    /// Battery you can use, kWh.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battery_kwh: Option<f64>,
    /// Its plugs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plugs: Vec<Plug>,
    /// Fastest on AC, kW.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ac_kw: Option<f64>,
    /// Fastest on DC, kW (none: it can't fast charge).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dc_kw: Option<f64>,
    /// Whether it's the main car.
    #[serde(default)]
    pub is_main: bool,
    /// Its place in the list.
    #[serde(default)]
    pub order: i64,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

impl Car {
    /// The usual fill-up in whole litres (§8.2): the car's own, else the tank × 0.9 rounded to whole litres (half up),
    /// else 0 when there's no tank.
    pub fn fill_litres(&self) -> i64 {
        if let Some(f) = self.fill_l.filter(|f| *f > 0) {
            return f;
        }
        self.tank_l.map(|t| (t * 9 + 5) / 10).unwrap_or(0)
    }

    /// Whether it can take `plug`.
    pub fn takes(&self, plug: Plug) -> bool {
        self.plugs.contains(&plug) && (!plug.dc() || self.dc_kw.is_some_and(|k| k > 0.0))
    }

    /// The pill under the bar: "Family hybrid · 55 L" or "Family EV · 77 kWh".
    pub fn pill(&self, charging: bool) -> String {
        if charging {
            match self.battery_kwh {
                Some(b) => format!("{} · {} kWh", self.name, trim(b)),
                None => self.name.clone(),
            }
        } else {
            match self.tank_l {
                Some(t) => format!("{} · {t} L", self.name),
                None => self.name.clone(),
            }
        }
    }

    /// The Your cars row's line: "Plug-in hybrid · U91 · 55 L · Type 2 up to 6.6 kW".
    pub fn line(&self) -> String {
        let mut parts = vec![crate::words::w(self.runs_on.word())];
        if self.runs_on.fuel() {
            if let Some(f) = self.fuel {
                parts.push(f.name().to_string());
            }
            if let Some(t) = self.tank_l {
                parts.push(format!("{t} L"));
            }
        }
        if self.runs_on.plugs() {
            if let Some(b) = self.battery_kwh {
                parts.push(format!("{} kWh", trim(b)));
            }
            for p in &self.plugs {
                let kw = if p.dc() { self.dc_kw } else { self.ac_kw };
                match kw {
                    Some(k) => {
                        parts.push(crate::words::fill("rf_plug_up_to", &[p.name(), &trim(k)]))
                    }
                    None => parts.push(p.name().to_string()),
                }
            }
        }
        parts.join(" · ")
    }
}

/// A number without a trailing ".0" ("6.6", "77").
pub fn trim(v: f64) -> String {
    let s = format!("{:.1}", v);
    s.strip_suffix(".0").map(str::to_string).unwrap_or(s)
}

/// What a saved place is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PlaceType {
    /// A fuel station.
    #[default]
    Station,
    /// A charger site.
    Charger,
    /// A place (Home, Work, or saved from search).
    Place,
}

/// A saved station, charger or place (handover §9.2). Stations and chargers are kept by their source ids, so
/// Saved follows them when the price lists change; only places keep a position (Home, Work, saved from search).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Place {
    /// The record's id.
    #[serde(skip)]
    pub id: String,
    /// What it is.
    #[serde(rename = "type", default)]
    pub kind: PlaceType,
    /// The source ids ("qld:61401234", "ocm:12345").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source_ids: Vec<String>,
    /// Its name.
    #[serde(default)]
    pub name: String,
    /// Latitude (places only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lat: Option<f64>,
    /// Longitude (places only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lon: Option<f64>,
    /// `home`, `work` or none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Its place in Saved.
    #[serde(default)]
    pub order: i64,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// A discount (handover §9.2, §8.7).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Discount {
    /// The record's id.
    #[serde(skip)]
    pub id: String,
    /// Its name ("Supermarket docket").
    #[serde(default)]
    pub name: String,
    /// How much, in tenths of a cent a litre (4c = 40).
    #[serde(default)]
    pub cents_per_l: Tenths,
    /// The brands it's taken at (empty: every station).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub brands: Vec<String>,
    /// Used once, then gone.
    #[serde(default)]
    pub once: bool,
    /// When a once discount was used (ms).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub used_at: Option<i64>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// What an alert watches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AlertKind {
    /// A fuel's price in an area falls under the threshold.
    #[default]
    AreaUnder,
    /// A saved station's price drops by the threshold.
    StationDrop,
    /// Charging in an area falls under the threshold.
    ChargingUnder,
}

/// A price alert (handover §9.2, §8.12).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Alert {
    /// The record's id.
    #[serde(skip)]
    pub id: String,
    /// What it watches (kept as `alert`, since every record's `kind` is its record kind).
    #[serde(rename = "alert", default)]
    pub kind: AlertKind,
    /// The fuel (fuel alerts).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fuel: Option<Fuel>,
    /// The plug (charging alerts).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plug: Option<Plug>,
    /// Under this price, or a drop of this much (tenths of a cent).
    #[serde(default)]
    pub threshold: Tenths,
    /// `home`, `work`, a saved place's or station's id, or `anywhere`.
    #[serde(default)]
    pub place: String,
    /// Within this many km.
    #[serde(default = "five")]
    pub radius_km: f64,
    /// Its name (filled in by itself).
    #[serde(default)]
    pub name: String,
    /// When it last fired (ms); it fires again only after the price rises over the threshold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_fired: Option<i64>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

fn five() -> f64 {
    5.0
}

/// A fuel fill-up or a charge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum FillType {
    /// Fuel.
    #[default]
    Fuel,
    /// A charge.
    Charge,
}

/// A fill-up or a charge (handover §9.2, §8.5).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Fillup {
    /// The record's id.
    #[serde(skip)]
    pub id: String,
    /// The car's id.
    #[serde(default)]
    pub car: String,
    /// Fuel or a charge.
    #[serde(rename = "type", default)]
    pub kind: FillType,
    /// Where (the station's name, or "Home").
    #[serde(default)]
    pub place_name: String,
    /// The station's or charger's source id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place_id: Option<String>,
    /// When, as an RFC 9557 time with its zone ("2026-12-09T07:40:00+10:00[Australia/Brisbane]").
    #[serde(default)]
    pub at: String,
    /// Litres or kWh, thousandths.
    #[serde(default)]
    pub amount: Milli,
    /// Tenths of a cent a litre (or a kWh).
    #[serde(default)]
    pub price: Tenths,
    /// What was paid, whole cents.
    #[serde(default)]
    pub total: Cents,
    /// The odometer, km.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub odometer_km: Option<i64>,
    /// Filled the tank (or charged to full).
    #[serde(default)]
    pub filled: bool,
    /// The discount used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discount: Option<String>,
    /// Notes.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    /// A plug-in hybrid's electric km since the last charge (optional).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub electric_km: Option<i64>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// One record of any kind.
#[derive(Debug, Clone, PartialEq)]
pub enum Record {
    /// A car.
    Car(Car),
    /// A saved station, charger or place.
    Place(Place),
    /// A discount.
    Discount(Discount),
    /// An alert.
    Alert(Alert),
    /// A fill-up.
    Fillup(Fillup),
    /// A kind this version doesn't know, kept whole.
    Other(Map<String, Value>),
}

impl Record {
    /// The `kind` field's value.
    pub fn kind(&self) -> &str {
        match self {
            Record::Car(_) => "car",
            Record::Place(_) => "place",
            Record::Discount(_) => "discount",
            Record::Alert(_) => "alert",
            Record::Fillup(_) => "fillup",
            Record::Other(m) => m.get("kind").and_then(Value::as_str).unwrap_or(""),
        }
    }

    /// From a record's data. A known kind that doesn't read is an error (never a crash).
    pub fn from_value(v: Value) -> Result<Record, String> {
        let Value::Object(map) = v else {
            return Err("not an object".into());
        };
        let kind = map
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let mut body = map.clone();
        body.remove("kind");
        let body = Value::Object(body);
        let r = match kind.as_str() {
            "car" => Record::Car(serde_json::from_value(body).map_err(|e| e.to_string())?),
            "place" => Record::Place(serde_json::from_value(body).map_err(|e| e.to_string())?),
            "discount" => {
                Record::Discount(serde_json::from_value(body).map_err(|e| e.to_string())?)
            }
            "alert" => Record::Alert(serde_json::from_value(body).map_err(|e| e.to_string())?),
            "fillup" => Record::Fillup(serde_json::from_value(body).map_err(|e| e.to_string())?),
            _ => Record::Other(map),
        };
        Ok(r)
    }

    /// From a record's data as JSON text.
    pub fn read(json: &str) -> Result<Record, String> {
        Record::from_value(serde_json::from_str(json).map_err(|e| e.to_string())?)
    }

    /// The record's data, with its `kind`.
    pub fn to_value(&self) -> Value {
        let body = match self {
            Record::Car(c) => serde_json::to_value(c),
            Record::Place(p) => serde_json::to_value(p),
            Record::Discount(d) => serde_json::to_value(d),
            Record::Alert(a) => serde_json::to_value(a),
            Record::Fillup(f) => serde_json::to_value(f),
            Record::Other(m) => return Value::Object(m.clone()),
        };
        let mut out = Map::new();
        out.insert("kind".into(), Value::String(self.kind().to_string()));
        if let Ok(Value::Object(m)) = body {
            for (k, v) in m {
                out.insert(k, v);
            }
        }
        Value::Object(out)
    }

    /// The record's data as JSON text.
    pub fn to_json(&self) -> String {
        self.to_value().to_string()
    }

    /// Sets the id (it lives outside the data).
    pub fn with_id(mut self, id: &str) -> Record {
        match &mut self {
            Record::Car(c) => c.id = id.into(),
            Record::Place(p) => p.id = id.into(),
            Record::Discount(d) => d.id = id.into(),
            Record::Alert(a) => a.id = id.into(),
            Record::Fillup(f) => f.id = id.into(),
            Record::Other(_) => {}
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_round_trips_with_unknown_fields() {
        let samples = [
            r#"{"kind":"car","name":"Family EV","runs_on":"electric","battery_kwh":77.0,"plugs":["type2","ccs2"],"ac_kw":11.0,"dc_kw":175.0,"is_main":true,"order":0,"x":1}"#,
            r#"{"kind":"place","type":"station","source_ids":["qld:61401234"],"name":"Puma Bohle Plains","order":2,"x":1}"#,
            r#"{"kind":"discount","name":"Supermarket docket","cents_per_l":40,"brands":["Coles Express"],"once":true,"x":1}"#,
            r#"{"kind":"alert","alert":"area_under","fuel":"u91","threshold":1899,"place":"home","radius_km":5.0,"name":"U91 under 189.9 near Home","x":1}"#,
            r#"{"kind":"fillup","car":"c1","type":"fuel","place_name":"United Condon","at":"2026-12-09T07:40:00+10:00[Australia/Brisbane]","amount":41200,"price":1929,"total":7947,"odometer_km":45210,"filled":true,"x":1}"#,
            r#"{"kind":"trip","from":"a"}"#,
        ];
        for s in samples {
            let r = Record::read(s).unwrap();
            let back = r.to_value();
            assert_eq!(
                back["x"],
                serde_json::from_str::<Value>(s).unwrap()["x"],
                "{s}"
            );
            assert_eq!(Record::from_value(back).unwrap(), r);
        }
    }

    #[test]
    fn a_bad_record_is_an_error_not_a_crash() {
        assert!(Record::read(r#"{"kind":"car","tank_l":"lots"}"#).is_err());
        assert!(Record::read("[1]").is_err());
        assert!(Record::read("not json").is_err());
    }

    #[test]
    fn cars_say_what_they_are() {
        let c = Car {
            name: "Family hybrid".into(),
            runs_on: RunsOn::Phev,
            fuel: Some(Fuel::U91),
            tank_l: Some(55),
            plugs: vec![Plug::Type2],
            ac_kw: Some(6.6),
            ..Car::default()
        };
        assert_eq!(
            c.line(),
            "Plug-in hybrid · U91 · 55 L · Type 2 up to 6.6 kW"
        );
        assert_eq!(c.pill(false), "Family hybrid · 55 L");
        assert!(c.takes(Plug::Type2) && !c.takes(Plug::Ccs2));
        let fast = Car {
            plugs: vec![Plug::Ccs2],
            dc_kw: None,
            ..c.clone()
        };
        assert!(
            !fast.takes(Plug::Ccs2),
            "a CCS2 plug without DC kW can't fast charge"
        );
        assert_eq!(
            Car {
                fill_l: Some(45),
                ..c
            }
            .fill_litres(),
            45
        );
        assert_eq!(Car::default().fill_litres(), 0);
    }
}
