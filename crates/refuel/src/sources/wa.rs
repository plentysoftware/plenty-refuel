//! Western Australia's FuelWatch (fuelwatch.wa.gov.au): free, no key. One RSS feed a fuel, the whole state when
//! no region or suburb is given, `Day=today` or `Day=tomorrow`. Retailers set tomorrow's price by 2 pm and FuelWatch
//! publishes it by 2:30 pm WA time; prices hold for 24 hours from 6 am. FuelWatch asks to be named as the source with
//! a link to www.fuelwatch.wa.gov.au. Products: 1 ULP, 2 premium unleaded, 4 diesel, 5 LPG, 6 98 RON, 10 E85, 11
//! brand diesel (Refuel's Premium diesel). FuelWatch has no E10 product.

use quick_xml::events::Event;
use quick_xml::Reader;

use super::Request;
use crate::fuel::Fuel;
use crate::prices::{Day, Price, Station};

/// The feed's address.
pub const FEED: &str = "https://www.fuelwatch.wa.gov.au/fuelwatch/fuelWatchRSS";

/// FuelWatch's products and Refuel's fuels.
pub const PRODUCTS: [(u32, Fuel); 7] = [
    (1, Fuel::U91),
    (2, Fuel::U95),
    (4, Fuel::Diesel),
    (5, Fuel::Lpg),
    (6, Fuel::U98),
    (10, Fuel::E85),
    (11, Fuel::PremiumDiesel),
];

/// The feed for one fuel and day.
pub fn request(product: u32, tomorrow: bool) -> Request {
    let day = if tomorrow { "tomorrow" } else { "today" };
    Request::get(format!("{FEED}?Product={product}&Day={day}"), vec![])
}

/// Every feed: today's for each fuel, and tomorrow's.
pub fn requests() -> Vec<Request> {
    PRODUCTS
        .iter()
        .flat_map(|(p, _)| [request(*p, false), request(*p, true)])
        .collect()
}

/// When tomorrow's prices are out (2:30 pm in Perth) for the day of `now_ms`.
pub fn tomorrow_out(now_ms: i64) -> bool {
    let Ok(t) = jiff::Timestamp::from_millisecond(now_ms) else {
        return false;
    };
    let z =
        t.to_zoned(jiff::tz::TimeZone::get("Australia/Perth").unwrap_or(jiff::tz::TimeZone::UTC));
    (i32::from(z.hour()) * 60 + i32::from(z.minute())) >= 14 * 60 + 30
}

/// A station's id: FuelWatch has no site id in the feed, so its trading name and address.
fn station_id(name: &str, address: &str) -> String {
    let s: String = format!("{name} {address}")
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ')
        .collect();
    format!("wa:{}", s.split_whitespace().collect::<Vec<_>>().join("-"))
}

/// The ms of 6 am on a feed's date in Perth (when its prices start).
fn six_am(date: &str) -> Option<i64> {
    let d: jiff::civil::Date = date.trim().parse().ok()?;
    let tz = jiff::tz::TimeZone::get("Australia/Perth").ok()?;
    Some(
        d.at(6, 0, 0, 0)
            .to_zoned(tz)
            .ok()?
            .timestamp()
            .as_millisecond(),
    )
}

/// Reads one feed (one fuel, one day) into stations and prices. A bad item is left out, never a crash.
pub fn read(xml: &str, fuel: Fuel, tomorrow: bool) -> Result<(Vec<Station>, Vec<Price>), String> {
    // Text isn't trimmed by the reader: from quick-xml 0.38 a reference such as `&amp;` is its own event, and trimming
    // each piece would lose the spaces around it ("Made Up & Sons"). Each field is trimmed once it's whole.
    let mut r = Reader::from_str(xml);
    let mut stations = Vec::new();
    let mut prices = Vec::new();
    let mut in_item = false;
    let mut tag = String::new();
    let mut f: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut seen_rss = false;
    loop {
        match r.read_event() {
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "rss" {
                    seen_rss = true;
                }
                if name == "item" {
                    in_item = true;
                    f.clear();
                }
                tag = name;
            }
            Ok(Event::Text(t)) if in_item => {
                let v = t.xml10_content().map(|c| c.to_string()).unwrap_or_default();
                f.entry(tag.clone()).or_default().push_str(&v);
            }
            Ok(Event::GeneralRef(e)) if in_item => {
                let v = reference(&e.decode().unwrap_or_default());
                f.entry(tag.clone()).or_default().push_str(&v);
            }
            Ok(Event::End(e)) => {
                if e.name().as_ref() == b"item" {
                    in_item = false;
                    let get = |k: &str| f.get(k).map(|v| v.trim().to_string()).unwrap_or_default();
                    let (Ok(lat), Ok(lon), Ok(p)) = (
                        get("latitude").parse::<f64>(),
                        get("longitude").parse::<f64>(),
                        get("price").parse::<f64>(),
                    ) else {
                        continue;
                    };
                    let Some(at) = six_am(&get("date")) else {
                        continue;
                    };
                    if !(10.0..=900.0).contains(&p) {
                        continue;
                    }
                    let name = get("trading-name");
                    let id = station_id(&name, &get("address"));
                    let hours = get("site-features")
                        .to_lowercase()
                        .contains("open 24 hours")
                        .then(|| "24/7".to_string());
                    stations.push(Station {
                        id: id.clone(),
                        state: "WA".into(),
                        brand: get("brand"),
                        name,
                        address: format!("{}, {}", get("address"), title_case(&get("location"))),
                        lat,
                        lon,
                        hours,
                    });
                    prices.push(Price {
                        station: id,
                        fuel,
                        price: (p * 10.0).round() as i64,
                        at,
                        day: if tomorrow { Day::Tomorrow } else { Day::Today },
                        out: false,
                    });
                }
                tag.clear();
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(e.to_string()),
            _ => {}
        }
    }
    if !seen_rss {
        return Err("not a FuelWatch feed".into());
    }
    Ok((stations, prices))
}

/// What a reference inside text stands for: XML's five (`&amp;` and the rest) and numbered characters (`&#38;`,
/// `&#x26;`). One that isn't known is left as it was written.
fn reference(name: &str) -> String {
    let written = format!("&{name};");
    quick_xml::escape::unescape(&written)
        .map(|c| c.into_owned())
        .unwrap_or(written)
}

fn title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_feed_reads() {
        let (s, p) = read(
            include_str!("../../testdata/wa-u91-today.xml"),
            Fuel::U91,
            false,
        )
        .unwrap();
        assert_eq!(s.len(), 2, "the bad item is left out");
        assert_eq!(s[0].id, "wa:made-up-mount-lawley-1-made-up-st");
        assert_eq!(s[0].address, "1 Made Up St, Mount Lawley");
        assert_eq!(s[0].hours.as_deref(), Some("24/7"));
        assert_eq!(s[1].name, "Made Up & Sons Perth");
        assert_eq!((p[0].price, p[0].day), (1733, Day::Today));
        assert_eq!(p[0].at, six_am("2026-12-16").unwrap());
        let (_, t) = read(
            include_str!("../../testdata/wa-u91-today.xml"),
            Fuel::U91,
            true,
        )
        .unwrap();
        assert_eq!(t[0].day, Day::Tomorrow);
        assert!(read("<html>nope</html>", Fuel::U91, false).is_err());
    }

    #[test]
    fn references_keep_their_spaces() {
        let xml = "<rss><channel><item><brand> Puma </brand>\
            <date>2026-12-16</date><price>179.9</price>\
            <trading-name>Made Up &amp; Sons &#38; Co &#x26; &lt;Perth&gt; &unknown;</trading-name>\
            <location>PERTH</location><address>2 Made Up St</address>\
            <latitude>-31.95</latitude><longitude>115.86</longitude></item></channel></rss>";
        let (s, p) = read(xml, Fuel::U91, false).unwrap();
        assert_eq!(s[0].name, "Made Up & Sons & Co & <Perth> &unknown;");
        assert_eq!(s[0].brand, "Puma");
        assert_eq!(p[0].price, 1799);
    }

    #[test]
    fn whole_state_feeds_and_tomorrows_time() {
        assert_eq!(
            request(1, true).url,
            "https://www.fuelwatch.wa.gov.au/fuelwatch/fuelWatchRSS?Product=1&Day=tomorrow"
        );
        assert_eq!(requests().len(), 14);
        // 16 December 2026: 2:29 pm and 2:30 pm in Perth (UTC+8)
        let two_thirty = 1_797_402_600_000;
        assert!(!tomorrow_out(two_thirty - 60_000));
        assert!(tomorrow_out(two_thirty));
    }
}
