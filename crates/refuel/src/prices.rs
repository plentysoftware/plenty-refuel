//! Stations, their prices, freshness labels and the Nearby list (design handover §5.4, §5.5, §8.6, §8.7).
//!
//! - **Live** states say "9 min ago" from the source's own time. Older than 3 days: greyed "Old price · 4 days".
//!   Older than 14 days: hidden, unless the person taps "Show old prices".
//! - **Victoria**: every price says "Yesterday's price", never "x min ago".
//! - **WA**: today's and tomorrow's prices kept apart; tomorrow's show as "Tomorrow: 189.9".
//! - **Out of stock**: "Out of U91 · reported 2 hr ago", the price shown as "None".
//! - **Cheapest** and **Closest** compare like with like: a yesterday's price is never tagged over a live one.
//!
//! ```
//! use refuel::prices::{age_words, MIN};
//! assert_eq!(age_words(9 * MIN), "9 min ago");
//! ```

use serde::{Deserialize, Serialize};

use crate::fuel::Fuel;
use crate::geo::{km, State};
use crate::model::{Car, Discount};
use crate::money::{Cents, Tenths};
use crate::sums::{discounted, fill_cost};
use crate::words::{fill, w};

/// A minute in ms.
pub const MIN: i64 = 60_000;
/// An hour in ms.
pub const HOUR: i64 = 60 * MIN;
/// A day in ms.
pub const DAY: i64 = 24 * HOUR;

/// A fuel station, as a source lists it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Station {
    /// Its id, with the source in front ("qld:61401234", "nsw:1-GHJK-3", "wa:Puma Aitkenvale").
    pub id: String,
    /// The state it's in.
    pub state: String,
    /// Its brand ("Puma", "7-Eleven").
    #[serde(default)]
    pub brand: String,
    /// Its name ("Puma Aitkenvale").
    pub name: String,
    /// Its street address.
    #[serde(default)]
    pub address: String,
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
    /// Opening hours as the source gives them ("24/7", or none).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hours: Option<String>,
}

impl Station {
    /// The state, read.
    pub fn state(&self) -> Option<State> {
        State::parse(&self.state)
    }

    /// The initial in its circle ("P" for Puma, "7" for 7-Eleven).
    pub fn initial(&self) -> String {
        let from = if self.brand.is_empty() {
            &self.name
        } else {
            &self.brand
        };
        from.chars()
            .find(|c| c.is_alphanumeric())
            .map(|c| c.to_uppercase().collect())
            .unwrap_or_default()
    }
}

/// Which day a price is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Day {
    /// Today's (live) price.
    #[default]
    Today,
    /// WA's price for tomorrow.
    Tomorrow,
    /// Victoria's, a day late.
    Yesterday,
}

/// One fuel's price at a station.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Price {
    /// The station's id.
    pub station: String,
    /// The fuel.
    pub fuel: Fuel,
    /// Tenths of a cent a litre (0 when out of stock).
    pub price: Tenths,
    /// When the source says it was set (ms).
    pub at: i64,
    /// Today, tomorrow (WA) or yesterday (Victoria).
    #[serde(default)]
    pub day: Day,
    /// The station reports it's out of this fuel.
    #[serde(default)]
    pub out: bool,
}

/// How fresh a price is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fresh {
    /// Up to 3 days old: "9 min ago".
    Live(i64),
    /// 3 to 14 days old, greyed: "Old price · 4 days".
    Old(i64),
    /// Over 14 days: hidden unless the person asks.
    Hidden,
    /// Victoria's: "Yesterday's price".
    Yesterday,
}

/// The freshness rule (§8.6).
pub fn freshness(p: &Price, now: i64) -> Fresh {
    if p.day == Day::Yesterday {
        return Fresh::Yesterday;
    }
    let age = (now - p.at).max(0);
    if age > 14 * DAY {
        Fresh::Hidden
    } else if age > 3 * DAY {
        Fresh::Old(age / DAY)
    } else {
        Fresh::Live(age)
    }
}

/// "Just now", "9 min ago", "1 hr ago", "2 days ago".
pub fn age_words(age: i64) -> String {
    let age = age.max(0);
    if age < MIN {
        w("rf_just_now")
    } else if age < HOUR {
        fill("rf_min_ago", &[&(age / MIN).to_string()])
    } else if age < DAY {
        fill("rf_hr_ago", &[&(age / HOUR).to_string()])
    } else if age < 2 * DAY {
        w("rf_day_ago")
    } else {
        fill("rf_days_ago", &[&(age / DAY).to_string()])
    }
}

/// The freshness words for a card's third line: "9 min ago", "Old price · 4 days", "Yesterday's price".
pub fn fresh_words(f: Fresh) -> String {
    match f {
        Fresh::Live(age) => age_words(age),
        Fresh::Old(days) => fill("rf_old_price", &[&days.to_string()]),
        Fresh::Hidden => w("rf_old_hidden"),
        Fresh::Yesterday => w("rf_yesterdays_price"),
    }
}

/// The discount that applies to a brand, the largest (§8.7): every-station ones and ones naming the brand; a once
/// discount that's been used doesn't.
pub fn best_discount<'a>(discounts: &'a [Discount], brand: &str) -> Option<&'a Discount> {
    discounts
        .iter()
        .filter(|d| !(d.once && d.used_at.is_some()))
        .filter(|d| d.brands.is_empty() || d.brands.iter().any(|b| b.eq_ignore_ascii_case(brand)))
        .filter(|d| d.cents_per_l > 0)
        .max_by_key(|d| d.cents_per_l)
}

/// How Nearby sorts (Settings › Map and list › Nearby sorts by).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Sort {
    /// Cheapest first.
    #[default]
    Price,
    /// Closest first.
    Distance,
    /// Lowest fill-up cost first.
    FillCost,
    /// Newest price first.
    Updated,
}

impl Sort {
    /// From the setting's value.
    pub fn parse(s: &str) -> Sort {
        match s {
            "distance" => Sort::Distance,
            "fill_cost" => Sort::FillCost,
            "updated" => Sort::Updated,
            _ => Sort::Price,
        }
    }

    /// The line under the pills ("Cheapest first · cents a litre").
    pub fn line(self) -> String {
        w(match self {
            Sort::Price => "rf_sorted_price",
            Sort::Distance => "rf_sorted_distance",
            Sort::FillCost => "rf_sorted_fill",
            Sort::Updated => "rf_sorted_updated",
        })
    }
}

/// What the Nearby list is asked for.
#[derive(Debug, Clone)]
pub struct Ask<'a> {
    /// The fuel.
    pub fuel: Fuel,
    /// Where the person is (on the phone only).
    pub lat: f64,
    /// Where the person is.
    pub lon: f64,
    /// Within this many km.
    pub radius_km: f64,
    /// The car (its usual fill-up).
    pub car: Option<&'a Car>,
    /// The person's discounts.
    pub discounts: &'a [Discount],
    /// Show prices with discounts taken off.
    pub apply_discounts: bool,
    /// Show stations out of the fuel.
    pub show_out: bool,
    /// Show prices older than 14 days.
    pub show_old: bool,
    /// Brands to hide.
    pub hidden_brands: &'a [String],
    /// Search words (name, brand, address).
    pub search: &'a str,
    /// The sort.
    pub sort: Sort,
    /// Now (ms).
    pub now: i64,
}

/// The tag on a card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    /// The cheapest (accent pill, price in accent).
    Cheapest,
    /// The closest (grey word).
    Closest,
}

/// One card in Nearby (fuel).
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// The station.
    pub station: Station,
    /// Straight-line km.
    pub km: f64,
    /// The price shown (any discount taken off), or none when out.
    pub price: Option<Tenths>,
    /// The full price when a discount is taken off (shown crossed out).
    pub full: Option<Tenths>,
    /// The discount taken off (tenths of a cent).
    pub discount: Tenths,
    /// What the car's usual fill-up costs here.
    pub fill: Option<Cents>,
    /// How fresh it is.
    pub fresh: Fresh,
    /// WA's tomorrow price, when it's out.
    pub tomorrow: Option<Tenths>,
    /// When the price was set (ms).
    pub at: i64,
    /// Its tag.
    pub tag: Option<Tag>,
}

impl Row {
    /// The card's third line (§5.4): "Fill up about $96.30 · 4 min ago", "With your 4c discount · 20 min ago",
    /// "Out of U91 · reported 2 hr ago", "Yesterday's price".
    pub fn third_line(&self, fuel: Fuel, now: i64) -> String {
        if self.price.is_none() {
            return fill("rf_out_of", &[fuel.name(), &age_words(now - self.at)]);
        }
        let when = fresh_words(self.fresh);
        if self.discount > 0 {
            return fill(
                "rf_with_discount",
                &[&crate::money::cents_word(self.discount), &when],
            );
        }
        match self.fill {
            Some(c) => format!("{} · {}", crate::sums::fill_words(c), when),
            None => when,
        }
    }
}

/// Builds the Nearby list (fuel) from every station and price kept.
pub fn nearby(stations: &[Station], prices: &[Price], ask: &Ask) -> Vec<Row> {
    let words: Vec<String> = ask
        .search
        .split_whitespace()
        .map(|s| s.to_lowercase())
        .collect();
    let fill_l = ask.car.map(Car::fill_litres).filter(|l| *l > 0);
    let mut rows: Vec<Row> = Vec::new();
    for s in stations {
        if ask
            .hidden_brands
            .iter()
            .any(|b| b.eq_ignore_ascii_case(&s.brand))
        {
            continue;
        }
        if !words.is_empty() {
            let hay = format!("{} {} {}", s.name, s.brand, s.address).to_lowercase();
            if !words.iter().all(|wd| hay.contains(wd)) {
                continue;
            }
        }
        let d = km(ask.lat, ask.lon, s.lat, s.lon);
        if d > ask.radius_km {
            continue;
        }
        let mine: Vec<&Price> = prices
            .iter()
            .filter(|p| p.station == s.id && p.fuel == ask.fuel)
            .collect();
        let Some(p) = mine
            .iter()
            .filter(|p| p.day != Day::Tomorrow)
            .max_by_key(|p| p.at)
            .copied()
        else {
            continue;
        };
        let fresh = freshness(p, ask.now);
        if fresh == Fresh::Hidden && !ask.show_old {
            continue;
        }
        if p.out && !ask.show_out {
            continue;
        }
        let tomorrow = mine
            .iter()
            .filter(|p| p.day == Day::Tomorrow && !p.out)
            .max_by_key(|p| p.at)
            .map(|p| p.price);
        let (price, full, discount) = if p.out {
            (None, None, 0)
        } else {
            let d = if ask.apply_discounts {
                best_discount(ask.discounts, &s.brand)
                    .map(|d| d.cents_per_l)
                    .unwrap_or(0)
            } else {
                0
            };
            let shown = discounted(p.price, d);
            if shown < p.price {
                (Some(shown), Some(p.price), p.price - shown)
            } else {
                (Some(p.price), None, 0)
            }
        };
        rows.push(Row {
            station: s.clone(),
            km: d,
            price,
            full,
            discount,
            fill: price.zip(fill_l).map(|(p, l)| fill_cost(p, l)),
            fresh,
            tomorrow,
            at: p.at,
            tag: None,
        });
    }
    tag(&mut rows);
    sort(&mut rows, ask.sort);
    rows
}

/// Tags the cheapest and the closest, each group (live, yesterday's) on its own (§8.6).
pub fn tag(rows: &mut [Row]) {
    for yesterday in [false, true] {
        let group = |r: &Row| (r.fresh == Fresh::Yesterday) == yesterday && r.price.is_some();
        let cheapest = rows
            .iter()
            .enumerate()
            .filter(|(_, r)| group(r))
            .min_by(|(_, a), (_, b)| {
                a.price
                    .cmp(&b.price)
                    .then(a.km.partial_cmp(&b.km).unwrap_or(std::cmp::Ordering::Equal))
            })
            .map(|(i, _)| i);
        let closest = rows
            .iter()
            .enumerate()
            .filter(|(_, r)| group(r))
            .min_by(|(_, a), (_, b)| a.km.partial_cmp(&b.km).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(i, _)| i);
        if let Some(r) = cheapest.and_then(|i| rows.get_mut(i)) {
            r.tag = Some(Tag::Cheapest);
        }
        if closest != cheapest {
            if let Some(r) = closest.and_then(|i| rows.get_mut(i)) {
                r.tag = Some(Tag::Closest);
            }
        }
    }
}

/// Sorts the list. Out-of-stock stations always go last.
pub fn sort(rows: &mut [Row], by: Sort) {
    use std::cmp::Ordering;
    let f = |a: &f64, b: &f64| a.partial_cmp(b).unwrap_or(Ordering::Equal);
    rows.sort_by(|a, b| {
        let out = a.price.is_none().cmp(&b.price.is_none());
        let main = match by {
            Sort::Price => a.price.cmp(&b.price),
            Sort::Distance => f(&a.km, &b.km),
            Sort::FillCost => a.fill.cmp(&b.fill).then(a.price.cmp(&b.price)),
            Sort::Updated => b.at.cmp(&a.at),
        };
        out.then(main).then(f(&a.km, &b.km))
    });
}

/// The fuels any kept station offers (E85 and Premium diesel are hidden where none does, §5.1).
pub fn offered(prices: &[Price]) -> Vec<Fuel> {
    let mut v: Vec<Fuel> = Fuel::ALL
        .into_iter()
        .filter(|f| prices.iter().any(|p| p.fuel == *f))
        .collect();
    if v.is_empty() {
        v = Fuel::ALL.to_vec();
    }
    v
}

/// The price pins for the map (§5.2): the price as words, and which one is the cheapest in view.
pub fn pins(rows: &[Row]) -> Vec<(String, String, f64, f64, bool)> {
    rows.iter()
        .filter_map(|r| {
            let p = r.price?;
            Some((
                r.station.id.clone(),
                crate::money::price(p),
                r.station.lat,
                r.station.lon,
                r.tag == Some(Tag::Cheapest),
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn st(
        id: &str,
        brand: &str,
        name: &str,
        lat: f64,
        lon: f64,
        state: &str,
    ) -> Station {
        Station {
            id: id.into(),
            state: state.into(),
            brand: brand.into(),
            name: name.into(),
            address: String::new(),
            lat,
            lon,
            hours: None,
        }
    }

    fn pr(s: &str, price: Tenths, at: i64, day: Day, out: bool) -> Price {
        Price {
            station: s.into(),
            fuel: Fuel::U91,
            price,
            at,
            day,
            out,
        }
    }

    const NOW: i64 = 1_765_850_000_000;
    const HERE: (f64, f64) = (-19.26, 146.84);

    fn ask<'a>(discounts: &'a [Discount], car: Option<&'a Car>) -> Ask<'a> {
        Ask {
            fuel: Fuel::U91,
            lat: HERE.0,
            lon: HERE.1,
            radius_km: 5.0,
            car,
            discounts,
            apply_discounts: true,
            show_out: true,
            show_old: false,
            hidden_brands: &[],
            search: "",
            sort: Sort::Price,
            now: NOW,
        }
    }

    #[test]
    fn freshness_rules() {
        let p = |age: i64, day: Day| pr("a", 1, NOW - age, day, false);
        assert_eq!(
            freshness(&p(9 * MIN, Day::Today), NOW),
            Fresh::Live(9 * MIN)
        );
        assert_eq!(
            fresh_words(freshness(&p(9 * MIN, Day::Today), NOW)),
            "9 min ago"
        );
        assert_eq!(
            fresh_words(freshness(&p(4 * DAY + HOUR, Day::Today), NOW)),
            "Old price · 4 days"
        );
        assert_eq!(freshness(&p(15 * DAY, Day::Today), NOW), Fresh::Hidden);
        assert_eq!(
            fresh_words(freshness(&p(30 * HOUR, Day::Yesterday), NOW)),
            "Yesterday's price"
        );
        assert_eq!(age_words(2 * HOUR + 5 * MIN), "2 hr ago");
        assert_eq!(age_words(10), "Just now");
    }

    #[test]
    fn nearby_list_with_discounts_out_of_stock_and_tags() {
        let stations = vec![
            st("qld:1", "United", "United Condon", -19.22, 146.81, "QLD"),
            st(
                "qld:2",
                "Puma",
                "Puma Aitkenvale",
                -19.255,
                146.835,
                "QLD",
            ),
            st(
                "qld:3",
                "7-Eleven",
                "7-Eleven Kirwan",
                -19.24,
                146.83,
                "QLD",
            ),
            st("qld:4", "BP", "BP Aitkenvale", -19.24, 146.82, "QLD"),
            st("qld:5", "Far", "Far Away", -18.0, 146.0, "QLD"),
        ];
        let prices = vec![
            pr("qld:1", 1929, NOW - 4 * MIN, Day::Today, false),
            pr("qld:2", 1969, NOW - 9 * MIN, Day::Today, false),
            pr("qld:3", 1987, NOW - 20 * MIN, Day::Today, false),
            pr("qld:4", 0, NOW - 2 * HOUR, Day::Today, true),
            pr("qld:5", 1500, NOW, Day::Today, false),
        ];
        let docket = Discount {
            name: "Docket".into(),
            cents_per_l: 40,
            brands: vec!["7-eleven".into()],
            ..Discount::default()
        };
        let car = Car {
            tank_l: Some(55),
            ..Car::default()
        };
        let d = [docket];
        let rows = nearby(&stations, &prices, &ask(&d, Some(&car)));
        let names: Vec<&str> = rows.iter().map(|r| r.station.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "United Condon",
                "7-Eleven Kirwan",
                "Puma Aitkenvale",
                "BP Aitkenvale"
            ]
        );
        let united = &rows[0];
        assert_eq!(united.tag, Some(Tag::Cheapest));
        assert_eq!(united.fill, Some(9645));
        assert_eq!(
            united.third_line(Fuel::U91, NOW),
            "Fill up about $96.45 · 4 min ago"
        );
        let seven = &rows[1];
        assert_eq!((seven.price, seven.full), (Some(1947), Some(1987)));
        assert_eq!(
            seven.third_line(Fuel::U91, NOW),
            "With your 4c discount · 20 min ago"
        );
        assert_eq!(rows[2].tag, Some(Tag::Closest));
        let bp = &rows[3];
        assert_eq!(bp.price, None);
        assert_eq!(
            bp.third_line(Fuel::U91, NOW),
            "Out of U91 · reported 2 hr ago"
        );
        // the out-of-stock setting hides it
        let mut a = ask(&d, Some(&car));
        a.show_out = false;
        assert_eq!(nearby(&stations, &prices, &a).len(), 3);
        // discounts off: the full price
        a.apply_discounts = false;
        assert_eq!(nearby(&stations, &prices, &a)[1].price, Some(1969));
    }

    #[test]
    fn victoria_is_never_tagged_over_a_live_price() {
        // near the Murray: Albury (NSW, live) and Wodonga (VIC, yesterday's)
        let stations = vec![
            st("nsw:1", "Ampol", "Ampol Albury", -36.08, 146.91, "NSW"),
            st("vic:1", "Shell", "Shell Wodonga", -36.12, 146.89, "VIC"),
            st("nsw:2", "BP", "BP Albury", -36.07, 146.92, "NSW"),
        ];
        let prices = vec![
            pr("nsw:1", 1999, NOW - HOUR, Day::Today, false),
            pr("vic:1", 1899, NOW - 30 * HOUR, Day::Yesterday, false),
            pr("nsw:2", 2019, NOW - HOUR, Day::Today, false),
        ];
        let mut a = ask(&[], None);
        a.lat = -36.09;
        a.lon = 146.91;
        let rows = nearby(&stations, &prices, &a);
        let tag = |id: &str| rows.iter().find(|r| r.station.id == id).and_then(|r| r.tag);
        assert_eq!(tag("nsw:1"), Some(Tag::Cheapest), "the cheapest live price");
        assert_eq!(
            tag("vic:1"),
            Some(Tag::Cheapest),
            "Victoria's tagged only among yesterday's"
        );
        assert_eq!(
            rows.iter().find(|r| r.station.id == "vic:1").unwrap().fresh,
            Fresh::Yesterday
        );
    }

    #[test]
    fn old_prices_hide_and_tomorrow_shows() {
        let stations = vec![st("wa:1", "Puma", "Puma Perth", -31.95, 115.86, "WA")];
        let prices = vec![
            pr("wa:1", 1899, NOW - 5 * HOUR, Day::Today, false),
            pr("wa:1", 1859, NOW - HOUR, Day::Tomorrow, false),
        ];
        let mut a = ask(&[], None);
        a.lat = -31.95;
        a.lon = 115.86;
        let rows = nearby(&stations, &prices, &a);
        assert_eq!(rows[0].price, Some(1899), "today's price is the one shown");
        assert_eq!(rows[0].tomorrow, Some(1859));
        let stale = vec![pr("wa:1", 1899, NOW - 20 * DAY, Day::Today, false)];
        assert!(nearby(&stations, &stale, &a).is_empty());
        a.show_old = true;
        assert_eq!(nearby(&stations, &stale, &a).len(), 1);
    }

    #[test]
    fn search_brands_sorts_and_offered() {
        let stations = vec![
            st("q:1", "United", "United Condon", -19.22, 146.81, "QLD"),
            st("q:2", "Puma", "Puma Aitkenvale", -19.255, 146.835, "QLD"),
        ];
        let prices = vec![
            pr("q:1", 1929, NOW - HOUR, Day::Today, false),
            pr("q:2", 1969, NOW, Day::Today, false),
        ];
        let mut a = ask(&[], None);
        a.search = "aitkenvale";
        assert_eq!(nearby(&stations, &prices, &a).len(), 1);
        a.search = "";
        let hidden = ["puma".to_string()];
        a.hidden_brands = &hidden;
        assert_eq!(nearby(&stations, &prices, &a).len(), 1);
        a.hidden_brands = &[];
        a.sort = Sort::Distance;
        assert_eq!(nearby(&stations, &prices, &a)[0].station.id, "q:2");
        a.sort = Sort::Updated;
        assert_eq!(nearby(&stations, &prices, &a)[0].station.id, "q:2");
        assert_eq!(offered(&prices), vec![Fuel::U91]);
        assert_eq!(st("x", "7-Eleven", "", 0.0, 0.0, "QLD").initial(), "7");
        let p = pins(&nearby(&stations, &prices, &ask(&[], None)));
        assert_eq!(p[0].1, "192.9");
        assert!(p[0].4);
    }
}
