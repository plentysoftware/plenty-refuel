//! Queensland's and South Australia's fuel price schemes: both run on Informed Sources' "Fuel Price Direct API"
//! (QLD API guide v1.7, November 2026; SA API guide v1.3). The token goes in `Authorization: FPDAPI
//! SubscriberToken=<token>`. Whole-state calls only (`geoRegionLevel=3`, Queensland `geoRegionId=1`, SA `4`):
//! sites once a day, prices at most once a minute. Prices are tenths of a cent ("1356.0" is 135.6c); `9999` means
//! the fuel is unavailable at that site (out of stock). SA also gives opening hours (`MO`/`MC` … `SUO`/`SUC`).

use serde_json::Value;

use super::{id, num, Request};
use crate::fuel::Fuel;
use crate::prices::{Day, Price, Station};

/// One scheme's address and region.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scheme {
    /// The id's prefix and state ("qld", "sa").
    pub id: &'static str,
    /// The state's code.
    pub state: &'static str,
    /// The API's base address.
    pub base: &'static str,
    /// The state's region id.
    pub region: u32,
}

/// Queensland.
pub const QLD: Scheme = Scheme {
    id: "qld",
    state: "QLD",
    base: "https://fppdirectapi-prod.fuelpricesqld.com.au",
    region: 1,
};
/// South Australia.
pub const SA: Scheme = Scheme {
    id: "sa",
    state: "SA",
    base: "https://fppdirectapi-prod.safuelpricinginformation.com.au",
    region: 4,
};

/// Unavailable at the site.
pub const OUT: f64 = 9999.0;

fn auth(token: &str) -> Vec<(String, String)> {
    vec![(
        "Authorization".into(),
        format!("FPDAPI SubscriberToken={}", token.trim()),
    )]
}

/// The four calls: fuel types, brands, sites (daily) and prices (each refresh), all for the whole state.
pub fn requests(s: Scheme, token: &str) -> Vec<Request> {
    let q = format!("countryId=21&geoRegionLevel=3&geoRegionId={}", s.region);
    vec![
        Request::get(
            format!("{}/Subscriber/GetCountryFuelTypes?countryId=21", s.base),
            auth(token),
        ),
        Request::get(
            format!("{}/Subscriber/GetCountryBrands?countryId=21", s.base),
            auth(token),
        ),
        Request::get(
            format!("{}/Subscriber/GetFullSiteDetails?{q}", s.base),
            auth(token),
        ),
        Request::get(format!("{}/Price/GetSitesPrices?{q}", s.base), auth(token)),
    ]
}

/// A fuel type's name as the scheme gives it, into Refuel's names (others, such as OPAL or AdBlue, left out).
pub fn fuel_from_name(name: &str) -> Option<Fuel> {
    let n = name.to_lowercase();
    let n = n.trim();
    Some(match n {
        _ if n.contains("adblue")
            || n.contains("opal")
            || n.contains("lng")
            || n.contains("cng")
            || n.contains("b20")
            || n.contains("biodiesel") =>
        {
            return None
        }
        _ if n.contains("e85") => Fuel::E85,
        _ if n.contains("e10") => Fuel::E10,
        _ if n.contains("lpg") => Fuel::Lpg,
        _ if n.contains("premium diesel") || n.contains("premium d") => Fuel::PremiumDiesel,
        _ if n.contains("diesel") || n == "ulsd" => Fuel::Diesel,
        _ if n.contains("98") => Fuel::U98,
        _ if n.contains("95") => Fuel::U95,
        _ if n == "unleaded" || n.contains("91") => Fuel::U91,
        _ => return None,
    })
}

/// Reads GetCountryFuelTypes into (fuel id, fuel).
pub fn fuel_types(json: &str) -> Result<Vec<(String, Fuel)>, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let list = v.get("Fuels").and_then(Value::as_array).ok_or("no Fuels")?;
    Ok(list
        .iter()
        .filter_map(|f| {
            Some((
                id(f.get("FuelId")?)?,
                fuel_from_name(f.get("Name")?.as_str()?)?,
            ))
        })
        .collect())
}

/// Reads GetCountryBrands into (brand id, name).
pub fn brands(json: &str) -> Result<Vec<(String, String)>, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let list = v
        .get("Brands")
        .and_then(Value::as_array)
        .ok_or("no Brands")?;
    Ok(list
        .iter()
        .filter_map(|b| Some((id(b.get("BrandId")?)?, b.get("Name")?.as_str()?.to_string())))
        .collect())
}

/// SA's opening hours as one line ("24/7", or "Mon 06:00–22:00, …"), none when not given.
fn hours(s: &Value) -> Option<String> {
    let days = [
        ("MO", "MC", "Mon"),
        ("TO", "TC", "Tue"),
        ("WO", "WC", "Wed"),
        ("THO", "THC", "Thu"),
        ("FO", "FC", "Fri"),
        ("SO", "SC", "Sat"),
        ("SUO", "SUC", "Sun"),
    ];
    let mut parts = Vec::new();
    let mut all_day = true;
    for (o, c, d) in days {
        let (Some(o), Some(c)) = (
            s.get(o).and_then(Value::as_str),
            s.get(c).and_then(Value::as_str),
        ) else {
            return None;
        };
        if !(o.starts_with("00:00") && c.starts_with("23:59")) {
            all_day = false;
        }
        parts.push(format!(
            "{d} {}–{}",
            o.get(..5).unwrap_or(o),
            c.get(..5).unwrap_or(c)
        ));
    }
    Some(if all_day {
        "24/7".into()
    } else {
        parts.join(", ")
    })
}

/// Reads GetFullSiteDetails (minified: `S` id, `N` name, `A` address, `B` brand id, `Lat`, `Lng`).
pub fn sites(
    s: Scheme,
    json: &str,
    brand_names: &[(String, String)],
) -> Result<Vec<Station>, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let list = v.get("S").and_then(Value::as_array).ok_or("no S")?;
    Ok(list
        .iter()
        .filter_map(|x| {
            let sid = id(x.get("S")?)?;
            let brand_id = x.get("B").and_then(id).unwrap_or_default();
            let brand = brand_names
                .iter()
                .find(|(i, _)| *i == brand_id)
                .map(|(_, n)| n.clone())
                .unwrap_or_default();
            let lat = num(x.get("Lat")?)?;
            let lon = num(x.get("Lng")?)?;
            if !(-45.0..=-9.0).contains(&lat) || !(110.0..=155.0).contains(&lon) {
                return None;
            }
            Some(Station {
                id: format!("{}:{sid}", s.id),
                state: s.state.into(),
                brand,
                name: x
                    .get("N")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim()
                    .to_string(),
                address: x
                    .get("A")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim()
                    .to_string(),
                lat,
                lon,
                hours: hours(x),
            })
        })
        .collect())
}

/// Reads a UTC time without a zone ("2026-12-16T01:55:00") into ms.
pub(crate) fn utc_ms(s: &str) -> Option<i64> {
    let s = s.trim().trim_end_matches('Z');
    let dt: jiff::civil::DateTime = s.parse().ok()?;
    Some(
        dt.to_zoned(jiff::tz::TimeZone::UTC)
            .ok()?
            .timestamp()
            .as_millisecond(),
    )
}

/// Reads GetSitesPrices (`SitePrices`: `SiteId`, `FuelId`, `TransactionDateUtc`, `Price` in tenths, 9999 out).
pub fn prices(s: Scheme, json: &str, fuels: &[(String, Fuel)]) -> Result<Vec<Price>, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let list = v
        .get("SitePrices")
        .and_then(Value::as_array)
        .ok_or("no SitePrices")?;
    Ok(list
        .iter()
        .filter_map(|p| {
            let fid = id(p.get("FuelId")?)?;
            let fuel = fuels.iter().find(|(i, _)| *i == fid)?.1;
            let raw = num(p.get("Price")?)?;
            let out = (raw - OUT).abs() < 0.5;
            if !out && !(100.0..=9000.0).contains(&raw) {
                return None;
            }
            Some(Price {
                station: format!("{}:{}", s.id, id(p.get("SiteId")?)?),
                fuel,
                price: if out { 0 } else { raw.round() as i64 },
                at: utc_ms(p.get("TransactionDateUtc")?.as_str()?)?,
                day: Day::Today,
                out,
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TYPES: &str = include_str!("../../testdata/qld-fuel-types.json");
    const BRANDS: &str = include_str!("../../testdata/qld-brands.json");
    const SITES: &str = include_str!("../../testdata/qld-sites.json");
    const PRICES: &str = include_str!("../../testdata/qld-prices.json");
    const SA_SITES: &str = include_str!("../../testdata/sa-sites.json");

    #[test]
    fn queensland_reads() {
        let f = fuel_types(TYPES).unwrap();
        assert!(
            f.contains(&("2".into(), Fuel::U91))
                && f.contains(&("5".into(), Fuel::U95))
                && f.contains(&("8".into(), Fuel::U98))
        );
        assert!(
            f.contains(&("14".into(), Fuel::PremiumDiesel))
                && f.contains(&("3".into(), Fuel::Diesel))
        );
        assert!(!f.iter().any(|(i, _)| i == "21"), "OPAL left out");
        let b = brands(BRANDS).unwrap();
        let s = sites(QLD, SITES, &b).unwrap();
        assert_eq!(s.len(), 2, "a site with no position is left out");
        assert_eq!(s[0].id, "qld:61401234");
        assert_eq!(s[0].brand, "Puma Energy");
        assert_eq!(s[0].state, "QLD");
        let p = prices(QLD, PRICES, &f).unwrap();
        let u91 = p
            .iter()
            .find(|x| x.station == "qld:61401234" && x.fuel == Fuel::U91)
            .unwrap();
        assert_eq!(u91.price, 1969);
        assert_eq!(u91.at, utc_ms("2026-12-16T01:55:00").unwrap());
        let out = p.iter().find(|x| x.out).unwrap();
        assert_eq!(
            (out.station.as_str(), out.fuel, out.price),
            ("qld:61402222", Fuel::U91, 0)
        );
        assert!(
            !p.iter().any(|x| x.price > 9000),
            "nonsense prices left out"
        );
    }

    #[test]
    fn south_australia_reads_hours() {
        let s = sites(SA, SA_SITES, &[]).unwrap();
        assert_eq!(s[0].id, "sa:5001");
        assert_eq!(s[0].hours.as_deref(), Some("24/7"));
        assert!(s[1]
            .hours
            .as_deref()
            .unwrap()
            .starts_with("Mon 06:00–22:00"));
        assert!(sites(SA, "nope", &[]).is_err());
        assert!(prices(SA, "{}", &[]).is_err());
    }

    #[test]
    fn whole_state_calls_with_the_token() {
        let r = requests(QLD, " made-up ");
        assert_eq!(r[3].url, "https://fppdirectapi-prod.fuelpricesqld.com.au/Price/GetSitesPrices?countryId=21&geoRegionLevel=3&geoRegionId=1");
        assert_eq!(r[3].headers[0].1, "FPDAPI SubscriberToken=made-up");
        assert!(requests(SA, "t")[2].url.ends_with("geoRegionId=4"));
    }
}
