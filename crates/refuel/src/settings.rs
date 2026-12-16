//! Refuel's settings (design handover §7): every key with its default, and the keys that never leave this phone.
//! State keys and the Open Charge Map key aren't settings at all: they're in the Keystore (`sources.<state>.key`
//! names the alias), never synced and never in backups (§9.3).

use serde_json::{json, Map, Value};

/// Every key and its default (§7.2 to §7.15).
pub fn defaults() -> Map<String, Value> {
    let v = json!({
        "cars.main": "",
        "cars.switch_on_nearby": true,
        "fillups.odometer": true,
        "fillups.home_kwh_price": 300,
        "fillups.remind": false,
        "discounts.apply": true,
        "fuels.starred": [],
        "fuels.follow_main_car": true,
        "alerts.interval": 30,
        "alerts.quiet": "22:00-06:00",
        "list.opens_on": "map",
        "list.radius_km": 5,
        "list.sort": "price",
        "map.style": "theme",
        "list.show_closed": false,
        "list.show_out_of_stock": true,
        "list.hidden_brands": [],
        "directions.app": "",
        "list.worth_the_drive": true,
        "history.phone_months": "3",
        "trends.area": "home",
        "trends.wa_tomorrow": true,
        "online.connect": true,
        "online.qld": true,
        "online.nsw": true,
        "online.wa": true,
        "online.sa": true,
        "online.vic": true,
        "online.ocm": true,
        "online.osm": true,
        "online.tiles": true,
        "sources.refresh": 30,
        "sources.wifi_only": false,
        "chargers.osm": true,
        "chargers.ocm": true,
        "chargers.gov": true,
        "chargers.networks": [],
        "chargers.refresh": "week",
        "notify.alerts": true,
        "notify.big_changes": true,
        "notify.wa_tomorrow": false,
        "notify.source_problem": true,
        "notify.fillup_reminder": false,
        "connect.server_prices_first": true,
        "calc.from": 20,
        "calc.to": 80,
        "calc.charger_kw": 50,
    });
    match v {
        Value::Object(m) => m,
        _ => Map::new(),
    }
}

/// Keys that stay on this phone (§7's "yes" rows): never in the settings copy, never in a backup's settings.
pub const PHONE_ONLY: [&str; 6] = [
    "directions.app",
    "history.phone_months",
    "sources.refresh",
    "sources.wifi_only",
    "chargers.refresh",
    "calc.charger_kw",
];

/// The notification channels (§7.11): (setting, channel id).
pub const CHANNELS: [(&str, &str); 5] = [
    ("notify.alerts", "refuel.alerts"),
    ("notify.big_changes", "refuel.big_changes"),
    ("notify.wa_tomorrow", "refuel.wa_tomorrow"),
    ("notify.source_problem", "refuel.source_problem"),
    ("notify.fillup_reminder", "refuel.fillup_reminder"),
];

/// The settings, read over the defaults.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings(pub Map<String, Value>);

impl Default for Settings {
    fn default() -> Settings {
        Settings(defaults())
    }
}

impl Settings {
    /// From the settings file's JSON; unknown keys kept, wrong types fall back to the default.
    pub fn read(json: &str) -> Settings {
        let mut s = defaults();
        if let Ok(Value::Object(m)) = serde_json::from_str::<Value>(json) {
            for (k, v) in m {
                let ok = match s.get(&k) {
                    Some(d) => std::mem::discriminant(d) == std::mem::discriminant(&v),
                    None => true,
                };
                if ok {
                    s.insert(k, v);
                }
            }
        }
        Settings(s)
    }

    /// A switch.
    pub fn bool(&self, k: &str) -> bool {
        self.0.get(k).and_then(Value::as_bool).unwrap_or(false)
    }

    /// A number.
    pub fn num(&self, k: &str) -> f64 {
        self.0.get(k).and_then(Value::as_f64).unwrap_or(0.0)
    }

    /// Words.
    pub fn text(&self, k: &str) -> String {
        self.0
            .get(k)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    }

    /// A list of words.
    pub fn list(&self, k: &str) -> Vec<String> {
        self.0
            .get(k)
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Sets a key.
    pub fn set(&mut self, k: &str, v: Value) {
        self.0.insert(k.to_string(), v);
    }

    /// The copy that travels (Plenty Connect's `refuel-<personId>` and backups): phone-only keys left out.
    pub fn travelling(&self) -> Map<String, Value> {
        self.0
            .iter()
            .filter(|(k, _)| !PHONE_ONLY.contains(&k.as_str()))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    /// The file's JSON.
    pub fn to_json(&self) -> String {
        Value::Object(self.0.clone()).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_reading() {
        let s = Settings::read(r#"{"list.radius_km":10,"list.sort":7,"new.key":"x"}"#);
        assert_eq!(s.num("list.radius_km"), 10.0);
        assert_eq!(
            s.text("list.sort"),
            "price",
            "a wrong type keeps the default"
        );
        assert_eq!(s.text("new.key"), "x");
        assert!(s.bool("discounts.apply"));
        assert_eq!(s.text("alerts.quiet"), "22:00-06:00");
        assert_eq!(Settings::read("nope"), Settings::default());
    }

    #[test]
    fn phone_only_keys_never_travel_and_keys_are_not_settings() {
        let t = Settings::default().travelling();
        for k in PHONE_ONLY {
            assert!(defaults().contains_key(k), "{k} has a default");
            assert!(!t.contains_key(k), "{k} stays on this phone");
        }
        assert!(
            defaults().keys().all(|k| !k.ends_with(".key")),
            "keys live in the Keystore, never in settings"
        );
        // Settings › Plenty Connect's "Stays on this phone" card says so
        let card = crate::words::w("rf_connect_stays");
        assert!(
            card.contains("state keys")
                && card.contains("map areas")
                && card.contains("own settings")
        );
    }
}
