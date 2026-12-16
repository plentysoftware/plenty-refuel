//! Refuel's own Settings pages (design handover §7), as `plenty-ui` pages, and each state's page on Fuel data.
//!
//! **Fuel data** (Declan's answer R2, replacing "Fuel prices by state"): one row a state, Victoria and the NT with
//! their limits said plainly; tapping one opens its page ([`StatePage`]): a short outline of what it gives, how often
//! prices update and its limits, then the step-by-step how-to and the key box, the official sign-up link and the
//! data credit. The same steps are on Plenty Connect's admin pages and the website.

use plenty_ui::settings::{make, Page, Row, Value};
use refuel::settings::Settings;
use refuel::sources::{fuel_sources, status, status_words, Access, FuelSource};

use crate::w;

/// The Fuel data page's id.
pub const FUEL_DATA: &str = "refuel_fuel_data";
/// A state's page id ("refuel_state_qld").
pub fn state_page_id(id: &str) -> String {
    format!("refuel_state_{id}")
}

/// What Fuel data knows about each source now.
#[derive(Debug, Clone, Default)]
pub struct SourceFacts {
    /// Sources with a key on this phone.
    pub keys: Vec<String>,
    /// States the household's server has.
    pub server_has: Vec<String>,
    /// Sources whose last try failed.
    pub failing: Vec<String>,
    /// NSW's budget line, when there is one.
    pub nsw_line: Option<String>,
}

/// The line under a state's row: its limits said plainly.
fn row_line(src: &FuelSource, f: &SourceFacts) -> String {
    match src.id {
        "vic" => w("rf_fuel_data_vic_line"),
        "nt" => w("rf_fuel_data_nt_line"),
        "wa" => w("rf_fuel_data_wa_line"),
        "nsw" => f
            .nsw_line
            .clone()
            .unwrap_or_else(|| w("rf_fuel_data_nsw_line")),
        _ if f.server_has.iter().any(|s| s == src.id) => w("rf_fuel_data_server_key"),
        _ if f.keys.iter().any(|s| s == src.id) => w("rf_fuel_data_phone_key"),
        _ => w("rf_fuel_data_add_line"),
    }
}

/// Settings › Fuel data.
pub fn fuel_data(s: &Settings, f: &SourceFacts) -> Page {
    let rows: Vec<Row> = fuel_sources()
        .iter()
        .map(|src| {
            let on = s.bool(&format!("online.{}", src.id)) || src.access == Access::NotOffered;
            let st = status(
                src,
                f.keys.iter().any(|k| k == src.id),
                on,
                f.server_has.iter().any(|k| k == src.id),
                f.failing.iter().any(|k| k == src.id),
            );
            Row::Page {
                title: w(src.name),
                icon: "key",
                page: state_page_id(src.id),
                summary: Some(format!("{} · {}", status_words(st), row_line(src, f))),
            }
        })
        .collect();
    let refresh = make::choice(
        &w("rf_refresh_every"),
        Some(&w("rf_refresh_every_info")),
        "sources.refresh",
        [15, 30, 60]
            .iter()
            .map(|m| (Value::Int(*m), plenty_ui::settings::interval_name(*m)))
            .collect(),
        Value::Int(s.num("sources.refresh") as i64),
    );
    let wifi = make::toggle(
        &w("rf_wifi_only"),
        None,
        "sources.wifi_only",
        s.bool("sources.wifi_only"),
        None,
    );
    make::page(
        FUEL_DATA,
        &w("rf_fuel_data"),
        &w("rf_fuel_data_line"),
        vec![
            make::section(None, rows),
            make::section(None, vec![refresh, wifi]),
            make::section(
                None,
                vec![Row::Note {
                    text: w("rf_fuel_data_footer"),
                }],
            ),
        ],
    )
}

/// One state's page (picture S10, with R2's outline and how-to): drawn by the app's key screen.
#[derive(Debug, Clone, PartialEq)]
pub struct StatePage {
    /// The source's id.
    pub id: String,
    /// The title ("Queensland").
    pub title: String,
    /// What it gives, how often, its limits.
    pub outline: Vec<String>,
    /// The how-to, step by step.
    pub steps: Vec<String>,
    /// The official sign-up page, and the link's words.
    pub signup: (String, String),
    /// The boxes to fill in (their labels): none for WA and the NT, two for NSW (key and secret).
    pub fields: Vec<String>,
    /// The data credit.
    pub credit: String,
    /// Recommends the household's server (QLD and SA ask for server-to-server calls).
    pub server_note: Option<String>,
}

/// A state's page.
pub fn state_page(id: &str) -> Option<StatePage> {
    state_page_with(id, refuel::sources::SERVER_ONLY)
}

/// [`state_page`] with a given server-only list: a server-only state has no key box on the phone, and says its key
/// goes on the household's Plenty Connect server.
pub fn state_page_with(id: &str, server_only: &[&str]) -> Option<StatePage> {
    let src = fuel_sources().into_iter().find(|s| s.id == id)?;
    let phone = refuel::sources::phone_key_allowed_in(src.id, server_only);
    let fields = if !phone {
        Vec::new()
    } else {
        match src.access {
            Access::Token => vec![w("rf_field_token")],
            Access::KeyAndSecret => vec![w("rf_field_key"), w("rf_field_secret")],
            Access::ConsumerId => vec![w("rf_field_consumer_id")],
            Access::Open | Access::NotOffered => Vec::new(),
        }
    };
    Some(StatePage {
        id: src.id.into(),
        title: w(src.name),
        outline: src.outline.iter().map(|k| w(k)).collect(),
        steps: src.steps.iter().map(|k| w(k)).collect(),
        signup: (
            src.signup.into(),
            w(if src.access == Access::NotOffered {
                "rf_open_myfuel"
            } else {
                "rf_open_signup"
            }),
        ),
        fields,
        credit: w(src.credit),
        server_note: if phone {
            matches!(src.id, "qld" | "sa").then(|| w("rf_server_note"))
        } else {
            Some(w("rf_server_only_note"))
        },
    })
}

/// Settings › Charger maps (§7.10).
pub fn charger_maps(s: &Settings) -> Page {
    let t = |title: &str, key: &'static str, line: &str| {
        make::toggle(&w(title), None, key, s.bool(key), Some(&w(line)))
    };
    make::page(
        "refuel_charger_maps",
        &w("rf_charger_maps"),
        &w("rf_charger_maps_line"),
        vec![
            make::section(
                None,
                vec![
                    t("rf_name_osm", "chargers.osm", "rf_osm_line"),
                    t("rf_name_ocm", "chargers.ocm", "rf_ocm_line"),
                    t("rf_gov_lists", "chargers.gov", "rf_gov_line"),
                    make::opens(&w("rf_networks"), "link", "refuel_networks"),
                    make::choice(
                        &w("rf_chargers_refresh"),
                        None,
                        "chargers.refresh",
                        vec![
                            (Value::Text("day".into()), w("rf_every_day")),
                            (Value::Text("week".into()), w("rf_every_week")),
                            (Value::Text("month".into()), w("rf_every_month")),
                        ],
                        Value::Text(s.text("chargers.refresh")),
                    ),
                ],
            ),
            make::section(
                None,
                vec![Row::Note {
                    text: w("rf_chargers_footer"),
                }],
            ),
        ],
    )
}

/// Settings › Map and list (§7.7).
pub fn map_and_list(s: &Settings) -> Page {
    let text = |k: &str| Value::Text(s.text(k));
    make::page(
        "refuel_map_list",
        &w("rf_map_and_list"),
        &w("rf_map_and_list_line"),
        vec![make::section(
            None,
            vec![
                make::choice(
                    &w("rf_opens_on"),
                    None,
                    "list.opens_on",
                    vec![
                        (Value::Text("map".into()), w("rf_tab_map")),
                        (Value::Text("nearby".into()), w("rf_tab_nearby")),
                    ],
                    text("list.opens_on"),
                ),
                make::choice(
                    &w("rf_search_within"),
                    None,
                    "list.radius_km",
                    [2, 5, 10, 20]
                        .iter()
                        .map(|k| (Value::Int(*k), format!("{k} km")))
                        .collect(),
                    Value::Int(s.num("list.radius_km") as i64),
                ),
                make::choice(
                    &w("rf_nearby_sorts_by"),
                    None,
                    "list.sort",
                    vec![
                        (Value::Text("price".into()), w("rf_sort_price")),
                        (Value::Text("distance".into()), w("rf_sort_distance")),
                        (Value::Text("fill_cost".into()), w("rf_sort_fill")),
                        (Value::Text("updated".into()), w("rf_sort_updated")),
                    ],
                    text("list.sort"),
                ),
                make::choice(
                    &w("rf_map_style"),
                    None,
                    "map.style",
                    vec![
                        (Value::Text("theme".into()), w("rf_follows_theme")),
                        (Value::Text("light".into()), w("rf_light")),
                        (Value::Text("dark".into()), w("rf_dark")),
                    ],
                    text("map.style"),
                ),
                make::toggle(
                    &w("rf_show_closed"),
                    None,
                    "list.show_closed",
                    s.bool("list.show_closed"),
                    None,
                ),
                make::toggle(
                    &w("rf_show_out"),
                    None,
                    "list.show_out_of_stock",
                    s.bool("list.show_out_of_stock"),
                    None,
                ),
                make::toggle(
                    &w("rf_worth_setting"),
                    None,
                    "list.worth_the_drive",
                    s.bool("list.worth_the_drive"),
                    None,
                ),
            ],
        )],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuel_data_lists_every_state_with_its_limits() {
        let p = fuel_data(
            &Settings::default(),
            &SourceFacts {
                keys: vec!["qld".into()],
                ..SourceFacts::default()
            },
        );
        let rows = &p.sections[0].rows;
        assert_eq!(rows.len(), 6);
        let summary = |i: usize| match &rows[i] {
            Row::Page {
                summary: Some(s), ..
            } => s.clone(),
            _ => String::new(),
        };
        assert!(summary(0).starts_with("Live · Key on this phone"));
        assert!(summary(2).contains("no key needed"));
        assert!(
            summary(4).contains("Yesterday's prices"),
            "Victoria's limit said plainly"
        );
        assert!(summary(5).starts_with("Not offered"));
    }

    #[test]
    fn each_state_page_has_its_how_to() {
        let qld = state_page("qld").unwrap();
        assert_eq!(qld.title, "Queensland");
        assert!(qld.steps.len() >= 4 && qld.outline.len() == 3);
        assert_eq!(qld.fields.len(), 1);
        assert!(qld.server_note.is_some());
        assert_eq!(state_page("nsw").unwrap().fields.len(), 2);
        assert!(state_page("wa").unwrap().fields.is_empty());
        assert!(state_page("nt").unwrap().steps.is_empty());
        assert!(state_page("xx").is_none());
        let only = state_page_with("qld", &["qld"]).unwrap();
        assert!(only.fields.is_empty() && only.server_note.unwrap().contains("server"));
        for id in ["qld", "nsw", "wa", "sa", "vic", "nt"] {
            let p = state_page(id).unwrap();
            assert!(!p.credit.starts_with("rf_") && p.signup.0.starts_with("https://"));
        }
    }

    #[test]
    fn other_pages_read_the_settings() {
        assert_eq!(charger_maps(&Settings::default()).sections[0].rows.len(), 5);
        assert_eq!(map_and_list(&Settings::default()).sections[0].rows.len(), 7);
    }
}
