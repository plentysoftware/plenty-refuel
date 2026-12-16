//! Price history and Trends (design handover §8.11, §5.12). Only changes are kept (a new row only when a price
//! changes), for `history.phone_months` on the phone. Trends shows what happened: each day's area average with its
//! lowest and highest, the cheapest station each day, and the average by brand today. No advice, no forecasts.
//!
//! ```
//! use refuel::history::History;
//! use refuel::fuel::Fuel;
//! let mut h = History::default();
//! assert!(h.see("qld:1", Fuel::U91, 1969, 1_000));
//! assert!(!h.see("qld:1", Fuel::U91, 1969, 2_000), "the same price isn't kept twice");
//! assert!(h.see("qld:1", Fuel::U91, 1949, 3_000));
//! assert_eq!(h.rows().len(), 2);
//! ```

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::fuel::Fuel;
use crate::money::{div_round, Tenths};
use crate::prices::DAY;

/// One change: from `at`, this station's fuel cost `price`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Change {
    /// The station's id.
    pub station: String,
    /// The fuel.
    pub fuel: Fuel,
    /// Tenths of a cent a litre.
    pub price: Tenths,
    /// From when (ms).
    pub from: i64,
}

/// Every change seen, oldest first per station and fuel.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct History {
    rows: BTreeMap<(String, Fuel), Vec<(i64, Tenths)>>,
}

impl History {
    /// Notes a price seen; true when it's a change (and so kept).
    pub fn see(&mut self, station: &str, fuel: Fuel, price: Tenths, at: i64) -> bool {
        let v = self.rows.entry((station.to_string(), fuel)).or_default();
        if let Some(&(last_at, last)) = v.last() {
            if last == price || at < last_at {
                return false;
            }
        }
        v.push((at, price));
        true
    }

    /// Every change, as rows.
    pub fn rows(&self) -> Vec<Change> {
        self.rows
            .iter()
            .flat_map(|((s, f), v)| {
                v.iter().map(move |(at, p)| Change {
                    station: s.clone(),
                    fuel: *f,
                    price: *p,
                    from: *at,
                })
            })
            .collect()
    }

    /// From rows (a store's table).
    pub fn from_rows(rows: &[Change]) -> History {
        let mut h = History::default();
        let mut sorted = rows.to_vec();
        sorted.sort_by_key(|c| c.from);
        for c in sorted {
            h.see(&c.station, c.fuel, c.price, c.from);
        }
        h
    }

    /// The price in effect at `at`.
    pub fn at(&self, station: &str, fuel: Fuel, at: i64) -> Option<Tenths> {
        let v = self.rows.get(&(station.to_string(), fuel))?;
        v.iter()
            .take_while(|(t, _)| *t <= at)
            .last()
            .map(|(_, p)| *p)
    }

    /// Drops changes older than `keep_from`, keeping the one in effect then (so the price at `keep_from` is known).
    pub fn prune(&mut self, keep_from: i64) {
        for v in self.rows.values_mut() {
            let first_kept = v
                .iter()
                .position(|(t, _)| *t >= keep_from)
                .unwrap_or(v.len());
            if first_kept > 1 {
                v.drain(..first_kept - 1);
            }
        }
    }

    /// The change since this time yesterday (Saved: "Down 3.0 since yesterday"), tenths of a cent (negative: down).
    pub fn since_yesterday(&self, station: &str, fuel: Fuel, now: i64) -> Option<Tenths> {
        Some(self.at(station, fuel, now)? - self.at(station, fuel, now - DAY)?)
    }

    /// One day's prices in force across the stations given: (average, lowest, highest, cheapest station), over the
    /// prices in effect at the day's end (`day_end` ms).
    pub fn day(&self, stations: &[String], fuel: Fuel, day_end: i64) -> Option<DayStats> {
        let seen: Vec<(String, Tenths)> = stations
            .iter()
            .filter_map(|s| Some((s.clone(), self.at(s, fuel, day_end)?)))
            .collect();
        let n = i64::try_from(seen.len()).ok()?;
        if n == 0 {
            return None;
        }
        let sum: i64 = seen.iter().map(|(_, p)| p).sum();
        let (cheap, low) = seen.iter().min_by_key(|(_, p)| *p)?.clone();
        let high = seen.iter().map(|(_, p)| *p).max()?;
        Some(DayStats {
            average: div_round(sum, n),
            low,
            high,
            cheapest: cheap,
        })
    }
}

/// A day in Trends.
#[derive(Debug, Clone, PartialEq)]
pub struct DayStats {
    /// The area's average.
    pub average: Tenths,
    /// The lowest.
    pub low: Tenths,
    /// The highest.
    pub high: Tenths,
    /// The cheapest station's id.
    pub cheapest: String,
}

/// The average by brand (Trends' list), cheapest first: (brand, average, how many stations).
pub fn by_brand(prices: &[(String, Tenths)]) -> Vec<(String, Tenths, usize)> {
    let mut m: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    for (b, p) in prices {
        let e = m.entry(b.clone()).or_default();
        e.0 += p;
        e.1 += 1;
    }
    let mut v: Vec<(String, Tenths, usize)> = m
        .into_iter()
        .map(|(b, (s, n))| (b, div_round(s, n), usize::try_from(n).unwrap_or(0)))
        .collect();
    v.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    v
}

/// "Down 3.0 since yesterday" / "Same as yesterday" / "Up 2.0 since yesterday".
pub fn change_words(d: Tenths) -> String {
    use crate::words::{fill, w};
    match d {
        0 => w("rf_same_as_yesterday"),
        d if d < 0 => fill("rf_down_since", &[&crate::money::price(-d)]),
        d => fill("rf_up_since", &[&crate::money::price(d)]),
    }
}

/// How many months the phone keeps (`history.phone_months`: "1", "3", "12", "forever"); none: until deleted.
pub fn keep_months(setting: &str) -> Option<i64> {
    match setting {
        "forever" => None,
        s => Some(s.parse().unwrap_or(3)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_changes_are_kept_and_pruning_keeps_the_price_then() {
        let mut h = History::default();
        h.see("a", Fuel::U91, 1999, 0);
        h.see("a", Fuel::U91, 1999, DAY / 2);
        h.see("a", Fuel::U91, 1969, DAY);
        h.see("a", Fuel::U91, 1949, 2 * DAY);
        assert_eq!(h.rows().len(), 3);
        assert_eq!(h.at("a", Fuel::U91, DAY + 5), Some(1969));
        assert_eq!(h.at("a", Fuel::U91, -1), None);
        assert_eq!(h.since_yesterday("a", Fuel::U91, 2 * DAY + 1), Some(-20));
        assert_eq!(change_words(-30), "Down 3.0 since yesterday");
        assert_eq!(change_words(0), "Same as yesterday");
        assert_eq!(change_words(20), "Up 2.0 since yesterday");
        h.prune(DAY + DAY / 2);
        assert_eq!(h.rows().len(), 2, "the change in effect at the cut stays");
        assert_eq!(h.at("a", Fuel::U91, DAY + DAY / 2), Some(1969));
        assert_eq!(History::from_rows(&h.rows()), h);
    }

    #[test]
    fn a_days_numbers_and_brands() {
        let mut h = History::default();
        h.see("a", Fuel::U91, 1999, 0);
        h.see("b", Fuel::U91, 1929, 0);
        h.see("c", Fuel::U91, 1960, 0);
        let s = h
            .day(
                &["a".into(), "b".into(), "c".into(), "none".into()],
                Fuel::U91,
                DAY,
            )
            .unwrap();
        assert_eq!(
            s,
            DayStats {
                average: 1963,
                low: 1929,
                high: 1999,
                cheapest: "b".into()
            }
        );
        assert_eq!(h.day(&[], Fuel::U91, DAY), None);
        let b = by_brand(&[
            ("Puma".into(), 1969),
            ("BP".into(), 1999),
            ("Puma".into(), 1949),
        ]);
        assert_eq!(b, vec![("Puma".into(), 1959, 2), ("BP".into(), 1999, 1)]);
        assert_eq!(keep_months("forever"), None);
        assert_eq!(keep_months("12"), Some(12));
    }
}
