//! Plenty Refuel's engine: everything the app knows and works out, without screens or a phone, so it's all tested
//! on a computer. Times are ms since 1970 (UTC); money is whole (tenths of a cent a litre or kWh, then cents).
//!
//! **The privacy line** (design handover §1.5): the person's location never leaves the phone. Every outside source
//! is asked for a whole state or a fixed 0.5° grid square ([`geo::Square`]); [`sources`] has the test.
//!
//! - [`money`]: tenths of a cent, cents, rounding half up, how money and prices are shown (§8.1).
//! - [`fuel`]: fuels, plugs and the fuel bar's choices, starred ones and Other (§5.1).
//! - [`model`]: the records in the `refuel` collection, unknown fields kept (§9.2).
//! - [`geo`]: distances, the fixed grid squares, which states are near (§8.9).
//! - [`sums`]: fill-up cost, worth the drive, charge time and cost with the worked example (§8.2 to §8.4).
//! - [`fillups`]: L/100 km, kWh/100 km, cost per km, this month (§8.5).
//! - [`prices`]: stations, freshness, Victoria's yesterday, WA's tomorrow, out of stock, discounts, the Nearby list
//!   with Cheapest and Closest (§8.6, §8.7).
//! - [`chargers`]: charger sites merged across sources, plugs that fit, Nearby charging (§8.4, §8.9).
//! - [`budget`]: the NSW call budget on Plenty Core's call budget helper (§8.10).
//! - [`history`]: only changes kept, Trends' days and brands (§8.11).
//! - [`alerts`]: alerts that fire once a drop and re-arm, quiet hours (§8.12).
//! - [`export`]: fill-ups CSV both ways and the `PLENTYREFUEL1:` file (§9.6).
//! - [`settings`]: every key, its default, what stays on this phone (§7).
//! - [`sources`]: every state's and charger source's requests and parsers, Settings › Fuel data's how-tos (R2, R3).
//! - [`words`]: every word a person sees.

#![recursion_limit = "256"]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod alerts;
pub mod budget;
pub mod chargers;
pub mod export;
pub mod fillups;
pub mod find;
pub mod fuel;
pub mod geo;
pub mod history;
pub mod model;
pub mod money;
pub mod prices;
pub mod settings;
pub mod sources;
pub mod sums;
pub mod words;

/// The app's ID.
pub const APP_ID: &str = "org.plentysoftware.refuel";
/// The app's key (Plenty Connect, backups, the Keystore).
pub const APP_KEY: &str = "refuel";
