//! Plenty Refuel's app logic, with no screens: what the Slint app (`crates/app`) and the shell's background work use.
//!
//! - [`pages`]: Refuel's own Settings pages (handover §7), with **Fuel data** as Declan's answer R2 asks: every
//!   state, each with what it gives, how often, its limits, and the step-by-step how-to above its key box.
//! - [`plan`]: which sources this phone asks on a refresh, and which it leaves to the household's server.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod pages;
pub mod plan;

/// The app colour (handover §3): ocean blue.
pub const BAR: u32 = 0x164E7A;
/// The accent: orange.
pub const ACCENT: u32 = 0xFF8A3D;
/// The version.
pub const VERSION: &str = "0.1.0";

/// A word: Refuel's own, else Plenty Core's.
pub fn w(key: &str) -> String {
    if refuel::words::has(key) {
        refuel::words::w(key)
    } else {
        plenty_ui::words::word(key).to_string()
    }
}
