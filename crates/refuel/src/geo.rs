//! Distances and the fixed grid squares that keep a person's location on the phone (design handover §1.5, §8.9).
//!
//! **The privacy line:** a source outside the household's own server is only ever asked for a whole state or a
//! whole fixed 0.5° grid square. [`Square`]s are fixed to the world's 0.5° lines, so the edges sent never depend on
//! where the person is inside one: two people anywhere in the same square send exactly the same request.
//!
//! ```
//! use refuel::geo::{km, Square};
//! let townsville = Square::containing(-19.2590, 146.8169);
//! assert_eq!(townsville.bbox(), (-19.5, 146.5, -19.0, 147.0));
//! assert!((km(-19.2590, 146.8169, -19.3200, 146.7300) - 11.2).abs() < 0.2);
//! ```

/// Earth's mean radius in km.
const EARTH_KM: f64 = 6371.0088;

/// The grid's size in degrees (§8.9: fixed 0.5° squares).
pub const GRID: f64 = 0.5;

/// Straight-line roads are longer: distances on roads are taken as straight line × 1.3, unless the map gives road
/// distance (§8.3).
pub const ROAD: f64 = 1.3;

/// The straight-line (great circle) distance in km.
pub fn km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let (p1, p2) = (lat1.to_radians(), lat2.to_radians());
    let dp = p2 - p1;
    let dl = (lon2 - lon1).to_radians();
    let a = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    2.0 * EARTH_KM * a.sqrt().min(1.0).asin()
}

/// The distance in metres.
pub fn metres(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    km(lat1, lon1, lat2, lon2) * 1000.0
}

/// A distance as shown: "850 m", "1.2 km", "23 km".
pub fn distance_words(km: f64) -> String {
    if !km.is_finite() || km < 0.0 {
        return String::new();
    }
    if km < 1.0 {
        format!("{} m", ((km * 1000.0) / 10.0).round() as i64 * 10)
    } else if km < 10.0 {
        format!("{:.1} km", km)
    } else {
        format!("{} km", km.round() as i64)
    }
}

/// One fixed 0.5° grid square, named by its south-west corner in half degrees.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Square {
    /// The south edge, in half degrees (−39.0° = −78).
    pub south: i32,
    /// The west edge, in half degrees.
    pub west: i32,
}

impl Square {
    /// The square a point is in.
    pub fn containing(lat: f64, lon: f64) -> Square {
        Square {
            south: (lat / GRID).floor() as i32,
            west: (lon / GRID).floor() as i32,
        }
    }

    /// Its edges as (south, west, north, east) in degrees: always whole multiples of 0.5°.
    pub fn bbox(self) -> (f64, f64, f64, f64) {
        let s = f64::from(self.south) * GRID;
        let w = f64::from(self.west) * GRID;
        (s, w, s + GRID, w + GRID)
    }

    /// The squares a circle touches (the person's area, worked out on the phone): the square it's in and its
    /// neighbours as far as `radius_km` reaches. The circle's centre is never sent; only these squares are.
    pub fn around(lat: f64, lon: f64, radius_km: f64) -> Vec<Square> {
        let dlat = (radius_km / 111.0).max(0.0);
        let dlon = (radius_km / (111.0 * lat.to_radians().cos().abs().max(0.05))).max(0.0);
        let a = Square::containing(lat - dlat, lon - dlon);
        let b = Square::containing(lat + dlat, lon + dlon);
        let mut out = Vec::new();
        for s in a.south..=b.south {
            for w in a.west..=b.west {
                out.push(Square { south: s, west: w });
            }
        }
        out
    }

    /// A short name for caches ("-39_292").
    pub fn key(self) -> String {
        format!("{}_{}", self.south, self.west)
    }

    /// From [`Square::key`].
    pub fn from_key(s: &str) -> Option<Square> {
        let (a, b) = s.split_once('_')?;
        Some(Square {
            south: a.parse().ok()?,
            west: b.parse().ok()?,
        })
    }
}

/// Whether a number sent to an outside source is on the grid (a whole multiple of 0.5°), as the privacy test needs.
pub fn on_grid(v: f64) -> bool {
    let h = v / GRID;
    (h - h.round()).abs() < 1e-9
}

/// Australia's states and territories, as the sources name them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum State {
    /// Queensland.
    Qld,
    /// New South Wales.
    Nsw,
    /// The ACT.
    Act,
    /// Victoria.
    Vic,
    /// Tasmania.
    Tas,
    /// South Australia.
    Sa,
    /// Western Australia.
    Wa,
    /// The Northern Territory.
    Nt,
}

impl State {
    /// Every state and territory.
    pub const ALL: [State; 8] = [
        State::Qld,
        State::Nsw,
        State::Act,
        State::Vic,
        State::Tas,
        State::Sa,
        State::Wa,
        State::Nt,
    ];

    /// Its short code ("QLD").
    pub fn code(self) -> &'static str {
        match self {
            State::Qld => "QLD",
            State::Nsw => "NSW",
            State::Act => "ACT",
            State::Vic => "VIC",
            State::Tas => "TAS",
            State::Sa => "SA",
            State::Wa => "WA",
            State::Nt => "NT",
        }
    }

    /// From a code or name ("qld", "Queensland").
    pub fn parse(s: &str) -> Option<State> {
        let s = s.trim().to_ascii_lowercase();
        Some(match s.as_str() {
            "qld" | "queensland" => State::Qld,
            "nsw" | "new south wales" => State::Nsw,
            "act" | "australian capital territory" => State::Act,
            "vic" | "victoria" => State::Vic,
            "tas" | "tasmania" => State::Tas,
            "sa" | "south australia" => State::Sa,
            "wa" | "western australia" => State::Wa,
            "nt" | "northern territory" => State::Nt,
            _ => return None,
        })
    }

    /// Its time zone (Broken Hill aside, a state keeps one zone).
    pub fn zone(self) -> &'static str {
        match self {
            State::Qld => "Australia/Brisbane",
            State::Nsw => "Australia/Sydney",
            State::Act => "Australia/Sydney",
            State::Vic => "Australia/Melbourne",
            State::Tas => "Australia/Hobart",
            State::Sa => "Australia/Adelaide",
            State::Wa => "Australia/Perth",
            State::Nt => "Australia/Darwin",
        }
    }

    /// A rough guess at which state a point is in (only to pick which state lists to fetch; done on the phone, never
    /// sent). Border towns ask both neighbours.
    pub fn near(lat: f64, lon: f64) -> Vec<State> {
        let mut out = Vec::new();
        let mut add = |s: State| {
            if !out.contains(&s) {
                out.push(s);
            }
        };
        // within about 30 km of a border, both sides
        let m = 0.3;
        if lon < 129.0 + m {
            add(State::Wa);
        }
        if (129.0 - m..=138.0 + m).contains(&lon) && lat > -26.0 - m {
            add(State::Nt);
        }
        if (129.0 - m..=141.0 + m).contains(&lon) && lat <= -26.0 + m {
            add(State::Sa);
        }
        if (lon >= 138.0 - m && lat > -26.0 - m) || (lon >= 141.0 - m && lat > -29.2 - m) {
            add(State::Qld);
        }
        if lon >= 141.0 - m && (-37.6 - m..=-28.1 + m).contains(&lat) {
            add(State::Nsw);
        }
        if (148.7..=149.5).contains(&lon) && (-36.0..=-35.1).contains(&lat) {
            add(State::Act);
        }
        if lon >= 140.9 - m && (-39.3..=-33.8).contains(&lat) {
            add(State::Vic);
        }
        if lat < -39.4 {
            add(State::Tas);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares_are_fixed_whatever_the_point() {
        let a = Square::containing(-19.01, 146.51);
        let b = Square::containing(-19.49, 146.99);
        assert_eq!(a, b, "anywhere in the square sends the same edges");
        let (s, w, n, e) = a.bbox();
        for v in [s, w, n, e] {
            assert!(on_grid(v), "{v} is on the grid");
        }
        assert!(!on_grid(-19.259));
        assert_eq!(Square::from_key(&a.key()), Some(a));
    }

    #[test]
    fn around_covers_the_circle_with_whole_squares() {
        let sq = Square::around(-19.26, 146.82, 20.0);
        assert!(sq.contains(&Square::containing(-19.26, 146.82)));
        assert!(sq.contains(&Square::containing(-19.26, 146.99)));
        assert!(sq.len() <= 9);
        assert_eq!(Square::around(-19.26, 146.82, 0.0).len(), 1);
    }

    #[test]
    fn distances() {
        assert!(km(0.0, 0.0, 0.0, 1.0) > 111.0 && km(0.0, 0.0, 0.0, 1.0) < 111.4);
        assert_eq!(distance_words(0.853), "850 m");
        assert_eq!(distance_words(1.24), "1.2 km");
        assert_eq!(distance_words(23.4), "23 km");
        assert!(metres(-19.0, 146.0, -19.0003, 146.0) < 50.0);
    }

    #[test]
    fn states_near_a_point() {
        assert_eq!(State::near(-19.26, 146.82), vec![State::Qld], "Townsville");
        assert!(State::near(-33.87, 151.21).contains(&State::Nsw), "Sydney");
        assert!(
            State::near(-37.81, 144.96).contains(&State::Vic),
            "Melbourne"
        );
        assert!(State::near(-31.95, 115.86).contains(&State::Wa), "Perth");
        assert!(State::near(-34.93, 138.6).contains(&State::Sa), "Adelaide");
        assert!(State::near(-42.88, 147.33).contains(&State::Tas), "Hobart");
        assert!(State::near(-12.46, 130.84).contains(&State::Nt), "Darwin");
        assert!(
            State::near(-35.28, 149.13).contains(&State::Act),
            "Canberra"
        );
        let tweed = State::near(-28.17, 153.54);
        assert!(
            tweed.contains(&State::Qld) && tweed.contains(&State::Nsw),
            "both sides of the border"
        );
        assert_eq!(State::parse("Queensland"), Some(State::Qld));
    }
}
