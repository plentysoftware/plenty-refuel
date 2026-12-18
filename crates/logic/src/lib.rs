//! Plenty Refuel's app logic, with no screens: what the Slint app (`crates/app`) and the shell's background work use.
//!
//! - [`pages`]: Refuel's own Settings pages (handover §7), with **Fuel data** as Declan's answer R2 asks: every
//!   state, each with what it gives, how often, its limits, and the step-by-step how-to above its key box.
//! - [`plan`]: which sources this phone asks on a refresh, and which it leaves to the household's server.
//! - [`phone::Phone`]: everything the logic asks of the phone (the shell on Android, a fake in tests).
//! - [`keep`]: what's kept: the store (collection `refuel`), the settings file, the app's state and the caches.
//! - [`act`]: the changes people make, Undo and the bin.
//! - [`refresh`]: a refresh: the sources due, the history, the NSW budget, alerts and big changes.
//! - [`views`]: what each screen shows.
//! - [`server`]: the household's server's prices and chargers (`refuel-prices`, `refuel-chargers`).
//! - [`sync`]: Plenty Connect's round; [`devices`]: Other ways to sync; [`data`]: Your data and Backups.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod act;
pub mod data;
pub mod devices;
pub mod keep;
pub mod pages;
pub mod phone;
pub mod plan;
pub mod refresh;
pub mod server;
pub mod sync;
pub mod views;

/// The app colour (handover §3): ocean blue.
pub const BAR: u32 = 0x164E7A;
/// The accent: orange.
pub const ACCENT: u32 = 0xFF8A3D;
/// The app's key (Plenty Connect, backups, the Keystore key).
pub const APP: &str = refuel::APP_KEY;
/// The app's ID.
pub const APP_ID: &str = refuel::APP_ID;
/// The version.
pub const VERSION: &str = "0.22.0";

/// Plenty Core's backups, for Transfer between devices' Send to a device nearby (`lan`).
pub use plenty_backup;

/// A word: Refuel's own, else Plenty Core's.
pub fn w(key: &str) -> String {
    if refuel::words::has(key) {
        refuel::words::w(key)
    } else {
        plenty_ui::words::word(key).to_string()
    }
}

/// A word with its blanks filled (`%1$s`…).
pub fn fill(key: &str, args: &[&str]) -> String {
    let mut s = w(key);
    for (i, a) in args.iter().enumerate() {
        s = s.replace(&format!("%{}$s", i + 1), a);
    }
    s
}
