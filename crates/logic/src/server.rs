//! The household's server's prices and chargers (design handover §8.10, §12.2; Plenty Connect's `refuel-prices` and
//! `refuel-chargers`): with **Use the server's prices first** on, a refresh asks the server for the states it has
//! (its keys, never sent to phones), and the phone calls a state itself only for a state the server doesn't have
//! and the phone has a key for. Stations come once a day; prices only as they changed since the server's last
//! answer. Chargers come per state, merged on the server, instead of the phone asking each grid square.
//!
//! The server is reached through [`Server`] (Plenty Connect's signed, encrypted link on the phone; a fake in tests).

use refuel::chargers::Site;
use refuel::prices::{Price, Station, DAY};
use refuel::sources::fuel_sources;
use serde_json::Value;

use crate::keep::Asked;
use crate::plan::SERVER_PATH;

/// The server's prices feature (`hello.features`).
pub const PRICES: &str = "refuel-prices";
/// The server's chargers feature.
pub const CHARGERS: &str = "refuel-chargers";

/// The household's server, as a refresh sees it.
pub trait Server {
    /// What the server offers (`hello.features`).
    fn features(&self) -> Vec<String>;
    /// A signed GET of one of the server's addresses: its JSON, or the problem in plain words.
    fn get(&self, path: &str) -> Result<Value, String>;
}

/// Whether the server offers a feature.
pub fn offers(s: &dyn Server, feature: &str) -> bool {
    s.features().iter().any(|f| f == feature)
}

/// The fuel sources the server has prices for now (`qld`, `wa`…), kept in `asked` for Fuel data's rows. None when
/// the server doesn't offer prices; on a problem, none either, so the phone falls back to its own keys.
pub fn states(s: &dyn Server, asked: &mut Asked) -> Vec<String> {
    if !offers(s, PRICES) {
        asked.server_has.clear();
        return Vec::new();
    }
    match s.get(&format!("{SERVER_PATH}/sources")) {
        Ok(v) => {
            let has: Vec<String> = v
                .get("sources")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter(|x| x.get("has").and_then(Value::as_bool) == Some(true))
                        .filter_map(|x| x.get("id").and_then(Value::as_str))
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            asked.server_has = has.clone();
            has
        }
        Err(_) => Vec::new(),
    }
}

fn list<T: serde::de::DeserializeOwned>(v: &Value, key: &str) -> Vec<T> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| serde_json::from_value(x.clone()).ok())
                .collect()
        })
        .unwrap_or_default()
}

/// Asks the server for these sources' states: each state's stations once a day (then all its prices), else only the
/// prices that changed since its last answer.
pub fn fetch(
    s: &dyn Server,
    asked: &mut Asked,
    ids: &[String],
    now: i64,
) -> Result<(Vec<Station>, Vec<Price>), String> {
    let mut stations = Vec::new();
    let mut prices = Vec::new();
    for src in fuel_sources()
        .iter()
        .filter(|x| ids.iter().any(|i| i == x.id))
    {
        for state in src.states {
            let code = state.code();
            let ref_key = format!("server_{code}_ref");
            let mut since = asked
                .server_since
                .iter()
                .find(|(c, _)| c == code)
                .map(|(_, t)| *t)
                .unwrap_or(0);
            if now - asked.last_of(&ref_key) >= DAY {
                let v = s.get(&format!("{SERVER_PATH}/stations?state={code}"))?;
                stations.extend(list::<Station>(&v, "stations"));
                asked.note(&ref_key, true, now);
                since = 0;
            }
            let v = s.get(&format!("{SERVER_PATH}/prices?state={code}&since={since}"))?;
            prices.extend(list::<Price>(&v, "prices"));
            if let Some(t) = v.get("now").and_then(Value::as_i64) {
                asked.server_since.retain(|(c, _)| c != code);
                asked.server_since.push((code.to_string(), t));
            }
        }
    }
    Ok((stations, prices))
}

/// A state's charger list from the server (merged there), or None when the server has none for it.
pub fn chargers(s: &dyn Server, state: &str) -> Result<Option<Vec<Site>>, String> {
    let v = s.get(&format!("{SERVER_PATH}/chargers?state={state}"))?;
    if v.get("updated").is_none_or(Value::is_null) {
        return Ok(None);
    }
    Ok(Some(list::<Site>(&v, "chargers")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::cell::RefCell;

    /// A server with QLD's prices and Queensland's chargers.
    pub struct Fake {
        pub asked: RefCell<Vec<String>>,
        pub features: Vec<String>,
    }

    impl Server for Fake {
        fn features(&self) -> Vec<String> {
            self.features.clone()
        }
        fn get(&self, path: &str) -> Result<Value, String> {
            self.asked.borrow_mut().push(path.to_string());
            let p = path.trim_start_matches(SERVER_PATH);
            Ok(if p == "/sources" {
                json!({"sources": [{"id": "qld", "has": true}, {"id": "nsw", "has": false}], "now": 5})
            } else if p.starts_with("/stations?state=QLD") {
                json!({"state": "QLD", "stations": [{"id": "qld:1", "state": "QLD", "name": "United Condon", "lat": -19.25, "lon": 146.79}]})
            } else if p.starts_with("/prices?state=QLD") {
                json!({"state": "QLD", "now": 77, "prices": [{"station": "qld:1", "fuel": "u91", "price": 1929, "at": 70}]})
            } else if p.starts_with("/chargers?state=QLD") {
                json!({"state": "QLD", "updated": 9, "chargers": [{"id": "ocm:1", "name": "Evie Aitkenvale", "lat": -19.25, "lon": 146.79}]})
            } else {
                json!({"updated": null, "chargers": []})
            })
        }
    }

    #[test]
    fn the_servers_states_prices_and_chargers() {
        let s = Fake {
            asked: RefCell::new(Vec::new()),
            features: vec![PRICES.into(), CHARGERS.into()],
        };
        let mut asked = Asked::default();
        assert_eq!(states(&s, &mut asked), vec!["qld".to_string()]);
        assert_eq!(asked.server_has, vec!["qld".to_string()]);
        let (st, pr) = fetch(&s, &mut asked, &["qld".into()], 1_797_000_000_000).unwrap();
        assert_eq!((st.len(), pr.len()), (1, 1));
        assert_eq!(pr[0].price, 1929);
        // the next refresh asks only for what changed since the server's last answer
        let (st, _) = fetch(&s, &mut asked, &["qld".into()], 1_797_000_001_000).unwrap();
        assert!(st.is_empty(), "stations once a day");
        assert!(s
            .asked
            .borrow()
            .last()
            .unwrap()
            .ends_with("/prices?state=QLD&since=77"));
        assert_eq!(chargers(&s, "QLD").unwrap().unwrap().len(), 1);
        assert!(chargers(&s, "NT").unwrap().is_none());
        let none = Fake {
            asked: RefCell::new(Vec::new()),
            features: Vec::new(),
        };
        assert!(states(&none, &mut asked).is_empty());
        assert!(asked.server_has.is_empty());
        assert!(
            none.asked.borrow().is_empty(),
            "no prices feature: not asked"
        );
    }
}
