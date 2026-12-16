//! Refuel's own Settings pages (design handover §7), as `plenty-ui` pages, and each state's page on Fuel data.
//!
//! **Fuel data** (Declan's answer R2, replacing "Fuel prices by state"): one row a state, Victoria and the NT with
//! their limits said plainly; tapping one opens its page ([`StatePage`]): a short outline of what it gives, how often
//! prices update and its limits, then the step-by-step how-to and the key box, the official sign-up link and the
//! data credit. The same steps are on Plenty Connect's admin pages and the website.

use plenty_ui::settings::{ids, make, App, Export, Page, Row, Value};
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

/// Your cars.
pub const CARS: &str = "refuel_cars";
/// Fill-ups.
pub const FILLUPS: &str = "refuel_fillups";
/// Discounts.
pub const DISCOUNTS: &str = "refuel_discounts";
/// Fuels and chargers.
pub const FUELS: &str = "refuel_fuels";
/// Price alerts.
pub const ALERTS: &str = "refuel_alerts";
/// Map and list.
pub const MAP_LIST: &str = "refuel_map_list";
/// Trends and history.
pub const TRENDS: &str = "refuel_trends";
/// Charger maps.
pub const CHARGER_MAPS: &str = "refuel_charger_maps";
/// Charging networks.
pub const NETWORKS: &str = "refuel_networks";

/// The app, as Plenty Core's Settings sees it (§7.1): Refuel's own under three labels.
pub fn app() -> App {
    App {
        name: w("app_home_name"),
        description: w("rf_settings_line"),
        connect: true,
        other_sync: true,
        backups: true,
        bin: true,
        own: vec![
            make::section(
                Some(&w("rf_g_your_cars")),
                vec![
                    make::opens(&w("rf_set_cars"), "person", CARS),
                    make::opens(&w("rf_set_fillups"), "data", FILLUPS),
                    make::opens(&w("rf_set_discounts"), "flag", DISCOUNTS),
                ],
            ),
            make::section(
                Some(&w("rf_g_prices")),
                vec![
                    make::opens(&w("rf_set_fuels"), "star", FUELS),
                    make::opens(&w("rf_set_alerts"), "bell", ALERTS),
                    make::opens(&w("rf_map_and_list"), "place", MAP_LIST),
                    make::opens(&w("rf_set_trends"), "history", TRENDS),
                ],
            ),
            make::section(
                Some(&w("rf_g_where")),
                vec![
                    make::opens(&w("rf_fuel_data"), "key", FUEL_DATA),
                    make::opens(&w("rf_charger_maps"), "bolt", CHARGER_MAPS),
                ],
            ),
        ],
        notifications: true,
        permissions: true,
        advanced: false,
        help_page: Some("https://github.com/plentysoftware/plenty-refuel#help".into()),
        version: crate::VERSION.into(),
        home_assistant: false,
        widgets: Vec::new(),
        bottom_bar: true,
        // the PLENTYREFUEL1 file has no password yet and never carries the Plenty Connect details
        export: Export {
            password: false,
            connect: false,
        },
    }
}

/// Settings › Permissions: location (only while Refuel is open) and notifications, each Allowed or Not allowed;
/// tapping one asks for it (or opens Android's page once it's allowed).
pub fn permissions(location: bool, notifications: bool) -> Page {
    plenty_ui::settings::permissions(
        &[
            plenty_ui::settings::Need {
                id: "location",
                title: w("plenty_perm_location"),
                why: w("rf_perm_location_why"),
                allowed: location,
            },
            plenty_ui::settings::Need {
                id: "notifications",
                title: w("plenty_perm_notifications"),
                why: w("rf_perm_notifications_why"),
                allowed: notifications,
            },
        ],
        Vec::new(),
    )
}

/// The crates, projects and data About thanks, the sources' credits as their terms say, privacy last.
pub fn credits() -> Vec<String> {
    let mut v: Vec<String> = [
        "Plenty Core (GPL-3.0)",
        "Slint (GPL-3.0)",
        "MapLibre Native (BSD-2-Clause)",
        "jiff (MIT or Unlicense)",
        "serde and serde_json (MIT or Apache-2.0)",
        "csv (MIT or Unlicense)",
        "quick-xml (MIT)",
        "rusqlite and SQLite (MIT, public domain)",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    v.extend(crate::views::credits());
    v
}

/// What the list pages show: (title, line, value) a row.
#[derive(Debug, Clone, Default)]
pub struct Lists {
    /// The cars.
    pub cars: Vec<(String, String, bool)>,
    /// The discounts.
    pub discounts: Vec<(String, String)>,
    /// The alerts.
    pub alerts: Vec<(String, String)>,
    /// Fuel data's facts.
    pub sources: SourceFacts,
    /// Home and Work: (its name, shown in Home Assistant), none when not set.
    pub home: Option<(String, bool)>,
    /// Work.
    pub work: Option<(String, bool)>,
}

/// Map and list with Home and Work under it: where each is, and Show in Home Assistant (for Plenty Connect's
/// sensors; off by default).
pub fn map_and_list_with(s: &Settings, l: &Lists) -> Page {
    let mut p = map_and_list(s);
    let mut rows = Vec::new();
    for (label, place, set_id, key) in [
        ("rf_home", &l.home, "rf_set_home", "places.home_ha"),
        ("rf_work", &l.work, "rf_set_work", "places.work_ha"),
    ] {
        let value = place
            .as_ref()
            .map(|(n, _)| n.clone())
            .unwrap_or_else(|| w("rf_not_set"));
        rows.push(make::action(
            &w(label),
            Some(&w("rf_set_place_info")),
            set_id,
            Some(&value),
            false,
        ));
        if let Some((_, on)) = place {
            rows.push(make::toggle(
                &w("rf_show_in_ha"),
                Some(&w("rf_show_in_ha_info")),
                key,
                *on,
                None,
            ));
        }
    }
    p.sections
        .push(make::section(Some(&w("rf_home_and_work")), rows));
    p
}

fn toggle(s: &Settings, title: &str, key: &'static str, line: Option<&str>) -> Row {
    make::toggle(&w(title), None, key, s.bool(key), line.map(w).as_deref())
}

/// Settings › Your cars (§7.2).
pub fn cars(s: &Settings, l: &Lists) -> Page {
    let mut rows: Vec<Row> = l
        .cars
        .iter()
        .map(|(name, line, main)| {
            make::action(
                name,
                None,
                "rf_car",
                main.then(|| w("rf_main_car")).as_deref(),
                false,
            )
            .lined(line)
        })
        .collect();
    rows.push(make::action(
        &w("rf_add_car"),
        None,
        "rf_add_car",
        None,
        false,
    ));
    make::page(
        CARS,
        &w("rf_set_cars"),
        &w("rf_set_cars_line"),
        vec![
            make::section(None, rows),
            make::section(
                None,
                vec![toggle(
                    s,
                    "rf_switch_on_nearby",
                    "cars.switch_on_nearby",
                    None,
                )],
            ),
        ],
    )
}

/// Settings › Fill-ups (§7.3).
pub fn fillups(s: &Settings) -> Page {
    make::page(
        FILLUPS,
        &w("rf_set_fillups"),
        &w("rf_set_fillups_line"),
        vec![
            make::section(
                None,
                vec![
                    toggle(s, "rf_odometer", "fillups.odometer", None),
                    make::choice(
                        &w("rf_home_price"),
                        None,
                        "fillups.home_kwh_price",
                        [150, 200, 250, 300, 350, 400, 450]
                            .iter()
                            .map(|t| (Value::Int(*t), refuel::money::per_kwh(*t)))
                            .collect(),
                        Value::Int(s.num("fillups.home_kwh_price") as i64),
                    ),
                    toggle(s, "rf_remind_fillup", "fillups.remind", None),
                ],
            ),
            make::section(None, vec![make::note(&w("rf_fillups_footer"))]),
        ],
    )
}

/// Settings › Discounts (§7.4).
pub fn discounts(s: &Settings, l: &Lists) -> Page {
    let mut rows: Vec<Row> = l
        .discounts
        .iter()
        .map(|(name, line)| make::action(name, None, "rf_discount", None, false).lined(line))
        .collect();
    rows.push(make::action(
        &w("rf_add_discount"),
        None,
        "rf_add_discount",
        None,
        false,
    ));
    make::page(
        DISCOUNTS,
        &w("rf_set_discounts"),
        &w("rf_set_discounts_line"),
        vec![
            make::section(None, rows),
            make::section(
                None,
                vec![toggle(s, "rf_apply_discounts", "discounts.apply", None)],
            ),
        ],
    )
}

/// Settings › Fuels and chargers (§7.5): a star row each, then follow the main car.
pub fn fuels(s: &Settings) -> Page {
    let starred = s.list("fuels.starred");
    let star = |c: refuel::fuel::Choice| {
        let on = starred.contains(&c.code());
        make::action(
            &c.label(),
            None,
            "rf_star",
            Some(&w(if on { "rf_starred" } else { "rf_not_starred" })),
            false,
        )
    };
    let all = refuel::fuel::Choice::all();
    make::page(
        FUELS,
        &w("rf_set_fuels"),
        &w("rf_set_fuels_line"),
        vec![
            make::section(
                Some(&w("rf_section_fuel")),
                all.iter()
                    .filter(|c| !c.charging())
                    .map(|c| star(*c))
                    .collect(),
            ),
            make::section(
                Some(&w("rf_section_charging")),
                all.iter()
                    .filter(|c| c.charging())
                    .map(|c| star(*c))
                    .collect(),
            ),
            make::section(
                None,
                vec![
                    toggle(s, "rf_follow_main", "fuels.follow_main_car", None),
                    make::note(&w("rf_fuels_footer")),
                ],
            ),
        ],
    )
}

/// Settings › Price alerts (§7.6).
pub fn alerts(s: &Settings, l: &Lists) -> Page {
    let mut rows: Vec<Row> = l
        .alerts
        .iter()
        .map(|(name, line)| make::action(name, None, "rf_alert", None, false).lined(line))
        .collect();
    rows.push(make::action(
        &w("rf_add_alert"),
        None,
        "rf_add_alert",
        None,
        false,
    ));
    make::page(
        ALERTS,
        &w("rf_set_alerts"),
        &w("rf_set_alerts_line"),
        vec![
            make::section(None, rows),
            make::section(
                None,
                vec![
                    make::choice(
                        &w("rf_check_every"),
                        None,
                        "alerts.interval",
                        [15, 30, 60, 180]
                            .iter()
                            .map(|m| (Value::Int(*m), plenty_ui::settings::interval_name(*m)))
                            .collect(),
                        Value::Int(s.num("alerts.interval") as i64),
                    ),
                    make::choice(
                        &w("rf_quiet_hours"),
                        None,
                        "alerts.quiet",
                        vec![
                            (Value::Text(String::new()), w("rf_off")),
                            (Value::Text("22:00-06:00".into()), w("rf_quiet_10_6")),
                            (Value::Text("21:00-07:00".into()), w("rf_quiet_9_7")),
                            (Value::Text("23:00-07:00".into()), w("rf_quiet_11_7")),
                        ],
                        Value::Text(s.text("alerts.quiet")),
                    ),
                ],
            ),
        ],
    )
}

/// Settings › Trends and history (§7.8).
pub fn trends(s: &Settings) -> Page {
    make::page(
        TRENDS,
        &w("rf_set_trends"),
        &w("rf_set_trends_line"),
        vec![make::section(
            None,
            vec![
                make::choice(
                    &w("rf_keep_history"),
                    None,
                    "history.phone_months",
                    vec![
                        (Value::Text("1".into()), w("rf_1_month")),
                        (Value::Text("3".into()), w("rf_3_months")),
                        (Value::Text("12".into()), w("rf_12_months")),
                        (Value::Text("forever".into()), w("rf_until_delete")),
                    ],
                    Value::Text(s.text("history.phone_months")),
                ),
                make::choice(
                    &w("rf_trends_area"),
                    None,
                    "trends.area",
                    vec![
                        (Value::Text("home".into()), w("rf_home")),
                        (Value::Text("work".into()), w("rf_work")),
                    ],
                    Value::Text(s.text("trends.area")),
                ),
                toggle(s, "rf_wa_tomorrow", "trends.wa_tomorrow", None),
            ],
        )],
    )
}

/// Settings › Notifications (§7.11): a switch each, then Android's own page.
pub fn notifications(s: &Settings) -> Page {
    make::page(
        ids::NOTIFICATIONS,
        &w("plenty_section_notifications"),
        &w("rf_notif_line"),
        vec![make::section(
            None,
            vec![
                toggle(s, "rf_n_alerts", "notify.alerts", None),
                toggle(s, "rf_n_big", "notify.big_changes", None),
                toggle(s, "rf_n_wa", "notify.wa_tomorrow", None),
                toggle(s, "rf_n_source", "notify.source_problem", None),
                toggle(s, "rf_n_fillup", "notify.fillup_reminder", None),
                make::action(
                    &w("plenty_notifications_system"),
                    Some(&w("plenty_notifications_system_info")),
                    "android_notifications",
                    None,
                    false,
                ),
            ],
        )],
    )
}

/// Charging networks (§7.10): none share an open list yet.
pub fn networks() -> Page {
    make::page(
        NETWORKS,
        &w("rf_networks"),
        &w("rf_networks_line"),
        vec![make::section(
            None,
            vec![make::note(&w("rf_networks_none"))],
        )],
    )
}

/// Refuel's own pages (and Notifications), or None for Plenty Core's.
pub fn own_page(id: &str, s: &Settings, l: &Lists) -> Option<Page> {
    Some(match id {
        CARS => cars(s, l),
        FILLUPS => fillups(s),
        DISCOUNTS => discounts(s, l),
        FUELS => fuels(s),
        ALERTS => alerts(s, l),
        MAP_LIST => map_and_list_with(s, l),
        TRENDS => trends(s),
        FUEL_DATA => fuel_data(s, &l.sources),
        CHARGER_MAPS => charger_maps(s),
        NETWORKS => networks(),
        ids::NOTIFICATIONS => notifications(s),
        _ => return None,
    })
}

/// Keeps a setting from a Settings row; false when it isn't Refuel's.
pub fn set(s: &mut Settings, key: &str, v: &Value) -> bool {
    if !refuel::settings::defaults().contains_key(key) {
        return false;
    }
    let json = match v {
        Value::Bool(b) => serde_json::Value::Bool(*b),
        Value::Int(i) => serde_json::Value::from(*i),
        Value::Text(t) => serde_json::Value::String(t.clone()),
    };
    s.set(key, json);
    true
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
    fn own_pages_build_and_settings_keep() {
        let mut s = Settings::default();
        let l = Lists {
            cars: vec![("Family EV".into(), "Electric · 77 kWh".into(), true)],
            ..Lists::default()
        };
        for id in [
            CARS,
            FILLUPS,
            DISCOUNTS,
            FUELS,
            ALERTS,
            MAP_LIST,
            TRENDS,
            FUEL_DATA,
            CHARGER_MAPS,
            NETWORKS,
            ids::NOTIFICATIONS,
        ] {
            assert!(own_page(id, &s, &l).is_some(), "{id}");
        }
        assert!(own_page(ids::ABOUT, &s, &l).is_none());
        assert_eq!(cars(&s, &l).sections[0].rows.len(), 2);
        let with_home = Lists {
            home: Some(("Home".into(), false)),
            ..Lists::default()
        };
        let p = map_and_list_with(&s, &with_home);
        assert_eq!(
            p.sections.last().unwrap().rows.len(),
            3,
            "Home, its switch, Work"
        );
        assert!(set(&mut s, "list.radius_km", &Value::Int(10)));
        assert_eq!(s.num("list.radius_km"), 10.0);
        assert!(!set(&mut s, "plenty_theme", &Value::Int(1)));
        assert_eq!(app().own.len(), 3);
        assert!(credits().iter().any(|c| c.contains("Queensland")));
    }

    #[test]
    fn permissions_lists_location_and_notifications() {
        let p = permissions(false, true);
        assert_eq!(p.id, ids::PERMISSIONS);
        let ids: Vec<&str> = p.sections[0]
            .rows
            .iter()
            .filter_map(|r| match r {
                Row::Action { id, .. } => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(ids, ["location", "notifications"]);
    }

    #[test]
    fn your_data_says_only_what_the_file_has() {
        // no password and no Plenty Connect details in Refuel's file (the Pixel check, 17 Dec 2026)
        let notes = |p: Page| -> String {
            p.sections
                .iter()
                .flat_map(|s| &s.rows)
                .map(|r| match r {
                    Row::Note { text } => text.clone(),
                    Row::Action { info, .. } => info.clone().unwrap_or_default(),
                    _ => String::new(),
                })
                .collect()
        };
        let a = app();
        let all = notes(plenty_ui::settings::move_page_offering(
            &a.name, true, a.connect, a.export,
        )) + &notes(plenty_ui::settings::your_data_offering(vec![], a.export));
        assert!(!all.contains("password"), "{all}");
        assert!(!all.contains("Plenty Connect details"), "{all}");
    }

    #[test]
    fn other_pages_read_the_settings() {
        assert_eq!(charger_maps(&Settings::default()).sections[0].rows.len(), 5);
        assert_eq!(map_and_list(&Settings::default()).sections[0].rows.len(), 7);
    }
}
