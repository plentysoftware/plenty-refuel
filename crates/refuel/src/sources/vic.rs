//! Victoria's Servo Saver Public API (Service Victoria's Fair Fuel Open Data API v1.0). An **API Consumer ID** from
//! Service Victoria (sent as `x-consumer-id`), a new UUID per request (`x-transactionid`) and a User-Agent naming the
//! app. Prices are **at least 24 hours old** (so every Victorian price says "Yesterday's price"); at most 10 requests a
//! minute; Refuel asks once a day. Licensed CC BY 4.0 with the notice "© State of Victoria accessed via the Victorian
//! Government Service Victoria Platform"; the data may not be changed before it's shown.

use serde_json::Value;

use super::{num, Request};
use crate::fuel::Fuel;
use crate::prices::{Day, Price, Station};

/// The API's address.
pub const BASE: &str = "https://api.fuel.service.vic.gov.au/open-data/v1";

/// The two calls: brands (names), and every station with its prices.
pub fn requests(consumer_id: &str, txn: &str) -> Vec<Request> {
    let h = || {
        vec![
            ("x-consumer-id".to_string(), consumer_id.trim().to_string()),
            ("x-transactionid".to_string(), txn.to_string()),
            ("User-Agent".to_string(), "PlentyRefuel/0.1.0".to_string()),
        ]
    };
    vec![
        Request::get(format!("{BASE}/fuel/reference-data/brands"), h()),
        Request::get(format!("{BASE}/fuel/prices"), h()),
    ]
}

/// Victoria's fuel codes into Refuel's.
pub fn fuel(code: &str) -> Option<Fuel> {
    Some(match code.trim().to_uppercase().as_str() {
        "U91" => Fuel::U91,
        "P95" => Fuel::U95,
        "P98" => Fuel::U98,
        "E10" => Fuel::E10,
        "E85" => Fuel::E85,
        "DSL" => Fuel::Diesel,
        "PDSL" => Fuel::PremiumDiesel,
        "LPG" => Fuel::Lpg,
        _ => return None,
    })
}

/// Reads the brands into (id, name).
pub fn brands(json: &str) -> Result<Vec<(String, String)>, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let list = v
        .get("brands")
        .and_then(Value::as_array)
        .ok_or("no brands")?;
    Ok(list
        .iter()
        .filter_map(|b| {
            Some((
                super::id(b.get("id")?)?,
                b.get("name")?.as_str()?.to_string(),
            ))
        })
        .collect())
}

/// Reads `fuel/prices`: each `fuelPriceDetails` entry's station and its `fuelPrices` (`isAvailable` false: out).
pub fn read(
    json: &str,
    brand_names: &[(String, String)],
) -> Result<(Vec<Station>, Vec<Price>), String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let list = v
        .get("fuelPriceDetails")
        .and_then(Value::as_array)
        .ok_or("no fuelPriceDetails")?;
    let mut stations = Vec::new();
    let mut prices = Vec::new();
    for d in list {
        let Some(st) = d.get("fuelStation") else {
            continue;
        };
        let (Some(sid), Some(lat), Some(lon)) = (
            st.get("id").and_then(super::id),
            st.pointer("/location/latitude").and_then(num),
            st.pointer("/location/longitude").and_then(num),
        ) else {
            continue;
        };
        let id = format!("vic:{sid}");
        let brand_id = st.get("brandId").and_then(super::id).unwrap_or_default();
        stations.push(Station {
            id: id.clone(),
            state: "VIC".into(),
            brand: brand_names
                .iter()
                .find(|(i, _)| *i == brand_id)
                .map(|(_, n)| n.clone())
                .unwrap_or_default(),
            name: st
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            address: st
                .get("address")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            lat,
            lon,
            hours: None,
        });
        for p in d
            .get("fuelPrices")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(f) = p.get("fuelType").and_then(Value::as_str).and_then(fuel) else {
                continue;
            };
            let Some(at) = p
                .get("updatedAt")
                .and_then(Value::as_str)
                .and_then(|s| s.parse::<jiff::Timestamp>().ok())
            else {
                continue;
            };
            let available = p
                .get("isAvailable")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            let price = p.get("price").and_then(num);
            let out = !available;
            let Some(c) = price.or(if out { Some(0.0) } else { None }) else {
                continue;
            };
            prices.push(Price {
                station: id.clone(),
                fuel: f,
                price: if out { 0 } else { (c * 10.0).round() as i64 },
                at: at.as_millisecond(),
                day: Day::Yesterday,
                out,
            });
        }
    }
    Ok((stations, prices))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prices_are_yesterdays() {
        let b = brands(r#"{"brands":[{"id":"7","name":"Shell","type":"major"}]}"#).unwrap();
        let (s, p) = read(include_str!("../../testdata/vic-prices.json"), &b).unwrap();
        assert_eq!(s.len(), 1);
        assert_eq!(
            (s[0].id.as_str(), s[0].brand.as_str()),
            ("vic:st-1", "Shell")
        );
        assert_eq!(p.len(), 3, "CNG and the null price left out");
        assert!(p.iter().all(|x| x.day == Day::Yesterday));
        assert_eq!((p[0].fuel, p[0].price), (Fuel::U91, 1899));
        assert!(p[2].out && p[2].fuel == Fuel::Lpg);
        assert!(read("{}", &b).is_err());
        let r = requests("made-up", "uuid");
        assert!(r[1].url.ends_with("/fuel/prices"));
        assert!(r[1]
            .headers
            .iter()
            .any(|(k, v)| k == "x-consumer-id" && v == "made-up"));
    }
}
