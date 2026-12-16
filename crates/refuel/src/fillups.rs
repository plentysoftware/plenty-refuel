//! Fill-ups maths (design handover §8.5, §5.13): L/100 km from two **Filled the tank** fill-ups (litres of the later
//! fill ÷ km between them × 100), kWh/100 km the same for charges to full, cost per km over a period, and "This
//! month" in the person's time zone.
//!
//! ```
//! use refuel::fillups::per_100;
//! // 590 km on 36.0 L
//! assert_eq!(per_100(36_000, 590), Some(6.1));
//! ```

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::Zoned;

use crate::model::{FillType, Fillup};
use crate::money::{div_round, Cents, Milli};

/// Litres (or kWh) per 100 km, one decimal: `amount` thousandths over `km`.
pub fn per_100(amount: Milli, km: i64) -> Option<f64> {
    if km <= 0 || amount <= 0 {
        return None;
    }
    // tenths of a L/100 km, rounded half up
    let tenths = div_round(amount.saturating_mul(100), km.saturating_mul(100));
    Some(tenths as f64 / 10.0)
}

/// When a fill-up was, read from its `at` (an RFC 9557 time with its zone, or with only an offset).
pub fn when(f: &Fillup) -> Option<Zoned> {
    if let Ok(z) = f.at.parse::<Zoned>() {
        return Some(z);
    }
    f.at.parse::<jiff::Timestamp>()
        .ok()
        .map(|t| t.to_zoned(TimeZone::UTC))
}

/// A car's fill-ups of one type, oldest first (by time, then odometer).
pub fn in_order(all: &[Fillup], car: &str, kind: FillType) -> Vec<Fillup> {
    let mut v: Vec<Fillup> = all
        .iter()
        .filter(|f| f.car == car && f.kind == kind)
        .cloned()
        .collect();
    v.sort_by(|a, b| {
        let ta = when(a).map(|z| z.timestamp());
        let tb = when(b).map(|z| z.timestamp());
        ta.cmp(&tb).then(a.odometer_km.cmp(&b.odometer_km))
    });
    v
}

/// The consumption between full fills (§8.5): for each **Filled the tank** fill after an earlier full one, the
/// litres put in since (every fill after the earlier full one, up to and including this one) over the km between.
/// Returns (the fill's id, km since the last full fill, the figure).
pub fn consumption(ordered: &[Fillup]) -> Vec<(String, i64, f64)> {
    let mut out = Vec::new();
    let mut last_full: Option<(i64, usize)> = None;
    for (i, f) in ordered.iter().enumerate() {
        if !f.filled {
            continue;
        }
        let Some(odo) = f.odometer_km else {
            continue;
        };
        if let Some((prev_odo, prev_i)) = last_full {
            let km = odo - prev_odo;
            let amount: Milli = ordered
                .get(prev_i + 1..=i)
                .unwrap_or(&[])
                .iter()
                .map(|x| x.amount)
                .sum();
            if let Some(v) = per_100(amount, km) {
                out.push((f.id.clone(), km, v));
            }
        }
        last_full = Some((odo, i));
    }
    out
}

/// The car's average: total litres over total km across every full-to-full span (none until two full fills).
pub fn average(ordered: &[Fillup]) -> Option<f64> {
    let mut first: Option<(i64, usize)> = None;
    let mut last: Option<(i64, usize)> = None;
    for (i, f) in ordered.iter().enumerate() {
        if let (true, Some(o)) = (f.filled, f.odometer_km) {
            if first.is_none() {
                first = Some((o, i));
            }
            last = Some((o, i));
        }
    }
    let ((o1, i1), (o2, i2)) = (first?, last?);
    if i2 <= i1 {
        return None;
    }
    let amount: Milli = ordered.get(i1 + 1..=i2)?.iter().map(|x| x.amount).sum();
    per_100(amount, o2 - o1)
}

/// Cost per km over the fill-ups given (§8.5): all money ÷ km driven (highest odometer − lowest), in tenths of a
/// cent a km.
pub fn cost_per_km(fills: &[Fillup]) -> Option<i64> {
    let odos: Vec<i64> = fills.iter().filter_map(|f| f.odometer_km).collect();
    let km = odos.iter().max()? - odos.iter().min()?;
    if km <= 0 {
        return None;
    }
    let money: Cents = fills.iter().map(|f| f.total).sum();
    Some(div_round(money.saturating_mul(10), km))
}

/// The fill-ups in the calendar month of `today` (in the person's zone) (§8.5 "This month").
pub fn this_month(fills: &[Fillup], today: Date, tz: &TimeZone) -> Vec<Fillup> {
    fills
        .iter()
        .filter(|f| {
            when(f).is_some_and(|z| {
                let d = z.with_time_zone(tz.clone()).date();
                d.year() == today.year() && d.month() == today.month()
            })
        })
        .cloned()
        .collect()
}

/// Money spent, cents.
pub fn spent(fills: &[Fillup]) -> Cents {
    fills.iter().map(|f| f.total).sum()
}

/// The total worked out from amount and price (§5.14: "Worked out for you; change it if the pump said otherwise").
pub fn worked_out(amount: Milli, price: crate::money::Tenths) -> Cents {
    crate::money::cost_cents(price, amount)
}

const DAY_MS: i64 = 24 * 60 * 60_000;

/// How long a person usually goes between fill-ups (ms): the average of the last six gaps, kept between 3 and 30
/// days; a week until there are two fill-ups.
pub fn usual_gap(all: &[Fillup]) -> i64 {
    let mut at: Vec<i64> = all
        .iter()
        .filter_map(|f| when(f).map(|z| z.timestamp().as_millisecond()))
        .collect();
    at.sort_unstable();
    let gaps: Vec<i64> = at
        .windows(2)
        .filter_map(|w| Some(w.get(1)? - w.first()?))
        .filter(|g| *g > 0)
        .collect();
    let last: Vec<i64> = gaps.iter().rev().take(6).copied().collect();
    if last.is_empty() {
        return 7 * DAY_MS;
    }
    (last.iter().sum::<i64>() / last.len() as i64).clamp(3 * DAY_MS, 30 * DAY_MS)
}

/// Remind me to log a fill-up (Settings › Fill-ups, §7.3): due once the usual gap has passed since the last fill-up
/// and since the last reminder (`said`, ms; 0 for never). Nothing before the first fill-up.
pub fn remind_due(all: &[Fillup], said: i64, now: i64) -> bool {
    let Some(last) = all
        .iter()
        .filter_map(|f| when(f).map(|z| z.timestamp().as_millisecond()))
        .max()
    else {
        return false;
    };
    now - last.max(said) >= usual_gap(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(id: &str, at: &str, l: i64, odo: i64, filled: bool, total: Cents) -> Fillup {
        Fillup {
            id: id.into(),
            car: "c1".into(),
            at: at.into(),
            amount: l,
            price: 1929,
            total,
            odometer_km: Some(odo),
            filled,
            ..Fillup::default()
        }
    }

    fn sample() -> Vec<Fillup> {
        vec![
            f(
                "b",
                "2026-12-09T07:40:00+10:00[Australia/Brisbane]",
                41_200,
                45_800,
                true,
                7947,
            ),
            f(
                "a",
                "2026-11-30T18:00:00+10:00[Australia/Brisbane]",
                30_000,
                45_210,
                true,
                5800,
            ),
            f(
                "c",
                "2026-12-12T08:00:00+10:00[Australia/Brisbane]",
                10_000,
                45_950,
                false,
                1950,
            ),
            f(
                "d",
                "2026-12-15T08:00:00+10:00[Australia/Brisbane]",
                26_000,
                46_400,
                true,
                5100,
            ),
        ]
    }

    #[test]
    fn litres_per_100_km_between_full_fills() {
        let o = in_order(&sample(), "c1", FillType::Fuel);
        assert_eq!(
            o.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
            ["a", "b", "c", "d"]
        );
        let c = consumption(&o);
        // 41.2 L over 590 km; then (10 + 26) L over 600 km, the part fill counted
        assert_eq!(c, vec![("b".into(), 590, 7.0), ("d".into(), 600, 6.0)]);
        // (41.2 + 10 + 26) L over 1190 km
        assert_eq!(average(&o), Some(6.5));
        assert_eq!(average(&o[..1]), None, "one full fill isn't enough");
        assert_eq!(per_100(36_000, 590), Some(6.1));
        assert_eq!(per_100(1, 0), None);
    }

    #[test]
    fn cost_per_km_and_this_month() {
        let all = sample();
        // $207.97 over 1190 km = 17.5c a km
        assert_eq!(cost_per_km(&all), Some(175));
        let tz = TimeZone::get("Australia/Brisbane").unwrap();
        let dec = this_month(&all, Date::new(2026, 12, 16).unwrap(), &tz);
        assert_eq!(dec.len(), 3);
        assert_eq!(spent(&dec), 7947 + 1950 + 5100);
        assert_eq!(worked_out(41_200, 1929), 7947);
    }

    #[test]
    fn a_month_edge_follows_the_persons_zone() {
        // 11:30 pm on 30 November in Perth is 1:30 am on 1 December in Brisbane
        let fills = vec![f(
            "x",
            "2026-11-30T23:30:00+08:00[Australia/Perth]",
            1000,
            1,
            false,
            100,
        )];
        let perth = TimeZone::get("Australia/Perth").unwrap();
        let bris = TimeZone::get("Australia/Brisbane").unwrap();
        let dec = Date::new(2026, 12, 1).unwrap();
        assert!(this_month(&fills, dec, &perth).is_empty());
        assert_eq!(this_month(&fills, dec, &bris).len(), 1);
    }

    #[test]
    fn a_reminder_comes_after_the_usual_gap_once() {
        let all = sample();
        let gap = usual_gap(&all);
        assert!((3 * DAY_MS..=30 * DAY_MS).contains(&gap));
        let last = all
            .iter()
            .filter_map(|f| when(f).map(|z| z.timestamp().as_millisecond()))
            .max()
            .unwrap();
        assert!(!remind_due(&all, 0, last + gap - 1));
        assert!(remind_due(&all, 0, last + gap));
        assert!(!remind_due(&all, last + gap, last + gap + 1), "said once");
        assert!(
            remind_due(&all, last + gap, last + 2 * gap),
            "again a gap later"
        );
        assert!(!remind_due(&[], 0, last), "nothing before the first");
        assert_eq!(usual_gap(&all[..1]), 7 * DAY_MS);
    }
}
