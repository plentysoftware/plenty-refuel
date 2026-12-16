//! Open Charge Map (api.openchargemap.io v3): charging sites with their plugs, output, operator and usage cost. A key
//! from the person's own Open Charge Map account (`X-API-Key`), a User-Agent naming the app, asked by fixed grid
//! square (`boundingbox=(lat,lng),(lat2,lng2)`, top left then bottom right) and kept a week. Contributed data is
//! CC BY 4.0; each charger's screen and About name Open Charge Map. Connection types: 25 and 1036 Type 2, 33 CCS2,
//! 2 CHAdeMO; the rest are "Other".

use serde_json::Value;

use super::{num, Request};
use crate::chargers::{Connection, Site, Source};
use crate::fuel::Plug;
use crate::geo::Square;

/// The API's address.
pub const BASE: &str = "https://api.openchargemap.io/v3/poi";

/// The call for one grid square.
pub fn request(sq: Square, key: &str) -> Request {
    let (s, w, n, e) = sq.bbox();
    Request::get(
        format!("{BASE}?output=json&countrycode=AU&compact=true&verbose=false&maxresults=5000&boundingbox=({n:.1},{w:.1}),({s:.1},{e:.1})"),
        vec![("X-API-Key".into(), key.trim().into()), ("User-Agent".into(), "PlentyRefuel/0.1.0".into())],
    )
}

/// Open Charge Map's connection type into a plug.
pub fn plug(type_id: i64) -> Plug {
    match type_id {
        25 | 1036 => Plug::Type2,
        33 => Plug::Ccs2,
        2 => Plug::Chademo,
        _ => Plug::Other,
    }
}

/// A usage cost into tenths of a cent a kWh, when it says one plainly ("$0.61 per kWh", "61c/kWh", "Free").
pub fn price(cost: &str) -> Option<i64> {
    let c = cost.to_lowercase();
    if c.trim() == "free" || c.starts_with("free") {
        return Some(0);
    }
    if !c.contains("kwh") {
        return None;
    }
    let num: String = c
        .chars()
        .skip_while(|ch| !ch.is_ascii_digit())
        .take_while(|ch| ch.is_ascii_digit() || *ch == '.')
        .collect();
    let v: f64 = num.parse().ok()?;
    let cents = if c.contains('$') || v < 5.0 {
        v * 100.0
    } else {
        v
    };
    (cents > 0.0 && cents < 500.0).then(|| (cents * 10.0).round() as i64)
}

/// Reads the answer into sites.
pub fn read(json: &str) -> Result<Vec<Site>, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let list = v.as_array().ok_or("not a list")?;
    Ok(list
        .iter()
        .filter_map(|p| {
            let a = p.get("AddressInfo")?;
            let lat = num(a.get("Latitude")?)?;
            let lon = num(a.get("Longitude")?)?;
            let mut conns: Vec<Connection> = Vec::new();
            for c in p
                .get("Connections")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let pl = plug(
                    c.get("ConnectionTypeID")
                        .and_then(Value::as_i64)
                        .unwrap_or(0),
                );
                let kw = c.get("PowerKW").and_then(num);
                let count = c
                    .get("Quantity")
                    .and_then(Value::as_u64)
                    .and_then(|q| u32::try_from(q).ok())
                    .unwrap_or(1)
                    .max(1);
                if let Some(x) = conns.iter_mut().find(|x| x.plug == pl && x.kw == kw) {
                    x.count += count;
                } else {
                    conns.push(Connection {
                        plug: pl,
                        kw,
                        count,
                    });
                }
            }
            let cost = p
                .get("UsageCost")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            let operator = p
                .pointer("/OperatorInfo/Title")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let address = [
                a.get("AddressLine1"),
                a.get("Town"),
                a.get("StateOrProvince"),
            ]
            .iter()
            .filter_map(|x| x.and_then(Value::as_str))
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
            Some(Site {
                name: a
                    .get("Title")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                network: operator.clone(),
                operator,
                address,
                lat,
                lon,
                connections: conns,
                price: price(&cost),
                price_words: (!cost.is_empty()).then_some(cost),
                ..Site::from(Source::Ocm, &format!("ocm:{}", super::id(p.get("ID")?)?))
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sites_read() {
        let s = read(include_str!("../../testdata/ocm-poi.json")).unwrap();
        assert_eq!(s.len(), 3);
        assert_eq!(s[0].id, "ocm:12345");
        assert_eq!(s[0].network, "Evie Networks");
        assert_eq!(
            s[0].connections,
            vec![
                Connection {
                    plug: Plug::Ccs2,
                    kw: Some(350.0),
                    count: 4
                },
                Connection {
                    plug: Plug::Chademo,
                    kw: Some(50.0),
                    count: 1
                }
            ]
        );
        assert_eq!(s[0].price, Some(610));
        assert_eq!(s[1].price, Some(0));
        assert_eq!(s[1].connections[1].plug, Plug::Other, "the wall socket");
        assert_eq!(s[2].price, None);
        assert_eq!(s[2].price_words.as_deref(), Some("Pay at the counter"));
        assert_eq!(price("61c/kWh"), Some(610));
        assert_eq!(price("AUD 0.55/kWh"), Some(550));
        assert_eq!(price("$1 a session"), None);
    }

    #[test]
    fn asked_by_grid_square() {
        let r = request(Square::containing(-19.26, 146.82), "made-up");
        assert!(
            r.url.ends_with("boundingbox=(-19.0,146.5),(-19.5,147.0)"),
            "{}",
            r.url
        );
        assert!(r.position_free());
    }
}
