//! Where prices and chargers come from (design handover §8.8, §8.9; Declan's answers R2 and R3, 16 December 2026),
//! with every endpoint, key, update time and limit checked against each source's official pages on 16 December
//! 2026 (the outline lists the pages). Each source builds its requests here and reads its answers here; the phone
//! (or Plenty Connect) only sends them. Saved sample answers in `testdata/` test every parser; nothing here goes
//! online.
//!
//! **The privacy line:** a request to an outside source names a whole state, or a fixed 0.5° grid square
//! ([`crate::geo::Square`]), never the person's position. [`Request::position_free`] is the test for it.

pub mod gov;
pub mod informed;
pub mod nsw;
pub mod ocm;
pub mod osm;
pub mod vic;
pub mod wa;

use crate::geo::State;

/// One request to an outside source.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    /// GET or POST.
    pub method: &'static str,
    /// The whole address.
    pub url: String,
    /// Headers (keys go here, never in a log).
    pub headers: Vec<(String, String)>,
}

impl Request {
    /// A GET.
    pub fn get(url: String, headers: Vec<(String, String)>) -> Request {
        Request {
            method: "GET",
            url,
            headers,
        }
    }

    /// Whether the address carries no position finer than the fixed grid: every decimal number in it with a
    /// fraction is a whole multiple of 0.5°.
    pub fn position_free(&self) -> bool {
        let mut num = String::new();
        let mut ok = true;
        let flush = |num: &mut String, ok: &mut bool| {
            if num.contains('.') {
                if let Ok(v) = num.trim_start_matches('-').parse::<f64>() {
                    if !crate::geo::on_grid(v) {
                        *ok = false;
                    }
                }
            }
            num.clear();
        };
        for c in self.url.chars() {
            if c.is_ascii_digit() || c == '.' || (c == '-' && num.is_empty()) {
                num.push(c);
            } else {
                flush(&mut num, &mut ok);
            }
        }
        flush(&mut num, &mut ok);
        ok
    }
}

/// States whose key may only be set on the household's Plenty Connect server, never on a phone. **The one switch**
/// for Declan's answer to the QLD and SA question (outline §11 Q1): add `"qld"` and `"sa"` here to make them
/// server-only. Empty: every person may add their own key on their own phone (built, 16 December 2026).
pub const SERVER_ONLY: &[&str] = &[];

/// Whether this phone may hold its own key for a source.
pub fn phone_key_allowed(id: &str) -> bool {
    phone_key_allowed_in(id, SERVER_ONLY)
}

/// [`phone_key_allowed`] with a given server-only list (for tests).
pub fn phone_key_allowed_in(id: &str, server_only: &[&str]) -> bool {
    !server_only.contains(&id)
}

/// How a state shares its prices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// No key: anyone may read it (WA).
    Open,
    /// A token pasted in (QLD, SA).
    Token,
    /// A key and a secret (NSW).
    KeyAndSecret,
    /// A consumer ID (Victoria).
    ConsumerId,
    /// Not offered to apps (NT).
    NotOffered,
}

/// A fuel price source, as Settings › Fuel data lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct FuelSource {
    /// Its id (`qld`, `nsw`, `wa`, `sa`, `vic`, `nt`): the setting `online.<id>` and the Keystore alias
    /// `sources.<id>.key`.
    pub id: &'static str,
    /// The states it covers.
    pub states: &'static [State],
    /// How it's reached.
    pub access: Access,
    /// Its row's name (a word key).
    pub name: &'static str,
    /// What it gives, how often and its limits, in plain words (word keys, shown on the state's page).
    pub outline: &'static [&'static str],
    /// The how-to, step by step (word keys).
    pub steps: &'static [&'static str],
    /// The official sign-up page.
    pub signup: &'static str,
    /// The official page to report a wrong price (§8.8).
    pub report: &'static str,
    /// The data credit the source's terms ask for (a word key).
    pub credit: &'static str,
    /// The address on Privacy and security › Going online.
    pub host: &'static str,
}

/// Every state's source, in Settings › Fuel data's order (Queensland first: Declan's state).
pub fn fuel_sources() -> Vec<FuelSource> {
    vec![
        FuelSource {
            id: "qld",
            states: &[State::Qld],
            access: Access::Token,
            name: "rf_src_qld",
            outline: &["rf_qld_gives", "rf_qld_often", "rf_qld_limits"],
            steps: &["rf_qld_step1", "rf_qld_step2", "rf_qld_step3", "rf_qld_step4", "rf_qld_step5"],
            signup: "https://www.fuelpricesqld.com.au/",
            report: "https://notify-fuel-prices.treasury.qld.gov.au/",
            credit: "rf_credit_qld",
            host: "fppdirectapi-prod.fuelpricesqld.com.au",
        },
        FuelSource {
            id: "nsw",
            states: &[State::Nsw, State::Act, State::Tas],
            access: Access::KeyAndSecret,
            name: "rf_src_nsw",
            outline: &["rf_nsw_gives", "rf_nsw_often", "rf_nsw_limits"],
            steps: &["rf_nsw_step1", "rf_nsw_step2", "rf_nsw_step3", "rf_nsw_step4", "rf_nsw_step5", "rf_nsw_step6"],
            signup: "https://api.nsw.gov.au/Product/Index/22",
            report: "https://www.service.nsw.gov.au/transaction/report-fuel-price-mismatch",
            credit: "rf_credit_nsw",
            host: "api.onegov.nsw.gov.au",
        },
        FuelSource {
            id: "wa",
            states: &[State::Wa],
            access: Access::Open,
            name: "rf_src_wa",
            outline: &["rf_wa_gives", "rf_wa_often", "rf_wa_limits"],
            steps: &["rf_wa_step1"],
            signup: "https://www.fuelwatch.wa.gov.au/",
            report: "https://www.fuelwatch.wa.gov.au/contact",
            credit: "rf_credit_wa",
            host: "www.fuelwatch.wa.gov.au",
        },
        FuelSource {
            id: "sa",
            states: &[State::Sa],
            access: Access::Token,
            name: "rf_src_sa",
            outline: &["rf_sa_gives", "rf_sa_often", "rf_sa_limits"],
            steps: &["rf_sa_step1", "rf_sa_step2", "rf_sa_step3", "rf_sa_step4"],
            signup: "https://www.safuelpricinginformation.com.au/publishers.html",
            report: "https://forms.sa.gov.au/#/form/6029c6a9ad9c5a1dd463e6db",
            credit: "rf_credit_sa",
            host: "fppdirectapi-prod.safuelpricinginformation.com.au",
        },
        FuelSource {
            id: "vic",
            states: &[State::Vic],
            access: Access::ConsumerId,
            name: "rf_src_vic",
            outline: &["rf_vic_gives", "rf_vic_often", "rf_vic_limits"],
            steps: &["rf_vic_step1", "rf_vic_step2", "rf_vic_step3", "rf_vic_step4"],
            signup: "https://service.vic.gov.au/find-services/transport-and-driving/servo-saver/help-centre/servo-saver-public-api",
            report: "https://www.consumer.vic.gov.au/consumers-and-businesses/products-and-services/mandatory-fuel-price-reporting",
            credit: "rf_credit_vic",
            host: "api.fuel.service.vic.gov.au",
        },
        FuelSource {
            id: "nt",
            states: &[State::Nt],
            access: Access::NotOffered,
            name: "rf_src_nt",
            outline: &["rf_nt_gives"],
            steps: &[],
            signup: "https://myfuelnt.nt.gov.au/",
            report: "https://myfuelnt.nt.gov.au/Home/About",
            credit: "rf_credit_nt",
            host: "",
        },
    ]
}

/// The source that covers a state.
pub fn for_state(s: State) -> Option<FuelSource> {
    fuel_sources().into_iter().find(|f| f.states.contains(&s))
}

/// The row's status on Settings › Fuel data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Prices come in.
    Live,
    /// Prices come from the household's server.
    Server,
    /// A key is needed.
    AddKey,
    /// Turned off under Going online.
    Off,
    /// Not offered to apps.
    NotOffered,
    /// The last try failed.
    Problem,
}

/// Works out a row's status.
pub fn status(
    src: &FuelSource,
    has_key: bool,
    on: bool,
    from_server: bool,
    failing: bool,
) -> Status {
    if src.access == Access::NotOffered {
        Status::NotOffered
    } else if from_server {
        Status::Server
    } else if !on {
        Status::Off
    } else if src.access != Access::Open && !has_key {
        Status::AddKey
    } else if failing {
        Status::Problem
    } else {
        Status::Live
    }
}

/// The status's words ("Live", "Add a key", "Not offered").
pub fn status_words(s: Status) -> String {
    crate::words::w(match s {
        Status::Live => "rf_status_live",
        Status::Server => "rf_status_server",
        Status::AddKey => "rf_status_add_key",
        Status::Off => "rf_status_off",
        Status::NotOffered => "rf_status_not_offered",
        Status::Problem => "rf_status_problem",
    })
}

/// Reads a JSON number that may come as a number or as words ("1356.0", 1356).
pub(crate) fn num(v: &serde_json::Value) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
}

/// Reads an id that may be a number or words.
pub(crate) fn id(v: &serde_json::Value) -> Option<String> {
    match v {
        serde_json::Value::String(s) if !s.is_empty() => Some(s.clone()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::Square;

    #[test]
    fn every_state_has_a_source_with_its_how_to_and_report_page() {
        for s in State::ALL {
            let src = for_state(s).unwrap();
            assert!(
                src.report.starts_with("https://") || src.report.starts_with("http://"),
                "{}",
                src.id
            );
            for k in src.outline.iter().chain(src.steps) {
                assert!(crate::words::has(k), "missing words {k}");
            }
            assert!(crate::words::has(src.name) && crate::words::has(src.credit));
            if src.access != Access::NotOffered {
                assert!(!src.steps.is_empty());
            }
        }
        assert_eq!(fuel_sources()[0].id, "qld", "Queensland first");
    }

    #[test]
    fn statuses() {
        let qld = for_state(State::Qld).unwrap();
        let wa = for_state(State::Wa).unwrap();
        let nt = for_state(State::Nt).unwrap();
        assert_eq!(status(&qld, false, true, false, false), Status::AddKey);
        assert_eq!(status(&qld, true, true, false, false), Status::Live);
        assert_eq!(status(&qld, false, true, true, false), Status::Server);
        assert_eq!(
            status(&wa, false, true, false, false),
            Status::Live,
            "WA needs no key"
        );
        assert_eq!(status(&wa, false, false, false, false), Status::Off);
        assert_eq!(status(&nt, true, true, false, false), Status::NotOffered);
        assert_eq!(status_words(Status::AddKey), "Add a key");
    }

    /// The privacy test (handover §14): no request to any outside source carries a position finer than the fixed
    /// grid square, wherever the person is.
    #[test]
    fn no_request_carries_the_persons_position() {
        let me = (-19.259_123, 146.816_987);
        let mut all: Vec<Request> = Vec::new();
        for sq in Square::around(me.0, me.1, 20.0) {
            all.push(osm::request(sq));
            all.push(ocm::request(sq, "made-up-key"));
        }
        all.extend(informed::requests(informed::QLD, "made-up-token"));
        all.extend(informed::requests(informed::SA, "made-up-token"));
        all.push(nsw::token_request("k", "s"));
        all.extend(nsw::requests(
            "k",
            "t",
            "17/12/2026 09:05:00 AM",
            "id-1",
            true,
        ));
        all.extend(wa::requests());
        all.extend(vic::requests("made-up-id", "a-uuid"));
        all.extend(gov::requests());
        assert!(all.len() > 20);
        for r in &all {
            assert!(r.position_free(), "{} sends a position", r.url);
            assert!(!r.url.contains("19.259") && !r.url.contains("146.816"));
        }
        let leaky = Request::get(
            "https://x.example/?lat=-19.2591&lon=146.8169".into(),
            vec![],
        );
        assert!(!leaky.position_free(), "the test catches a leak");
    }
}
