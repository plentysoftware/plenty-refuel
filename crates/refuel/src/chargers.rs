//! Charger sites, merged across sources, and the Nearby (charging) list (design handover §5.6, §5.7, §8.4, §8.9).
//!
//! **Merging:** two sites are the same when they're within 50 m and their operator or network matches (or one of
//! them names none). Each field comes from the most official source that has it: a network's own list, then a
//! government list, then Open Charge Map, then OpenStreetMap. The credit line names every source used.
//!
//! ```
//! use refuel::chargers::Source;
//! assert!(Source::Network > Source::Government && Source::Government > Source::Ocm && Source::Ocm > Source::Osm);
//! ```

use serde::{Deserialize, Serialize};

use crate::fuel::Plug;
use crate::geo::{km, metres};
use crate::model::Car;
use crate::money::{Cents, Tenths};
use crate::sums::{charge, Charge};
use crate::words::{fill, w};

/// Where a charger's details came from, least official first (so `max` is the most official).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// OpenStreetMap.
    Osm,
    /// Open Charge Map.
    Ocm,
    /// A government list (QLD, NSW, VIC).
    Government,
    /// A charging network's own list (only where its terms allow public use).
    Network,
}

impl Source {
    /// The credit words ("From Open Charge Map").
    pub fn credit(self) -> String {
        w(match self {
            Source::Osm => "rf_credit_osm",
            Source::Ocm => "rf_credit_ocm",
            Source::Government => "rf_credit_gov",
            Source::Network => "rf_credit_network",
        })
    }
}

/// One kind of plug at a site.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Connection {
    /// The plug.
    pub plug: Plug,
    /// Its output, kW (none: not given).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kw: Option<f64>,
    /// How many there are.
    #[serde(default = "one")]
    pub count: u32,
}

fn one() -> u32 {
    1
}

/// A charger site.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Site {
    /// Its id: the most official source's ("ocm:12345", "osm:node/123").
    pub id: String,
    /// Every source id it was merged from.
    #[serde(default)]
    pub ids: Vec<String>,
    /// Its name.
    #[serde(default)]
    pub name: String,
    /// The network ("Evie", "Tesla").
    #[serde(default)]
    pub network: String,
    /// The operator, when it differs.
    #[serde(default)]
    pub operator: String,
    /// The address.
    #[serde(default)]
    pub address: String,
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
    /// Its plugs.
    #[serde(default)]
    pub connections: Vec<Connection>,
    /// The price, tenths of a cent a kWh (Some(0): free).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<Tenths>,
    /// The price as the source wrote it, when it isn't a plain c/kWh ("$0.61 per kWh plus $1 a session").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_words: Option<String>,
    /// Opening hours ("24/7").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hours: Option<String>,
    /// Where each field came from, and the sources used.
    #[serde(default)]
    pub sources: Vec<Source>,
    /// Which source gave the price, plugs, name (most official wins).
    #[serde(default)]
    pub best: Option<Source>,
}

impl Site {
    /// A new site from one source.
    pub fn from(source: Source, id: &str) -> Site {
        Site {
            id: id.to_string(),
            ids: vec![id.to_string()],
            sources: vec![source],
            best: Some(source),
            ..Site::default()
        }
    }

    /// The fastest plug, kW.
    pub fn top_kw(&self) -> f64 {
        self.connections
            .iter()
            .filter_map(|c| c.kw)
            .fold(0.0, f64::max)
    }

    /// The fastest plug that fits the car, kW, and that plug.
    pub fn top_for(&self, car: &Car) -> Option<(Plug, f64)> {
        self.connections
            .iter()
            .filter(|c| car.takes(c.plug))
            .map(|c| {
                let car_kw = if c.plug.dc() { car.dc_kw } else { car.ac_kw };
                let kw = c.kw.unwrap_or(7.0);
                (c.plug, car_kw.map_or(kw, |k| kw.min(k)))
            })
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    }

    /// How many plugs in all.
    pub fn plug_count(&self) -> u32 {
        self.connections.iter().map(|c| c.count).sum()
    }

    /// The credit line: "From Open Charge Map and OpenStreetMap".
    pub fn credit(&self) -> String {
        let mut s = self.sources.clone();
        s.sort();
        s.dedup();
        s.reverse();
        let names: Vec<String> = s.iter().map(|x| w(source_name(*x))).collect();
        match names.as_slice() {
            [] => String::new(),
            [one] => fill("rf_from", &[one]),
            [rest @ .., last] => fill("rf_from_and", &[&rest.join(", "), last]),
        }
    }

    /// The initial in its circle (the network's).
    pub fn initial(&self) -> String {
        let from = if self.network.is_empty() {
            &self.name
        } else {
            &self.network
        };
        from.chars()
            .find(|c| c.is_alphanumeric())
            .map(|c| c.to_uppercase().collect())
            .unwrap_or_default()
    }
}

fn source_name(s: Source) -> &'static str {
    match s {
        Source::Osm => "rf_name_osm",
        Source::Ocm => "rf_name_ocm",
        Source::Government => "rf_name_gov",
        Source::Network => "rf_name_network",
    }
}

/// A network or operator name, compared loosely ("Evie Networks" and "evie" match).
fn norm(s: &str) -> String {
    let s: String = s
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect();
    s.split_whitespace()
        .filter(|w| {
            !matches!(
                *w,
                "networks" | "network" | "pty" | "ltd" | "limited" | "charging" | "ev" | "the"
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn same_operator(a: &Site, b: &Site) -> bool {
    let names = |s: &Site| -> Vec<String> {
        [&s.network, &s.operator]
            .iter()
            .map(|x| norm(x))
            .filter(|x| !x.is_empty())
            .collect()
    };
    let (na, nb) = (names(a), names(b));
    if na.is_empty() || nb.is_empty() {
        return true;
    }
    na.iter().any(|x| {
        nb.iter()
            .any(|y| x == y || x.contains(y.as_str()) || y.contains(x.as_str()))
    })
}

/// Whether two sites are the same (§8.9): within 50 m, and the operator or network matches.
pub fn same_site(a: &Site, b: &Site) -> bool {
    metres(a.lat, a.lon, b.lat, b.lon) <= 50.0 && same_operator(a, b)
}

/// Folds `b` into `a`, each field from the more official source.
fn fold(a: &mut Site, b: Site) {
    let a_rank = a.best;
    let b_rank = b.best;
    let b_wins = b_rank > a_rank;
    let take = |mine: &mut String, theirs: String| {
        if (b_wins && !theirs.is_empty()) || mine.is_empty() {
            *mine = theirs;
        }
    };
    take(&mut a.name, b.name);
    take(&mut a.network, b.network);
    take(&mut a.operator, b.operator);
    take(&mut a.address, b.address);
    if (b_wins && b.price.is_some()) || a.price.is_none() {
        a.price = b.price.or(a.price);
    }
    if (b_wins && b.price_words.is_some()) || a.price_words.is_none() {
        a.price_words = b.price_words.or(a.price_words.take());
    }
    if (b_wins && b.hours.is_some()) || a.hours.is_none() {
        a.hours = b.hours.or(a.hours.take());
    }
    if (b_wins && !b.connections.is_empty()) || a.connections.is_empty() {
        a.connections = b.connections;
    }
    if b_wins {
        a.id = b.id;
        a.lat = b.lat;
        a.lon = b.lon;
        a.best = b_rank;
    }
    for id in b.ids {
        if !a.ids.contains(&id) {
            a.ids.push(id);
        }
    }
    for s in b.sources {
        if !a.sources.contains(&s) {
            a.sources.push(s);
        }
    }
}

/// Merges every source's sites into one list (§8.9). Sites are taken most official first, so the most official
/// position and id lead.
pub fn merge(mut all: Vec<Site>) -> Vec<Site> {
    all.sort_by_key(|s| std::cmp::Reverse(s.best));
    let mut out: Vec<Site> = Vec::new();
    for s in all {
        if let Some(m) = out.iter_mut().find(|m| same_site(m, &s)) {
            fold(m, s);
        } else {
            out.push(s);
        }
    }
    out
}

/// What the Nearby (charging) list is asked for.
#[derive(Debug, Clone)]
pub struct Ask<'a> {
    /// Where the person is (on the phone only).
    pub lat: f64,
    /// Where the person is.
    pub lon: f64,
    /// Within this many km.
    pub radius_km: f64,
    /// The car.
    pub car: Option<&'a Car>,
    /// Only these plugs (empty: the car's plugs; no car: any).
    pub plugs: &'a [Plug],
    /// Only these networks (empty: all).
    pub networks: &'a [String],
    /// Charge now and to, %.
    pub from: u8,
    /// Charge to, %.
    pub to: u8,
    /// Search words.
    pub search: &'a str,
}

/// One card in Nearby (charging).
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// The site.
    pub site: Site,
    /// Straight-line km.
    pub km: f64,
    /// The fastest plug that fits, and its kW for this car.
    pub fit: Option<(Plug, f64)>,
    /// About how long the charge takes, minutes (none: no plug fits, or no car).
    pub minutes: Option<f64>,
    /// About what it costs (none: price unknown).
    pub cost: Option<Cents>,
    /// The fastest for your car (the accent pin).
    pub fastest: bool,
}

impl Row {
    /// The card's second line: "6.8 km · CCS2 · 4 plugs · 61c/kWh".
    pub fn second_line(&self) -> String {
        let mut parts = vec![crate::geo::distance_words(self.km)];
        if let Some((p, _)) = self.fit {
            parts.push(p.name().to_string());
        } else if let Some(c) = self.site.connections.first() {
            parts.push(c.plug.name().to_string());
        }
        let n = self.site.plug_count();
        parts.push(if n == 1 {
            w("rf_one_plug")
        } else {
            fill("rf_plugs", &[&n.to_string()])
        });
        parts.push(price_words(&self.site));
        parts.join(" · ")
    }

    /// The third line: "About 24 min · about $28.20", or "Not for your car".
    pub fn third_line(&self) -> String {
        match (self.minutes, self.fit) {
            (Some(m), Some(_)) => match self.cost {
                Some(0) => format!("{} · {}", crate::sums::time_words(m), w("rf_free")),
                Some(c) => fill(
                    "rf_time_and_cost",
                    &[&crate::sums::time_words(m), &crate::money::dollars(c)],
                ),
                None => crate::sums::time_words(m),
            },
            _ if self.fit.is_none() => w("rf_not_for_your_car"),
            _ => String::new(),
        }
    }
}

/// A site's price in words: "61c/kWh", "Free", the network's own words, or "price in Tesla's app".
pub fn price_words(s: &Site) -> String {
    match s.price {
        Some(0) => w("rf_free"),
        Some(p) => crate::money::per_kwh(p),
        None => match &s.price_words {
            Some(t) if !t.trim().is_empty() && t.len() <= 40 => t.trim().to_string(),
            _ if !s.network.is_empty() => fill("rf_price_in_app", &[&s.network]),
            _ => w("rf_price_unknown"),
        },
    }
}

/// The calculator's numbers for a site and a car.
pub fn charge_for(
    site: &Site,
    car: &Car,
    from: u8,
    to: u8,
) -> Option<(Plug, crate::sums::Charged)> {
    let (plug, _) = site.top_for(car)?;
    let charger_kw = site
        .connections
        .iter()
        .filter(|c| c.plug == plug)
        .filter_map(|c| c.kw)
        .fold(0.0, f64::max);
    let charger_kw = if charger_kw > 0.0 { charger_kw } else { 7.0 };
    let car_kw = if plug.dc() {
        car.dc_kw?
    } else {
        car.ac_kw.unwrap_or(7.0)
    };
    let r = charge(&Charge {
        battery_kwh: car.battery_kwh?,
        from,
        to,
        charger_kw,
        car_kw,
        dc: plug.dc(),
        price: site.price,
    });
    Some((plug, r))
}

/// Builds the Nearby (charging) list: fastest for your car first (§5.6).
pub fn nearby(sites: &[Site], ask: &Ask) -> Vec<Row> {
    let words: Vec<String> = ask
        .search
        .split_whitespace()
        .map(|s| s.to_lowercase())
        .collect();
    let plugs: Vec<Plug> = if !ask.plugs.is_empty() {
        ask.plugs.to_vec()
    } else if let Some(c) = ask.car {
        c.plugs.clone()
    } else {
        Vec::new()
    };
    let mut rows: Vec<Row> = sites
        .iter()
        .filter(|s| km(ask.lat, ask.lon, s.lat, s.lon) <= ask.radius_km)
        .filter(|s| plugs.is_empty() || s.connections.iter().any(|c| plugs.contains(&c.plug)))
        .filter(|s| {
            ask.networks.is_empty()
                || ask
                    .networks
                    .iter()
                    .any(|n| norm(n) == norm(&s.network) || norm(n) == norm(&s.operator))
        })
        .filter(|s| {
            let hay =
                format!("{} {} {} {}", s.name, s.network, s.operator, s.address).to_lowercase();
            words.iter().all(|wd| hay.contains(wd))
        })
        .map(|s| {
            let (fit, minutes, cost) = match ask.car {
                Some(car) => match charge_for(s, car, ask.from, ask.to) {
                    Some((plug, r)) => (Some((plug, r.top_kw)), Some(r.minutes), r.cost),
                    None => (s.top_for(car), None, None),
                },
                None => (None, None, None),
            };
            Row {
                site: s.clone(),
                km: km(ask.lat, ask.lon, s.lat, s.lon),
                fit,
                minutes,
                cost,
                fastest: false,
            }
        })
        .collect();
    rows.sort_by(|a, b| {
        let ka = a
            .fit
            .map(|f| f.1)
            .unwrap_or(a.site.top_kw() * if ask.car.is_some() { 0.0 } else { 1.0 });
        let kb = b
            .fit
            .map(|f| f.1)
            .unwrap_or(b.site.top_kw() * if ask.car.is_some() { 0.0 } else { 1.0 });
        kb.partial_cmp(&ka)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.km.partial_cmp(&b.km).unwrap_or(std::cmp::Ordering::Equal))
    });
    if let Some(first) = rows.first_mut() {
        first.fastest = first.fit.is_some() || ask.car.is_none();
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site(src: Source, id: &str, net: &str, lat: f64, lon: f64, conns: Vec<Connection>) -> Site {
        Site {
            name: format!("{net} site"),
            network: net.into(),
            lat,
            lon,
            connections: conns,
            ..Site::from(src, id)
        }
    }

    fn c(plug: Plug, kw: f64, count: u32) -> Connection {
        Connection {
            plug,
            kw: Some(kw),
            count,
        }
    }

    fn ev() -> Car {
        Car {
            name: "Family EV".into(),
            runs_on: crate::fuel::RunsOn::Electric,
            battery_kwh: Some(77.0),
            plugs: vec![Plug::Type2, Plug::Ccs2],
            ac_kw: Some(11.0),
            dc_kw: Some(175.0),
            ..Car::default()
        }
    }

    #[test]
    fn merging_follows_the_rules() {
        let osm = Site {
            hours: Some("24/7".into()),
            ..site(
                Source::Osm,
                "osm:node/1",
                "Evie Networks",
                -19.3000,
                146.7000,
                vec![c(Plug::Ccs2, 50.0, 2)],
            )
        };
        let ocm = Site {
            price: Some(610),
            address: "1 Main St".into(),
            ..site(
                Source::Ocm,
                "ocm:9",
                "Evie",
                -19.3002,
                146.7001,
                vec![c(Plug::Ccs2, 350.0, 4)],
            )
        };
        let tesla = site(
            Source::Ocm,
            "ocm:10",
            "Tesla",
            -19.3001,
            146.7000,
            vec![c(Plug::Ccs2, 250.0, 8)],
        );
        let far = site(
            Source::Osm,
            "osm:node/2",
            "Evie",
            -19.31,
            146.70,
            vec![c(Plug::Type2, 22.0, 1)],
        );
        let gov = Site {
            name: "Queensland Electric Super Highway".into(),
            ..site(
                Source::Government,
                "qld-gov:5",
                "",
                -19.3001,
                146.7002,
                vec![],
            )
        };
        let m = merge(vec![osm, ocm, tesla, far, gov]);
        assert_eq!(
            m.len(),
            3,
            "Evie's three sources are one site; Tesla next door and the far one stay apart"
        );
        let evie = m
            .iter()
            .find(|s| s.ids.contains(&"ocm:9".to_string()))
            .unwrap();
        assert_eq!(evie.id, "qld-gov:5", "the most official source leads");
        assert_eq!(evie.name, "Queensland Electric Super Highway");
        assert_eq!(
            evie.network, "Evie",
            "the government list named none, so the next source's"
        );
        assert_eq!(evie.price, Some(610));
        assert_eq!(evie.hours.as_deref(), Some("24/7"), "only OSM had hours");
        assert_eq!(
            evie.connections,
            vec![c(Plug::Ccs2, 350.0, 4)],
            "Open Charge Map's plugs over OSM's"
        );
        assert_eq!(
            evie.credit(),
            "From the government charger list, Open Charge Map and OpenStreetMap"
        );
        assert_eq!(evie.ids.len(), 3);
    }

    #[test]
    fn nearby_charging_fastest_for_your_car_first() {
        let car = ev();
        let sites = vec![
            Site {
                price: Some(610),
                ..site(
                    Source::Ocm,
                    "a",
                    "Evie",
                    -19.30,
                    146.70,
                    vec![c(Plug::Ccs2, 350.0, 4)],
                )
            },
            Site {
                price: Some(0),
                ..site(
                    Source::Ocm,
                    "b",
                    "Council",
                    -19.29,
                    146.70,
                    vec![c(Plug::Type2, 22.0, 2)],
                )
            },
            site(
                Source::Ocm,
                "c",
                "Tesla",
                -19.31,
                146.70,
                vec![c(Plug::Chademo, 50.0, 1)],
            ),
        ];
        let a = Ask {
            lat: -19.30,
            lon: 146.70,
            radius_km: 10.0,
            car: Some(&car),
            plugs: &[],
            networks: &[],
            from: 20,
            to: 80,
            search: "",
        };
        let rows = nearby(&sites, &a);
        assert_eq!(rows.len(), 2, "CHAdeMO only: not one of the car's plugs");
        assert_eq!(rows[0].site.id, "a");
        assert!(rows[0].fastest);
        assert_eq!(rows[0].fit, Some((Plug::Ccs2, 175.0)));
        assert_eq!(rows[0].third_line(), "About 24 min · about $28.18");
        assert_eq!(rows[0].second_line(), "0 m · CCS2 · 4 plugs · 61c/kWh");
        assert_eq!(rows[1].second_line().split(" · ").last(), Some("Free"));
        assert!(rows[1].third_line().ends_with("Free"));
        // a plug the car doesn't have
        let only = [Plug::Chademo];
        let rows = nearby(
            &sites,
            &Ask {
                plugs: &only,
                ..a.clone()
            },
        );
        assert_eq!(rows[0].third_line(), "Not for your car");
        assert_eq!(price_words(&rows[0].site), "price in Tesla's app");
        let nets = ["Evie Networks".to_string()];
        assert_eq!(
            nearby(
                &sites,
                &Ask {
                    networks: &nets,
                    ..a
                }
            )
            .len(),
            1
        );
    }
}
