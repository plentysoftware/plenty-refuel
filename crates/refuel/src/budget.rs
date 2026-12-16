//! The NSW call budget (design handover §8.10): the NSW Fuel API's free tier allows **2,500 calls a month** a key.
//! Refuel counts every call per key per calendar month (Sydney time, as the API's month), aims to stay under
//! **2,400**, and spaces refreshes so the month's calls last; when it has to slow down it says so on Settings ›
//! Fuel data ("NSW: slowed to save this month's calls"). With Plenty Connect the server holds the key and phones
//! never call NSW. The counting and spacing are Plenty Core's ([`plenty_sync::budget`]); this is NSW's part.
//!
//! ```
//! use refuel::budget::{month_of, NSW_LIMIT};
//! let (month, _left) = month_of(1_767_189_600_000); // 1 January 2026, 1 am in Sydney
//! assert_eq!(month, "2026-01");
//! assert_eq!(NSW_LIMIT, 2500);
//! ```

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::Timestamp;
pub use plenty_sync::budget::{key_id, CallBudget, Spacing};

use crate::words::{fill, w};

/// The NSW Fuel API's free calls a month.
pub const NSW_LIMIT: u32 = 2500;
/// What Refuel stays under.
pub const NSW_TARGET: u32 = 2400;
/// The quickest refresh while Refuel is open (§8.10): every 5 minutes.
pub const OPEN_MIN_MS: i64 = 5 * 60_000;
/// An access token lasts 12 hours; asking for one is a call too.
pub const TOKEN_MS: i64 = 12 * 60 * 60_000;

/// A new NSW budget.
pub fn nsw() -> CallBudget {
    CallBudget::new(NSW_LIMIT, NSW_TARGET)
}

/// The NSW budget as kept in the app's file.
pub fn nsw_read(json: &str) -> CallBudget {
    CallBudget::read(json, NSW_LIMIT, NSW_TARGET)
}

/// The month a moment falls in, in Sydney ("2026-12"), and the ms left in that month.
pub fn month_of(now_ms: i64) -> (String, i64) {
    let tz = TimeZone::get("Australia/Sydney").unwrap_or(TimeZone::UTC);
    let Ok(ts) = Timestamp::from_millisecond(now_ms) else {
        return (String::new(), 0);
    };
    let z = ts.to_zoned(tz.clone());
    let d = z.date();
    let month = format!("{:04}-{:02}", d.year(), d.month());
    let next = if d.month() == 12 {
        Date::new(d.year() + 1, 1, 1)
    } else {
        Date::new(d.year(), d.month() + 1, 1)
    };
    let left = next
        .ok()
        .and_then(|n| n.to_zoned(tz).ok())
        .map(|n| n.timestamp().as_millisecond() - now_ms)
        .unwrap_or(0);
    (month, left)
}

/// Calls each refresh costs: the "new prices since" call, plus a share of the token's (one every 12 hours).
pub fn per_refresh() -> u32 {
    1
}

/// How far apart NSW refreshes should be for this key now, given the refresh the person chose.
pub fn nsw_spacing(b: &CallBudget, key_id: &str, now_ms: i64, wanted_ms: i64) -> Spacing {
    let (month, left) = month_of(now_ms);
    // a token every 12 hours for the rest of the month comes off what's left first
    let tokens = u32::try_from(left / TOKEN_MS + 1).unwrap_or(u32::MAX);
    let mut spare = b.clone();
    spare.spend(key_id, &month, tokens);
    spare.spacing(
        key_id,
        &month,
        left,
        wanted_ms.max(OPEN_MIN_MS),
        per_refresh(),
    )
}

/// The line on Settings › Fuel data for NSW: none when all's well, "NSW: slowed to save this month's calls", or
/// "NSW: this month's calls are used up. Prices come back on 1 January".
pub fn nsw_words(s: &Spacing, b: &CallBudget, key_id: &str, now_ms: i64) -> Option<String> {
    let (month, _) = month_of(now_ms);
    if s.stopped {
        let next = next_month_words(&month);
        return Some(fill("rf_nsw_used_up", &[&next]));
    }
    if s.slowed {
        return Some(w("rf_nsw_slowed"));
    }
    let used = b.used(key_id, &month);
    if used > NSW_TARGET * 3 / 4 {
        return Some(fill(
            "rf_nsw_calls",
            &[&used.to_string(), &NSW_LIMIT.to_string()],
        ));
    }
    None
}

fn next_month_words(month: &str) -> String {
    let (y, m) = month.split_once('-').unwrap_or(("", ""));
    let (y, m): (i32, i32) = (y.parse().unwrap_or(0), m.parse().unwrap_or(0));
    let m2 = if m >= 12 { 1 } else { m + 1 };
    let _ = y;
    let names = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let name = usize::try_from(m2 - 1)
        .ok()
        .and_then(|i| names.get(i))
        .copied()
        .unwrap_or("");
    format!("1 {name}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: i64 = 60_000;
    // 16 December 2026, noon in Sydney (AEDT, UTC+11)
    const DEC16: i64 = 1_797_382_800_000;

    #[test]
    fn the_month_runs_on_sydney_time() {
        let (m, left) = month_of(DEC16);
        assert_eq!(m, "2026-12");
        // 15 days and 12 hours to 1 January, midnight in Sydney
        assert_eq!(left, (15 * 24 + 12) * 60 * MIN);
        // 31 December, 2 pm UTC is already 1 January in Sydney
        assert_eq!(month_of(1_798_725_600_000).0, "2027-01");
    }

    #[test]
    fn every_30_minutes_fits_and_every_15_slows() {
        let b = nsw();
        let id = key_id("made-up-key");
        // from the start of a month: 30 min is 1,488 refreshes plus 62 tokens, well under 2,400
        let start = 1_796_043_600_000; // 1 December 2026, midnight in Sydney
        let s = nsw_spacing(&b, &id, start, 30 * MIN);
        assert!(!s.slowed && s.every_ms == 30 * MIN);
        assert_eq!(nsw_words(&s, &b, &id, start), None);
        // every 15 minutes is 2,976: slowed
        let s = nsw_spacing(&b, &id, start, 15 * MIN);
        assert!(s.slowed && s.every_ms > 15 * MIN);
        assert_eq!(
            nsw_words(&s, &b, &id, start).unwrap(),
            "NSW: slowed to save this month's calls"
        );
        // never quicker than every 5 minutes, even with calls to spare
        assert_eq!(
            nsw_spacing(&b, &id, DEC16 + 15 * 24 * 60 * MIN, MIN).every_ms,
            5 * MIN
        );
    }

    #[test]
    fn used_up_says_when_it_comes_back() {
        let mut b = nsw();
        let id = key_id("made-up-key");
        b.spend(&id, "2026-12", 2390);
        let s = nsw_spacing(&b, &id, DEC16, 30 * MIN);
        assert!(s.stopped);
        assert_eq!(
            nsw_words(&s, &b, &id, DEC16).unwrap(),
            "NSW: this month's calls are used up. Prices come back on 1 January."
        );
        let mut c = nsw();
        c.spend(&id, "2026-12", 1900);
        let late = DEC16 + 14 * 24 * 60 * MIN;
        let s = nsw_spacing(&c, &id, late, 60 * MIN);
        assert!(!s.stopped);
        assert_eq!(
            nsw_words(&s, &c, &id, late).unwrap(),
            "NSW: 1900 of this month's 2500 calls used."
        );
    }
}
