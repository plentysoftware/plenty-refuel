//! Fill-ups as CSV both ways, and Refuel's own export file (design handover §9.6).
//!
//! - **CSV columns:** date, car, type, place, amount, unit, price, total, odometer, filled. Out: every cell through
//!   the formula guard (Plenty Core's, handed in, so a spreadsheet never runs a cell). In: each value checked, never
//!   a crash; rows already there are left out, and the result says what it did ("Added 24 fill-ups").
//! - **The export file:** `PLENTYREFUEL1:` then JSON of the parts chosen (cars, saved, discounts, alerts, fill-ups,
//!   settings). Locking it with a password is Plenty Core's, around these bytes.
//!
//! ```
//! use refuel::export::{read_file, write_file};
//! let f = write_file(&[("cars", serde_json::json!([{"kind":"car","name":"Ute"}]))]);
//! assert!(f.starts_with("PLENTYREFUEL1:"));
//! assert_eq!(read_file(&f).unwrap()["cars"][0]["name"], "Ute");
//! ```

use serde_json::{Map, Value};

use crate::model::{Car, FillType, Fillup};
use crate::money::{amount, cost_cents, dollars, milli, parse_dollars, parse_price, price};

/// The CSV's header.
pub const COLUMNS: [&str; 10] = [
    "date", "car", "type", "place", "amount", "unit", "price", "total", "odometer", "filled",
];

/// The export file's tag.
pub const TAG: &str = "PLENTYREFUEL1:";

/// The CSV's rows (header first), each cell plain: the caller writes them through Plenty Core's formula guard.
pub fn rows(fills: &[Fillup], cars: &[Car]) -> Vec<Vec<String>> {
    let mut out = vec![COLUMNS.iter().map(|s| s.to_string()).collect()];
    for f in fills {
        let car = cars
            .iter()
            .find(|c| c.id == f.car)
            .map(|c| c.name.clone())
            .unwrap_or_default();
        let (kind, unit) = match f.kind {
            FillType::Fuel => ("fuel", "L"),
            FillType::Charge => ("charge", "kWh"),
        };
        out.push(vec![
            f.at.clone(),
            car,
            kind.into(),
            f.place_name.clone(),
            amount(f.amount),
            unit.into(),
            price(f.price),
            dollars(f.total).trim_start_matches('$').to_string(),
            f.odometer_km.map(|o| o.to_string()).unwrap_or_default(),
            if f.filled { "yes".into() } else { "no".into() },
        ]);
    }
    out
}

/// What an import found.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Import {
    /// New fill-ups (car ids filled from names; unknown cars keep the name in `car` with a `?` in front).
    pub added: Vec<Fillup>,
    /// Rows already there.
    pub skipped: usize,
    /// Rows that couldn't be read (row numbers, from 2).
    pub bad: Vec<usize>,
}

/// Reads a fill-ups CSV. Columns are found by name, so any order works; a guarded cell (`'=…`) is read back.
pub fn read_csv(text: &str, cars: &[Car], have: &[Fillup]) -> Import {
    let mut r = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(text.as_bytes());
    let Ok(head) = r.headers().cloned() else {
        return Import::default();
    };
    let col = |name: &str| {
        head.iter()
            .position(|h| h.trim().eq_ignore_ascii_case(name))
    };
    let idx: Vec<Option<usize>> = COLUMNS.iter().map(|c| col(c)).collect();
    let mut out = Import::default();
    for (n, rec) in r.records().enumerate() {
        let row = n + 2;
        let Ok(rec) = rec else {
            out.bad.push(row);
            continue;
        };
        let get = |i: usize| -> String {
            idx.get(i)
                .copied()
                .flatten()
                .and_then(|c| rec.get(c))
                .map(|s| s.trim().trim_start_matches('\'').to_string())
                .unwrap_or_default()
        };
        let kind = if get(2).eq_ignore_ascii_case("charge") {
            FillType::Charge
        } else {
            FillType::Fuel
        };
        let Ok(units) = get(4).parse::<f64>() else {
            out.bad.push(row);
            continue;
        };
        let Some(p) = parse_price(&get(6)) else {
            out.bad.push(row);
            continue;
        };
        let at = get(0);
        if at.is_empty() || units <= 0.0 {
            out.bad.push(row);
            continue;
        }
        let amt = milli(units);
        let total = parse_dollars(&get(7)).unwrap_or_else(|| cost_cents(p, amt));
        let car_name = get(1);
        let car = cars
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case(&car_name))
            .map(|c| c.id.clone())
            .unwrap_or(format!("?{car_name}"));
        let f = Fillup {
            car,
            kind,
            place_name: get(3),
            at,
            amount: amt,
            price: p,
            total,
            odometer_km: get(8).parse().ok(),
            filled: matches!(get(9).to_lowercase().as_str(), "yes" | "true" | "1"),
            ..Fillup::default()
        };
        let same = |g: &Fillup| g.at == f.at && g.amount == f.amount && g.car == f.car;
        if have.iter().any(same) || out.added.iter().any(same) {
            out.skipped += 1;
        } else {
            out.added.push(f);
        }
    }
    out
}

/// "Added 24 fill-ups" (and what was left out).
pub fn import_words(i: &Import) -> String {
    use crate::words::fill;
    let mut s = if i.added.len() == 1 {
        crate::words::w("rf_added_one_fillup")
    } else {
        fill("rf_added_fillups", &[&i.added.len().to_string()])
    };
    if i.skipped > 0 {
        s.push_str(&fill("rf_import_skipped", &[&i.skipped.to_string()]));
    }
    if !i.bad.is_empty() {
        s.push_str(&fill("rf_import_bad", &[&i.bad.len().to_string()]));
    }
    s
}

/// The export file from its parts.
pub fn write_file(parts: &[(&str, Value)]) -> String {
    let mut m = Map::new();
    m.insert("version".into(), Value::from(1));
    for (k, v) in parts {
        m.insert((*k).to_string(), v.clone());
    }
    format!("{TAG}{}", Value::Object(m))
}

/// Reads an export file; a file that isn't one says so in plain words.
pub fn read_file(text: &str) -> Result<Value, String> {
    let body = text
        .trim_start_matches('\u{feff}')
        .trim()
        .strip_prefix(TAG)
        .ok_or_else(|| crate::words::w("rf_not_an_export"))?;
    let v: Value = serde_json::from_str(body).map_err(|_| crate::words::w("rf_not_an_export"))?;
    if v.get("version").and_then(Value::as_i64).unwrap_or(0) > 1 {
        return Err(crate::words::w("rf_newer_export"));
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn car() -> Car {
        Car {
            id: "c1".into(),
            name: "Family hybrid".into(),
            ..Car::default()
        }
    }

    fn fill() -> Fillup {
        Fillup {
            id: "f1".into(),
            car: "c1".into(),
            place_name: "=HYPERLINK(\"x\")".into(),
            at: "2026-12-09T07:40:00+10:00[Australia/Brisbane]".into(),
            amount: 41_200,
            price: 1929,
            total: 7947,
            odometer_km: Some(45_800),
            filled: true,
            ..Fillup::default()
        }
    }

    #[test]
    fn csv_both_ways() {
        let rows = rows(&[fill()], &[car()]);
        assert_eq!(
            rows[1],
            [
                "2026-12-09T07:40:00+10:00[Australia/Brisbane]",
                "Family hybrid",
                "fuel",
                "=HYPERLINK(\"x\")",
                "41.2",
                "L",
                "192.9",
                "79.47",
                "45800",
                "yes"
            ]
        );
        // as Plenty Core's guard would write it: a ' in front of the formula
        let text = rows
            .iter()
            .map(|r| {
                r.iter()
                    .map(|c| {
                        format!(
                            "\"{}\"",
                            (if c.starts_with('=') {
                                format!("'{c}")
                            } else {
                                c.clone()
                            })
                            .replace('"', "\"\"")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .collect::<Vec<_>>()
            .join("\r\n");
        let back = read_csv(&text, &[car()], &[]);
        assert_eq!(back.added.len(), 1);
        let f = &back.added[0];
        assert_eq!(
            (f.car.as_str(), f.amount, f.price, f.total, f.filled),
            ("c1", 41_200, 1929, 7947, true)
        );
        assert_eq!(f.place_name, "=HYPERLINK(\"x\")");
        // again: nothing new
        let again = read_csv(&text, &[car()], &back.added);
        assert_eq!((again.added.len(), again.skipped), (0, 1));
        assert_eq!(import_words(&back), "Added 1 fill-up");
        assert_eq!(
            import_words(&again),
            "Added 0 fill-ups. 1 was already here."
        );
    }

    #[test]
    fn bad_rows_never_crash() {
        let text = "type,amount,date,price\nfuel,lots,2026-12-01,190\ncharge,30,2026-12-02,61\nfuel,10,,190\n";
        let i = read_csv(text, &[], &[]);
        assert_eq!(i.bad, vec![2, 4]);
        assert_eq!(i.added[0].kind, FillType::Charge);
        assert_eq!(
            i.added[0].total, 1830,
            "worked out when the total's missing"
        );
        assert_eq!(i.added[0].car, "?");
        assert!(read_csv("", &[], &[]).added.is_empty());
        assert_eq!(
            import_words(&i),
            "Added 1 fill-up. 2 rows couldn't be read."
        );
    }

    #[test]
    fn export_file() {
        assert!(read_file("{}").is_err());
        assert!(read_file("PLENTYREFUEL1:{nope").is_err());
        assert_eq!(
            read_file("PLENTYREFUEL1:{\"version\":2}").unwrap_err(),
            "That file was made by a newer Refuel. Update Refuel on this phone, then try again."
        );
    }
}
