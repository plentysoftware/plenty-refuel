//! Price alerts and quiet hours (design handover §8.12). One notification per alert per drop: an alert fires when
//! the price goes under its threshold (or a saved station drops by its amount), then not again until the price has
//! risen back over the threshold and dropped again. Quiet hours hold notifications until they end.
//!
//! ```
//! use refuel::alerts::{in_quiet, Quiet};
//! let q = Quiet { from: 22 * 60, to: 6 * 60 };
//! assert!(in_quiet(&q, 23 * 60) && in_quiet(&q, 5 * 60) && !in_quiet(&q, 12 * 60));
//! ```

use crate::model::{Alert, AlertKind};
use crate::money::Tenths;

/// Quiet hours, minutes after midnight (from 10 pm to 6 am: 1320 to 360).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quiet {
    /// Starts.
    pub from: u32,
    /// Ends.
    pub to: u32,
}

impl Quiet {
    /// From the setting ("22:00-06:00"; "off" or anything unreadable: none).
    pub fn parse(s: &str) -> Option<Quiet> {
        let (a, b) = s.split_once('-')?;
        let m = |t: &str| -> Option<u32> {
            let (h, m) = t.trim().split_once(':')?;
            let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
            (h < 24 && m < 60).then_some(h * 60 + m)
        };
        Some(Quiet {
            from: m(a)?,
            to: m(b)?,
        })
    }
}

/// Whether a time of day (minutes after midnight, the phone's zone) is in quiet hours.
pub fn in_quiet(q: &Quiet, minute: u32) -> bool {
    if q.from == q.to {
        false
    } else if q.from < q.to {
        minute >= q.from && minute < q.to
    } else {
        minute >= q.from || minute < q.to
    }
}

/// What an alert sees now.
#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    /// The lowest price in its area (or the station's price), tenths of a cent.
    pub price: Tenths,
    /// For a station drop: the price it's measured from (the price when the alert was armed).
    pub from: Option<Tenths>,
    /// Where (the station's name).
    pub place: String,
}

/// What to do with an alert after a check.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Say so now (or after quiet hours): the notification's words.
    Fire(String),
    /// It's armed again (the price went back over).
    Rearm,
    /// Nothing changes.
    Nothing,
}

/// Checks one alert (§8.12). `fired` is whether it fired since it was last armed (its `last_fired` is set).
pub fn check(a: &Alert, seen: &Seen) -> Outcome {
    let fired = a.last_fired.is_some();
    let under = match a.kind {
        AlertKind::AreaUnder | AlertKind::ChargingUnder => seen.price < a.threshold,
        AlertKind::StationDrop => seen.from.is_some_and(|f| f - seen.price >= a.threshold),
    };
    match (under, fired) {
        (true, false) => {
            let what = match (a.fuel, a.plug) {
                (Some(f), _) => f.name().to_string(),
                (None, Some(p)) => p.name().to_string(),
                _ => crate::words::w("rf_charging"),
            };
            let words = match a.kind {
                AlertKind::StationDrop => crate::words::fill(
                    "rf_alert_drop",
                    &[
                        &seen.place,
                        &what,
                        &crate::money::cents_word(seen.from.unwrap_or(0) - seen.price),
                        &crate::money::price(seen.price),
                    ],
                ),
                _ => crate::words::fill(
                    "rf_alert_under",
                    &[&what, &crate::money::price(seen.price), &seen.place],
                ),
            };
            Outcome::Fire(words)
        }
        (false, true) => Outcome::Rearm,
        _ => Outcome::Nothing,
    }
}

/// The alert's name, filled in by itself ("U91 under 189.9 near Home").
pub fn name(a: &Alert, place: &str) -> String {
    let what = a
        .fuel
        .map(|f| f.name().to_string())
        .or(a.plug.map(|p| p.name().to_string()))
        .unwrap_or_else(|| crate::words::w("rf_charging"));
    match a.kind {
        AlertKind::StationDrop => crate::words::fill(
            "rf_alert_name_drop",
            &[place, &crate::money::cents_word(a.threshold)],
        ),
        _ => crate::words::fill(
            "rf_alert_name_under",
            &[&what, &crate::money::price(a.threshold), place],
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fuel::Fuel;

    fn area() -> Alert {
        Alert {
            kind: AlertKind::AreaUnder,
            fuel: Some(Fuel::U91),
            threshold: 1900,
            place: "home".into(),
            ..Alert::default()
        }
    }

    fn seen(p: Tenths) -> Seen {
        Seen {
            price: p,
            from: None,
            place: "United Condon".into(),
        }
    }

    #[test]
    fn fires_once_per_drop_and_rearms() {
        let mut a = area();
        assert_eq!(check(&a, &seen(1919)), Outcome::Nothing);
        assert_eq!(
            check(&a, &seen(1889)),
            Outcome::Fire("U91 is 188.9 at United Condon.".into())
        );
        a.last_fired = Some(1);
        assert_eq!(
            check(&a, &seen(1879)),
            Outcome::Nothing,
            "not again while it stays under"
        );
        assert_eq!(check(&a, &seen(1909)), Outcome::Rearm);
        a.last_fired = None;
        assert!(
            matches!(check(&a, &seen(1899)), Outcome::Fire(_)),
            "a second drop fires again"
        );
        assert_eq!(name(&a, "Home"), "U91 under 190.0 near Home");
    }

    #[test]
    fn station_drops() {
        let a = Alert {
            kind: AlertKind::StationDrop,
            fuel: Some(Fuel::U91),
            threshold: 50,
            ..Alert::default()
        };
        let s = |p| Seen {
            price: p,
            from: Some(1999),
            place: "United Condon".into(),
        };
        assert_eq!(check(&a, &s(1959)), Outcome::Nothing);
        assert_eq!(
            check(&a, &s(1949)),
            Outcome::Fire("United Condon's U91 dropped 5c to 194.9.".into())
        );
        assert_eq!(name(&a, "United Condon"), "United Condon drops 5c");
    }

    #[test]
    fn quiet_hours() {
        let q = Quiet::parse("22:00-06:00").unwrap();
        assert_eq!(
            q,
            Quiet {
                from: 1320,
                to: 360
            }
        );
        assert!(in_quiet(&q, 1320) && !in_quiet(&q, 360));
        let day = Quiet::parse("13:00-14:00").unwrap();
        assert!(in_quiet(&day, 13 * 60 + 30) && !in_quiet(&day, 12 * 60));
        assert_eq!(Quiet::parse("off"), None);
        assert_eq!(Quiet::parse("25:00-06:00"), None);
    }
}
