//! New South Wales' Fuel API (FuelCheck; api.nsw.gov.au, product 22), which also covers Tasmania (v2, `states=NSW|TAS`)
//! and the ACT stations that have joined FuelCheck. A key and a secret from the person's own api.nsw.gov.au app;
//! the free plan is 2,500 calls a month ([`crate::budget`]). A token (about 12 hours) comes from
//! `oauth/client_credential/accesstoken` with the key and secret; every data call then sends `Authorization: Bearer`,
//! `apikey`, a new `transactionid` and `requesttimestamp` (UTC, `dd/MM/yyyy hh:mm:ss AM`). Stations come from the
//! reference data (`FuelCheckRefData/v2/fuel/lovs`, weekly); prices from `FuelPriceCheck/v2/fuel/prices` the first
//! time each day and `…/prices/new` after. Prices are cents a litre with one decimal; `lastupdated` comes as
//! `dd/MM/yyyy HH:mm:ss` (Sydney time) or `yyyy-MM-dd HH:mm:ss`.

use serde_json::Value;

use super::{id, num, Request};
use crate::fuel::Fuel;
use crate::prices::{Day, Price, Station};

/// The API's address.
pub const BASE: &str = "https://api.onegov.nsw.gov.au";

/// Base64 for the Basic header (no crate for six lines).
pub fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let b = [
            c.first().copied().unwrap_or(0),
            c.get(1).copied().unwrap_or(0),
            c.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= c.len() {
                out.push(char::from(
                    *T.get(((n >> (18 - 6 * i)) & 63) as usize).unwrap_or(&b'='),
                ));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The token call.
pub fn token_request(key: &str, secret: &str) -> Request {
    Request::get(
        format!("{BASE}/oauth/client_credential/accesstoken?grant_type=client_credentials"),
        vec![(
            "Authorization".into(),
            format!(
                "Basic {}",
                base64(format!("{}:{}", key.trim(), secret.trim()).as_bytes())
            ),
        )],
    )
}

/// The token and how long it lasts (ms) from the token call's answer.
pub fn token(json: &str) -> Result<(String, i64), String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let t = v
        .get("access_token")
        .and_then(Value::as_str)
        .ok_or("no access_token")?
        .to_string();
    let secs = v.get("expires_in").and_then(num).unwrap_or(43_199.0);
    Ok((t, (secs * 1000.0) as i64))
}

fn headers(key: &str, token: &str, stamp: &str, txn: &str) -> Vec<(String, String)> {
    vec![
        ("Authorization".into(), format!("Bearer {token}")),
        (
            "Content-Type".into(),
            "application/json; charset=utf-8".into(),
        ),
        ("apikey".into(), key.trim().into()),
        ("transactionid".into(), txn.into()),
        ("requesttimestamp".into(), stamp.into()),
    ]
}

/// The calls: the reference data (stations), and all prices (`full`) or the ones new since the last call.
pub fn requests(key: &str, token: &str, stamp: &str, txn: &str, full: bool) -> Vec<Request> {
    let mut lovs = headers(key, token, stamp, txn);
    lovs.push(("if-modified-since".into(), stamp.into()));
    let path = if full { "prices" } else { "prices/new" };
    vec![
        Request::get(
            format!("{BASE}/FuelCheckRefData/v2/fuel/lovs?states=NSW%7CTAS"),
            lovs,
        ),
        Request::get(
            format!("{BASE}/FuelPriceCheck/v2/fuel/{path}?states=NSW%7CTAS"),
            headers(key, token, stamp, txn),
        ),
    ]
}

/// `requesttimestamp` for a moment: UTC, `dd/MM/yyyy hh:mm:ss AM`.
pub fn stamp(now_ms: i64) -> String {
    let Ok(t) = jiff::Timestamp::from_millisecond(now_ms) else {
        return String::new();
    };
    t.to_zoned(jiff::tz::TimeZone::UTC)
        .strftime("%d/%m/%Y %I:%M:%S %p")
        .to_string()
}

/// FuelCheck's fuel codes into Refuel's (B20, EV and others left out).
pub fn fuel(code: &str) -> Option<Fuel> {
    Some(match code.trim().to_uppercase().as_str() {
        "U91" => Fuel::U91,
        "P95" => Fuel::U95,
        "P98" => Fuel::U98,
        "E10" => Fuel::E10,
        "E85" => Fuel::E85,
        "DL" => Fuel::Diesel,
        "PDL" => Fuel::PremiumDiesel,
        "LPG" => Fuel::Lpg,
        _ => return None,
    })
}

/// A station's state: v2 says it; otherwise the ACT's postcodes and position say ACT.
fn state_of(s: &Value, lat: f64, lon: f64) -> String {
    if let Some(st) = s
        .get("state")
        .and_then(Value::as_str)
        .filter(|x| !x.is_empty())
    {
        return st.to_uppercase();
    }
    if (148.7..=149.4).contains(&lon) && (-35.95..=-35.1).contains(&lat) {
        "ACT".into()
    } else {
        "NSW".into()
    }
}

/// Reads the reference data's stations. Station codes aren't unique across states, so the id carries the state.
pub fn stations(json: &str) -> Result<Vec<Station>, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let list = v
        .pointer("/stations/items")
        .or_else(|| v.get("stations"))
        .and_then(Value::as_array)
        .ok_or("no stations")?;
    Ok(list
        .iter()
        .filter_map(|s| {
            let code = id(s.get("code")?)?;
            let lat = num(s.pointer("/location/latitude")?)?;
            let lon = num(s.pointer("/location/longitude")?)?;
            let state = state_of(s, lat, lon);
            let key = if state == "TAS" { "TAS" } else { "NSW" };
            Some(Station {
                id: format!("nsw:{key}-{code}"),
                state,
                brand: s
                    .get("brand")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                name: s
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                address: s
                    .get("address")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                lat,
                lon,
                hours: None,
            })
        })
        .collect())
}

/// Reads `lastupdated` (Sydney or Hobart time; both are the same zone all year) into ms.
pub fn when(s: &str) -> Option<i64> {
    let s = s.trim();
    let tz = jiff::tz::TimeZone::get("Australia/Sydney").ok()?;
    for f in ["%d/%m/%Y %H:%M:%S", "%Y-%m-%d %H:%M:%S"] {
        if let Ok(dt) = jiff::civil::DateTime::strptime(f, s) {
            return dt.to_zoned(tz).ok().map(|z| z.timestamp().as_millisecond());
        }
    }
    None
}

/// Reads prices (`stationcode`, `fueltype`, `price` in c/L, `lastupdated`, v2's `state`).
pub fn prices(json: &str) -> Result<Vec<Price>, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let list = v
        .get("prices")
        .and_then(Value::as_array)
        .ok_or("no prices")?;
    Ok(list
        .iter()
        .filter_map(|p| {
            let state = p
                .get("state")
                .and_then(Value::as_str)
                .unwrap_or("NSW")
                .to_uppercase();
            let key = if state == "TAS" { "TAS" } else { "NSW" };
            let c = num(p.get("price")?)?;
            if !(10.0..=900.0).contains(&c) {
                return None;
            }
            Some(Price {
                station: format!("nsw:{key}-{}", id(p.get("stationcode")?)?),
                fuel: fuel(p.get("fueltype")?.as_str()?)?,
                price: (c * 10.0).round() as i64,
                at: when(p.get("lastupdated")?.as_str()?)?,
                day: Day::Today,
                out: false,
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_and_headers() {
        assert_eq!(base64(b"key:secret"), "a2V5OnNlY3JldA==");
        assert_eq!(base64(b"ab"), "YWI=");
        assert_eq!(
            token_request("key", "secret").headers[0].1,
            "Basic a2V5OnNlY3JldA=="
        );
        let (t, ms) =
            token(r#"{"access_token":"abc","expires_in":"43199","token_type":"BearerToken"}"#)
                .unwrap();
        assert_eq!((t.as_str(), ms), ("abc", 43_199_000));
        assert!(token("{}").is_err());
        assert_eq!(stamp(1_797_382_800_000), "16/12/2026 01:00:00 AM");
        let r = requests("k", "t", "s", "x", false);
        assert!(r[1].url.contains("/prices/new?states=NSW%7CTAS"));
        assert!(r[0].headers.iter().any(|(k, _)| k == "if-modified-since"));
    }

    #[test]
    fn stations_and_prices_read() {
        let s = stations(include_str!("../../testdata/nsw-lovs.json")).unwrap();
        assert_eq!(s.len(), 3);
        assert_eq!(
            (s[0].id.as_str(), s[0].state.as_str()),
            ("nsw:NSW-1001", "NSW")
        );
        assert_eq!(s[1].state, "ACT", "Canberra, by its position");
        assert_eq!(
            (s[2].id.as_str(), s[2].state.as_str()),
            ("nsw:TAS-1001", "TAS"),
            "the same code in Tasmania"
        );
        let p = prices(include_str!("../../testdata/nsw-prices.json")).unwrap();
        assert_eq!(p.len(), 4, "B20 and the nonsense price left out");
        assert_eq!(
            (p[0].station.as_str(), p[0].fuel, p[0].price),
            ("nsw:NSW-1001", Fuel::U95, 2109)
        );
        assert_eq!(p[0].at, when("16/12/2026 09:05:00").unwrap());
        assert_eq!(p[3].station, "nsw:TAS-1001");
        assert_eq!(when("2026-12-16 09:05:00"), when("16/12/2026 09:05:00"));
        assert_eq!(when("yesterday"), None);
    }
}
