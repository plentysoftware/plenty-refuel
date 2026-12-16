//! Money and units (design handover §8.1). Fuel prices are **tenths of a cent a litre** (196.9c = 1969), charging
//! prices tenths of a cent a kWh, totals **whole cents**, rounded half up. Amounts of fuel or energy are kept in
//! **thousandths** (millilitres, watt-hours). Never floating point for money.
//!
//! ```
//! use refuel::money::{cost_cents, dollars, price};
//! assert_eq!(price(1969), "196.9");
//! assert_eq!(cost_cents(1969, 50_000), 9845, "196.9c a litre × 50 L");
//! assert_eq!(dollars(9845), "$98.45");
//! ```

/// A price in tenths of a cent (a litre, or a kWh).
pub type Tenths = i64;
/// Money in whole cents.
pub type Cents = i64;
/// An amount in thousandths of a litre (or of a kWh).
pub type Milli = i64;

/// `a / b`, rounded half up (away from zero for negatives), and 0 when `b` is 0.
pub fn div_round(a: i64, b: i64) -> i64 {
    if b == 0 {
        return 0;
    }
    let (a, b) = if b < 0 { (-a, -b) } else { (a, b) };
    if a >= 0 {
        (a + b / 2) / b
    } else {
        -((-a + b / 2) / b)
    }
}

/// What `amount` (thousandths) costs at `price` (tenths of a cent a unit), in whole cents.
pub fn cost_cents(price: Tenths, amount: Milli) -> Cents {
    div_round(price.saturating_mul(amount), 10_000)
}

/// A whole number of litres (or kWh) as thousandths.
pub fn whole(units: i64) -> Milli {
    units.saturating_mul(1000)
}

/// A decimal amount (from a person's typing or a source) as thousandths, rounded.
pub fn milli(units: f64) -> Milli {
    if units.is_finite() {
        (units * 1000.0).round() as i64
    } else {
        0
    }
}

/// A price as shown in lists: "196.9" (tenths always shown).
pub fn price(p: Tenths) -> String {
    let sign = if p < 0 { "−" } else { "" };
    let p = p.abs();
    format!("{sign}{}.{}", p / 10, p % 10)
}

/// A charging price in words: "61c/kWh" (whole cents when it's whole, else one decimal: "61.5c/kWh").
pub fn per_kwh(p: Tenths) -> String {
    format!("{}c/kWh", cents_word(p))
}

/// A difference in cents a litre, as in "4c cheaper" ("4", "4.5").
pub fn cents_word(p: Tenths) -> String {
    let p = p.abs();
    if p % 10 == 0 {
        format!("{}", p / 10)
    } else {
        format!("{}.{}", p / 10, p % 10)
    }
}

/// Money: "$98.20", "−$1.70" (no thousands marks; [`dollars_marked`] adds them when Format says so).
pub fn dollars(c: Cents) -> String {
    let sign = if c < 0 { "−" } else { "" };
    let c = c.abs();
    format!("{sign}${}.{:02}", c / 100, c % 100)
}

/// Money with thousands marks: "$1,234.00" (family answer 50: the person's pick in Format).
pub fn dollars_marked(c: Cents) -> String {
    let sign = if c < 0 { "−" } else { "" };
    let c = c.abs();
    let whole = (c / 100).to_string();
    let mut out = String::new();
    for (i, ch) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    format!("{sign}${out}.{:02}", c % 100)
}

/// An amount in thousandths as shown: "41.2" (one decimal, trailing ".0" kept off: "50").
pub fn amount(m: Milli) -> String {
    let tenths = div_round(m, 100);
    if tenths % 10 == 0 {
        format!("{}", tenths / 10)
    } else {
        format!("{}.{}", tenths / 10, (tenths % 10).abs())
    }
}

/// A price typed or read as cents with a decimal ("196.9", "196.95" rounds to 197.0, "61") into tenths.
pub fn parse_price(s: &str) -> Option<Tenths> {
    let s = s.trim().trim_end_matches('c');
    let v: f64 = s.parse().ok()?;
    if !v.is_finite() || v < 0.0 || v > 100_000.0 {
        return None;
    }
    Some((v * 10.0).round() as i64)
}

/// Money typed as dollars ("98.20", "$98.2") into cents.
pub fn parse_dollars(s: &str) -> Option<Cents> {
    let s = s.trim().trim_start_matches('$').replace(',', "");
    let v: f64 = s.parse().ok()?;
    if !v.is_finite() || v < 0.0 || v > 10_000_000.0 {
        return None;
    }
    Some((v * 100.0).round() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounding_is_half_up() {
        assert_eq!(div_round(15, 10), 2);
        assert_eq!(div_round(14, 10), 1);
        assert_eq!(div_round(-15, 10), -2);
        assert_eq!(div_round(5, 0), 0);
        // 46.2 kWh at 61c: 2818.2c → $28.18
        assert_eq!(cost_cents(610, 46_200), 2818);
        // 41.2 L at 192.9: 7947.48c → $79.47
        assert_eq!(cost_cents(1929, 41_200), 7947);
        assert_eq!(cost_cents(1925, 2), 0);
    }

    #[test]
    fn shown_as_people_read_them() {
        assert_eq!(price(1969), "196.9");
        assert_eq!(price(2000), "200.0");
        assert_eq!(per_kwh(610), "61c/kWh");
        assert_eq!(per_kwh(615), "61.5c/kWh");
        assert_eq!(dollars(9820), "$98.20");
        assert_eq!(dollars(-170), "−$1.70");
        assert_eq!(dollars_marked(123_400), "$1,234.00");
        assert_eq!(dollars_marked(12_345_678), "$123,456.78");
        assert_eq!(amount(41_200), "41.2");
        assert_eq!(amount(50_000), "50");
        assert_eq!(cents_word(40), "4");
    }

    #[test]
    fn typing_reads_back() {
        assert_eq!(parse_price("196.9"), Some(1969));
        assert_eq!(parse_price("61c"), Some(610));
        assert_eq!(parse_price("-1"), None);
        assert_eq!(parse_price("abc"), None);
        assert_eq!(parse_dollars("$98.20"), Some(9820));
        assert_eq!(parse_dollars("1,234.5"), Some(123_450));
        assert_eq!(milli(41.2), 41_200);
        assert_eq!(milli(f64::NAN), 0);
    }
}
