//! Map's "Search a place or station" (design handover §5.1), done on the phone: nothing typed is sent anywhere, and
//! neither is the person's position. A saved place (Home, Work, one saved from search) comes first, then a station
//! by its name, then a suburb or postcode found in the stations' addresses (the middle of the stations there).
//!
//! ```
//! use refuel::find::place;
//! use refuel::prices::Station;
//! let s = Station { id: "qld:1".into(), state: "QLD".into(), name: "Puma Ross River Road".into(),
//!     address: "1 Main St, Aitkenvale QLD 4814".into(), lat: -19.25, lon: 146.79, ..Station::default() };
//! assert_eq!(place("aitkenvale", &[], &[s]).unwrap().name, "Aitkenvale");
//! ```

use crate::prices::Station;

/// What a search found.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// What it's called ("Home", "Puma Aitkenvale", "Aitkenvale").
    pub name: String,
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
    /// A station's id when it's a station.
    pub station: Option<String>,
}

/// Australia's cities and larger towns (their middles, to about a kilometre), for a search before any prices have come
/// in: without location or a state's key there are no stations yet, and "Sydney" found nothing (the phone check of
/// 18 Dec 2026). Kept on the phone, as everything here.
pub const TOWNS: &[(&str, f64, f64)] = &[
    ("Sydney", -33.869, 151.209),
    ("Melbourne", -37.814, 144.963),
    ("Brisbane", -27.470, 153.026),
    ("Perth", -31.952, 115.861),
    ("Adelaide", -34.929, 138.601),
    ("Hobart", -42.882, 147.327),
    ("Darwin", -12.463, 130.842),
    ("Canberra", -35.281, 149.130),
    ("Gold Coast", -28.017, 153.400),
    ("Sunshine Coast", -26.650, 153.067),
    ("Newcastle", -32.928, 151.782),
    ("Wollongong", -34.425, 150.893),
    ("Geelong", -38.149, 144.361),
    ("Townsville", -19.259, 146.817),
    ("Cairns", -16.919, 145.771),
    ("Toowoomba", -27.561, 151.954),
    ("Ballarat", -37.562, 143.850),
    ("Bendigo", -36.757, 144.279),
    ("Albury", -36.080, 146.916),
    ("Wodonga", -36.122, 146.888),
    ("Launceston", -41.437, 147.139),
    ("Mackay", -21.141, 149.186),
    ("Rockhampton", -23.378, 150.512),
    ("Bundaberg", -24.866, 152.349),
    ("Hervey Bay", -25.288, 152.768),
    ("Gladstone", -23.843, 151.256),
    ("Wagga Wagga", -35.115, 147.368),
    ("Coffs Harbour", -30.296, 153.114),
    ("Port Macquarie", -31.430, 152.909),
    ("Tamworth", -31.091, 150.930),
    ("Orange", -33.284, 149.100),
    ("Dubbo", -32.249, 148.601),
    ("Bathurst", -33.420, 149.578),
    ("Lismore", -28.814, 153.278),
    ("Armidale", -30.513, 151.666),
    ("Shepparton", -36.380, 145.399),
    ("Mildura", -34.206, 142.136),
    ("Warrnambool", -38.383, 142.483),
    ("Traralgon", -38.195, 146.540),
    ("Mount Gambier", -37.829, 140.783),
    ("Whyalla", -33.033, 137.584),
    ("Port Augusta", -32.493, 137.766),
    ("Murray Bridge", -35.120, 139.273),
    ("Bunbury", -33.327, 115.641),
    ("Geraldton", -28.774, 114.615),
    ("Kalgoorlie", -30.749, 121.466),
    ("Albany", -35.023, 117.884),
    ("Broome", -17.962, 122.236),
    ("Karratha", -20.736, 116.846),
    ("Port Hedland", -20.311, 118.575),
    ("Mandurah", -32.529, 115.722),
    ("Busselton", -33.652, 115.345),
    ("Alice Springs", -23.698, 133.881),
    ("Katherine", -14.465, 132.264),
    ("Devonport", -41.180, 146.346),
    ("Burnie", -41.052, 145.906),
    ("Mount Isa", -20.725, 139.497),
    ("Emerald", -23.527, 148.160),
    ("Gympie", -26.190, 152.665),
    ("Maryborough", -25.540, 152.702),
    ("Ipswich", -27.614, 152.758),
    ("Logan", -27.639, 153.109),
    ("Penrith", -33.751, 150.694),
    ("Parramatta", -33.815, 151.001),
    ("Gosford", -33.425, 151.342),
    ("Nowra", -34.874, 150.600),
    ("Goulburn", -34.755, 149.718),
    ("Queanbeyan", -35.354, 149.232),
    ("Broken Hill", -31.954, 141.453),
    ("Griffith", -34.288, 146.051),
    ("Horsham", -36.712, 142.200),
    ("Echuca", -36.130, 144.750),
    ("Sale", -38.104, 147.068),
    ("Frankston", -38.144, 145.126),
];

fn words_in(hay: &str, q: &str) -> bool {
    let hay = hay.to_lowercase();
    hay.match_indices(q).any(|(i, _)| {
        let before = hay.get(..i).and_then(|s| s.chars().last());
        let after = hay.get(i + q.len()..).and_then(|s| s.chars().next());
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

fn middle(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

/// Finds a place by its words: `saved` is (name, lat, lon) of the person's places.
pub fn place(query: &str, saved: &[(String, f64, f64)], stations: &[Station]) -> Option<Found> {
    let q = query.trim().to_lowercase();
    if q.chars().count() < 2 {
        return None;
    }
    if let Some((name, lat, lon)) = saved
        .iter()
        .find(|(n, _, _)| n.to_lowercase() == q)
        .or_else(|| saved.iter().find(|(n, _, _)| n.to_lowercase().contains(&q)))
    {
        return Some(Found {
            name: name.clone(),
            lat: *lat,
            lon: *lon,
            station: None,
        });
    }
    if let Some(s) = stations
        .iter()
        .find(|s| s.name.to_lowercase() == q)
        .or_else(|| stations.iter().find(|s| s.name.to_lowercase().contains(&q)))
    {
        return Some(Found {
            name: s.name.clone(),
            lat: s.lat,
            lon: s.lon,
            station: Some(s.id.clone()),
        });
    }
    let there: Vec<&Station> = stations
        .iter()
        .filter(|s| words_in(&s.address, &q))
        .collect();
    if there.is_empty() {
        // a city or larger town kept on the phone (no stations there yet)
        let t = TOWNS
            .iter()
            .find(|(n, _, _)| n.to_lowercase() == q)
            .or_else(|| {
                TOWNS
                    .iter()
                    .find(|(n, _, _)| n.to_lowercase().starts_with(&q))
            })?;
        return Some(Found {
            name: t.0.to_string(),
            lat: t.1,
            lon: t.2,
            station: None,
        });
    }
    let name = there
        .first()
        .and_then(|s| {
            let low = s.address.to_lowercase();
            let i = low.find(&q)?;
            s.address.get(i..i + q.len()).map(str::to_string)
        })
        .unwrap_or_else(|| query.trim().to_string());
    Some(Found {
        name,
        lat: middle(there.iter().map(|s| s.lat).collect()),
        lon: middle(there.iter().map(|s| s.lon).collect()),
        station: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(id: &str, name: &str, address: &str, lat: f64, lon: f64) -> Station {
        Station {
            id: id.into(),
            state: "QLD".into(),
            name: name.into(),
            address: address.into(),
            lat,
            lon,
            ..Station::default()
        }
    }

    #[test]
    fn a_city_is_found_before_any_prices_come_in() {
        let f = place("Sydney", &[], &[]).unwrap();
        assert_eq!(f.name, "Sydney");
        assert!((f.lat + 33.87).abs() < 0.1 && (f.lon - 151.21).abs() < 0.1);
        assert_eq!(place("wagga", &[], &[]).unwrap().name, "Wagga Wagga");
        assert!(place("Nowhereville", &[], &[]).is_none());
    }

    #[test]
    fn saved_places_then_stations_then_suburbs() {
        let saved = vec![("Home".to_string(), -27.5, 153.0)];
        let list = vec![
            st(
                "a",
                "Puma Aitkenvale",
                "1 Main St, Aitkenvale QLD 4814",
                -19.25,
                146.79,
            ),
            st(
                "b",
                "Shell Kirwan",
                "2 High Rd, Kirwan QLD 4815",
                -19.26,
                146.81,
            ),
            st(
                "c",
                "BP Kirwan",
                "9 Low Rd, Kirwan QLD 4815",
                -19.28,
                146.83,
            ),
            st(
                "d",
                "Ampol Kirwan",
                "3 Mid Rd, Kirwan QLD 4815",
                -19.27,
                146.82,
            ),
        ];
        assert_eq!(place("home", &saved, &list).unwrap().lat, -27.5);
        let s = place("shell kirwan", &saved, &list).unwrap();
        assert_eq!(s.station.as_deref(), Some("b"));
        let k = place("4815", &saved, &list).unwrap();
        assert_eq!((k.lat, k.station), (-19.27, None));
        assert!(place("Aitkenvale", &saved, &list).is_some());
        assert!(place("x", &saved, &list).is_none(), "too short");
        assert!(
            place("irwa", &[], &[st("e", "E", "Kirwan", 0.0, 0.0)]).is_none(),
            "whole words only"
        );
        // a city kept on the phone is found without stations (Darwin was "nothing" before 0.22.0)
        assert_eq!(place("Darwin", &saved, &list).unwrap().name, "Darwin");
        assert!(place("Nowhereville", &saved, &list).is_none());
    }
}
