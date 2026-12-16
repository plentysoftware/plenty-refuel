//! The government charger lists (Declan's answer R3: every charger location from the open sources from day one).
//! Whole lists, fetched weekly, no key:
//!
//! - **Queensland:** Transport and Main Roads, "Find a charging station – Electric vehicle", CSV, CC BY 4.0 (last
//!   changed September 2022, so older than the other sources).
//! - **New South Wales:** Transport for NSW, "EV Charging Locations", CSV, Creative Commons Attribution. The file's
//!   name changes each update, so its address is read from the dataset's own CKAN listing first.
//! - **Victoria:** DEECA, "Government Funded Public EV Chargers", GeoJSON through its WFS, CC BY 3.0 AU.

use serde_json::Value;

use super::{num, Request};
use crate::chargers::{Connection, Site, Source};
use crate::fuel::Plug;

/// Queensland's list.
pub const QLD: &str =
    "https://www.tmr.qld.gov.au/-/media/aboutus/corpinfo/Open%20data/findachargingev/csl_ev.csv";
/// NSW's dataset listing (its newest CSV's address is in it).
pub const NSW_LISTING: &str = "https://opendata.transport.nsw.gov.au/data/api/3/action/package_show?id=be1c4de4-4517-4bd0-8a09-2965ddfc7179";
/// Victoria's list.
pub const VIC: &str = "https://opendata.maps.vic.gov.au/geoserver/wfs?service=WFS&version=2.0.0&request=GetFeature&typeNames=open-data-platform:dcav_site&outputFormat=application/json";

/// The three calls.
pub fn requests() -> Vec<Request> {
    [QLD, NSW_LISTING, VIC]
        .iter()
        .map(|u| Request::get((*u).to_string(), vec![]))
        .collect()
}

/// The newest CSV's address from NSW's dataset listing.
pub fn nsw_csv_url(json: &str) -> Option<String> {
    let v: Value = serde_json::from_str(json).ok()?;
    v.pointer("/result/resources")?
        .as_array()?
        .iter()
        .rev()
        .find(|r| {
            r.get("format")
                .and_then(Value::as_str)
                .is_some_and(|f| f.eq_ignore_ascii_case("csv"))
                && r.get("url")
                    .and_then(Value::as_str)
                    .is_some_and(|u| u.starts_with("https://"))
        })
        .and_then(|r| r.get("url").and_then(Value::as_str))
        .map(str::to_string)
}

/// Plug names in a list ("CCS2, CHAdeMO", "1 x CCS2, 1 x CHAdeMO") into connections, with the counts given.
fn plugs(text: &str, kw: Option<f64>) -> Vec<Connection> {
    text.split([',', ';', '/'])
        .filter_map(|p| {
            let p = p.trim().to_lowercase();
            let count = p
                .split_once(" x ")
                .and_then(|(n, _)| n.trim().parse().ok())
                .unwrap_or(1);
            let plug = if p.contains("ccs") || p.contains("combo") {
                Plug::Ccs2
            } else if p.contains("chademo") {
                Plug::Chademo
            } else if p.contains("type 2") || p.contains("type2") {
                Plug::Type2
            } else if p.is_empty() {
                return None;
            } else {
                Plug::Other
            };
            Some(Connection {
                plug,
                kw: if plug.dc() { kw } else { None },
                count,
            })
        })
        .collect()
}

fn kw_in(s: &str) -> Option<f64> {
    let low = s.to_lowercase();
    let at = low.find("kw")?;
    let before: String = low
        .get(..at)?
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    before.chars().rev().collect::<String>().parse().ok()
}

fn csv_rows(text: &str) -> Vec<std::collections::HashMap<String, String>> {
    let mut r = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(text.trim_start_matches('\u{feff}').as_bytes());
    let Ok(head) = r.headers().cloned() else {
        return Vec::new();
    };
    r.records()
        .filter_map(Result::ok)
        .map(|rec| {
            head.iter()
                .zip(rec.iter())
                .map(|(h, v)| (h.trim().to_string(), v.trim().to_string()))
                .collect()
        })
        .collect()
}

/// Reads Queensland's CSV.
pub fn qld(text: &str) -> Vec<Site> {
    csv_rows(text)
        .into_iter()
        .enumerate()
        .filter_map(|(i, r)| {
            let lat: f64 = r.get("Latitude")?.parse().ok()?;
            let lon: f64 = r.get("Longitude")?.parse().ok()?;
            let name = r.get("Location Name").cloned().unwrap_or_default();
            Some(Site {
                name: name.clone(),
                operator: r.get("Host").cloned().unwrap_or_default(),
                address: r.get("Address").cloned().unwrap_or_default(),
                lat,
                lon,
                connections: plugs(
                    r.get("Charging plugs available")
                        .map(String::as_str)
                        .unwrap_or(""),
                    None,
                ),
                ..Site::from(Source::Government, &format!("qld-gov:{i}-{}", slug(&name)))
            })
        })
        .collect()
}

/// Reads NSW's CSV (sites marked "Upcoming" left out).
pub fn nsw(text: &str) -> Vec<Site> {
    csv_rows(text)
        .into_iter()
        .filter(|r| {
            !r.get("Charger_Type")
                .is_some_and(|t| t.eq_ignore_ascii_case("upcoming"))
        })
        .filter_map(|r| {
            let lat: f64 = r.get("Latitude")?.parse().ok()?;
            let lon: f64 = r.get("Longitude")?.parse().ok()?;
            let kind = r.get("Charger_Type").cloned().unwrap_or_default();
            let kw = r.get("Charger_rating").and_then(|s| kw_in(s));
            let count = r
                .get("Number_of_plugs")
                .and_then(|n| n.parse().ok())
                .unwrap_or(1);
            let plug = if kind.to_lowercase().contains("dc") {
                Plug::Ccs2
            } else {
                Plug::Type2
            };
            let op = r.get("Operator").cloned().unwrap_or_default();
            Some(Site {
                name: r.get("Station_name").cloned().unwrap_or_default(),
                network: op.clone(),
                operator: op,
                address: r.get("Station_address").cloned().unwrap_or_default(),
                lat,
                lon,
                connections: vec![Connection { plug, kw, count }],
                ..Site::from(
                    Source::Government,
                    &format!("nsw-gov:{}", r.get("OBJECTID")?),
                )
            })
        })
        .collect()
}

/// Reads Victoria's GeoJSON.
pub fn vic(json: &str) -> Result<Vec<Site>, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let list = v
        .get("features")
        .and_then(Value::as_array)
        .ok_or("no features")?;
    Ok(list
        .iter()
        .enumerate()
        .filter_map(|(i, f)| {
            let p = f.get("properties")?;
            let lat = p.get("latitude").and_then(num)?;
            let lon = p.get("longitude").and_then(num)?;
            let s = |k: &str| p.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            let kw = kw_in(&s("chargers"));
            Some(Site {
                name: s("location"),
                operator: s("company"),
                address: s("address"),
                lat,
                lon,
                connections: plugs(&s("plug_type"), kw),
                ..Site::from(
                    Source::Government,
                    &format!("vic-gov:{i}-{}", slug(&s("location"))),
                )
            })
        })
        .collect())
}

fn slug(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .take(24)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_lists_read() {
        let q = qld(include_str!("../../testdata/qld-gov-chargers.csv"));
        assert_eq!(q.len(), 1);
        assert_eq!(
            q[0].connections.iter().map(|c| c.plug).collect::<Vec<_>>(),
            [Plug::Ccs2, Plug::Chademo]
        );
        assert_eq!(q[0].sources, vec![Source::Government]);
        let n = nsw(include_str!("../../testdata/nsw-gov-chargers.csv"));
        assert_eq!(n.len(), 1, "upcoming sites left out");
        assert_eq!(
            n[0].connections,
            vec![Connection {
                plug: Plug::Ccs2,
                kw: Some(50.0),
                count: 2
            }]
        );
        assert_eq!(n[0].network, "NRMA");
        let v = vic(include_str!("../../testdata/vic-gov-chargers.json")).unwrap();
        assert_eq!(
            v[0].connections[0],
            Connection {
                plug: Plug::Ccs2,
                kw: Some(25.0),
                count: 1
            }
        );
        assert!(vic("[]").is_err());
        let listing = r#"{"result":{"resources":[{"format":"PDF","url":"https://x/doc.pdf"},{"format":"CSV","url":"https://x/ev_20261007.csv"}]}}"#;
        assert_eq!(
            nsw_csv_url(listing).as_deref(),
            Some("https://x/ev_20261007.csv")
        );
        assert_eq!(nsw_csv_url("{}"), None);
    }
}
