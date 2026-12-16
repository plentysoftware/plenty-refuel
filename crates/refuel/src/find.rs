//! Map's "Search a place or station" (design handover §5.1), done on the phone: nothing typed is sent anywhere, and
//! neither is the person's position. A saved place (Home, Work, one saved from search) comes first, then a station
//! by its name, then a suburb or postcode found in the stations' addresses (the middle of the stations there).
//!
//! ```
//! use refuel::find::place;
//! use refuel::prices::Station;
//! let s = Station { id: "qld:1".into(), state: "QLD".into(), name: "Puma Aitkenvale".into(),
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
        return None;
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
                "2 High Rd, Kirwan QLD 4814",
                -19.26,
                146.81,
            ),
            st(
                "c",
                "BP Kirwan",
                "9 Low Rd, Kirwan QLD 4814",
                -19.28,
                146.83,
            ),
            st(
                "d",
                "Ampol Kirwan",
                "3 Mid Rd, Kirwan QLD 4814",
                -19.27,
                146.82,
            ),
        ];
        assert_eq!(place("home", &saved, &list).unwrap().lat, -27.5);
        let s = place("shell kirwan", &saved, &list).unwrap();
        assert_eq!(s.station.as_deref(), Some("b"));
        let k = place("4814", &saved, &list).unwrap();
        assert_eq!((k.lat, k.station), (-19.27, None));
        assert!(place("Aitkenvale", &saved, &list).is_some());
        assert!(place("x", &saved, &list).is_none(), "too short");
        assert!(
            place("irwa", &[], &[st("e", "E", "Kirwan", 0.0, 0.0)]).is_none(),
            "whole words only"
        );
        assert!(place("Darwin", &saved, &list).is_none());
    }
}
