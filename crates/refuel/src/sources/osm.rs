//! OpenStreetMap's charging stations (`amenity=charging_station`), through an Overpass query for one fixed grid
//! square, kept a month. OpenStreetMap data is ODbL: "© OpenStreetMap contributors" shows with each charger and in
//! About. Sockets: `socket:type2`, `socket:type2_combo` (CCS2), `socket:chademo`, each a count, with
//! `socket:<type>:output` ("150 kW"); `opening_hours`, `fee`, `charge`, `operator`, `network`, `brand`.
//!
//! The public Overpass server asks apps to go easy: with Plenty Connect the household's server fetches OpenStreetMap
//! for everyone; on a phone alone Refuel asks only for the squares it needs, at most once a month each.

use serde_json::Value;

use super::{num, Request};
use crate::chargers::{Connection, Site, Source};
use crate::fuel::Plug;
use crate::geo::Square;

/// The public Overpass server.
pub const OVERPASS: &str = "https://overpass-api.de/api/interpreter";

/// The query for one grid square (south, west, north, east).
pub fn query(sq: Square) -> String {
    let (s, w, n, e) = sq.bbox();
    format!("[out:json][timeout:60];nwr[\"amenity\"=\"charging_station\"]({s:.1},{w:.1},{n:.1},{e:.1});out center tags;")
}

/// The call for one grid square.
pub fn request(sq: Square) -> Request {
    let q: String = query(sq)
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect();
    Request::get(
        format!("{OVERPASS}?data={q}"),
        vec![("User-Agent".into(), "PlentyRefuel/0.1.0".into())],
    )
}

/// "150 kW", "22", "7.4kW" into kW.
fn kw(s: &str) -> Option<f64> {
    let n: String = s
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let v: f64 = n.parse().ok()?;
    Some(
        if s.to_lowercase().contains("w") && !s.to_lowercase().contains("kw") {
            v / 1000.0
        } else {
            v
        },
    )
}

/// A `charge` tag into tenths of a cent a kWh ("0.61 AUD/kWh").
fn charge(s: &str) -> Option<i64> {
    super::ocm::price(&s.replace("AUD", "$"))
}

/// Reads Overpass's answer into sites.
pub fn read(json: &str) -> Result<Vec<Site>, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let list = v
        .get("elements")
        .and_then(Value::as_array)
        .ok_or("no elements")?;
    Ok(list
        .iter()
        .filter_map(|el| {
            let t = el.get("tags")?;
            let tag = |k: &str| t.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            let lat = el
                .get("lat")
                .and_then(num)
                .or_else(|| el.pointer("/center/lat").and_then(num))?;
            let lon = el
                .get("lon")
                .and_then(num)
                .or_else(|| el.pointer("/center/lon").and_then(num))?;
            let mut conns = Vec::new();
            for (key, plug) in [
                ("type2_combo", Plug::Ccs2),
                ("type2", Plug::Type2),
                ("chademo", Plug::Chademo),
                ("nacs", Plug::Other),
            ] {
                let count = tag(&format!("socket:{key}"));
                if count.is_empty() || count == "no" {
                    continue;
                }
                conns.push(Connection {
                    plug,
                    kw: kw(&tag(&format!("socket:{key}:output"))),
                    count: count.parse().unwrap_or(1),
                });
            }
            let fee = tag("fee");
            let network = [tag("network"), tag("brand"), tag("operator")]
                .into_iter()
                .find(|s| !s.is_empty())
                .unwrap_or_default();
            let kind = el.get("type").and_then(Value::as_str).unwrap_or("node");
            let id = super::id(el.get("id")?)?;
            Some(Site {
                name: tag("name"),
                network,
                operator: tag("operator"),
                lat,
                lon,
                connections: conns,
                price: if fee == "no" {
                    Some(0)
                } else {
                    charge(&tag("charge"))
                },
                hours: Some(tag("opening_hours")).filter(|s| !s.is_empty()),
                ..Site::from(Source::Osm, &format!("osm:{kind}/{id}"))
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sites_read() {
        let s = read(include_str!("../../testdata/osm-chargers.json")).unwrap();
        assert_eq!(s.len(), 3, "no position: left out");
        assert_eq!(s[0].id, "osm:node/101");
        assert_eq!(
            s[0].connections[0],
            Connection {
                plug: Plug::Ccs2,
                kw: Some(350.0),
                count: 4
            }
        );
        assert_eq!(s[0].price, Some(610));
        assert_eq!(s[0].hours.as_deref(), Some("24/7"));
        assert_eq!(
            (s[1].id.as_str(), s[1].lat, s[1].price),
            ("osm:way/202", -19.28, Some(0))
        );
        assert_eq!(s[2].network, "Tesla");
        assert!(read("{}").is_err());
    }

    #[test]
    fn asked_by_grid_square() {
        let sq = Square::containing(-19.26, 146.82);
        assert!(query(sq).contains("(-19.5,146.5,-19.0,147.0)"));
        assert!(request(sq).position_free());
    }
}
