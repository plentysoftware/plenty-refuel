//! What Refuel's logic asks of the phone. On Android the app answers through Plenty Core's shell; in tests a fake
//! answers. Everything has a harmless default, so a fake only answers what a test needs.

use std::path::PathBuf;

use refuel::sources::Request;

/// A notification (Plenty Core's `notify::Notice` on the phone).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Notice {
    /// The app's own number for it: showing the same number again replaces it.
    pub id: i32,
    /// Its channel (`refuel.alerts`…).
    pub channel: String,
    /// Its title.
    pub title: String,
    /// Its words.
    pub text: String,
    /// The place a tap opens (`station:<id>`, `nearby`…).
    pub open: String,
}

/// The phone, as Refuel's logic sees it.
pub trait Phone {
    /// Now, in ms since 1970.
    fn now(&self) -> i64;
    /// The phone's time zone (an IANA name).
    fn zone(&self) -> String;
    /// A random number for new ids.
    fn seed(&self) -> u64;
    /// Where the app keeps its store, settings and caches.
    fn data_dir(&self) -> Option<PathBuf>;
    /// A secret from the phone's Keystore (`sources_qld_key`, `sources_nsw_secret`, `sources_ocm_key`), or "".
    fn secret(&self, _name: &str) -> String {
        String::new()
    }
    /// Keeps a secret in the Keystore ("" takes it away). Never synced, never in backups (§9.3).
    fn set_secret(&self, _name: &str, _value: &str) {}
    /// Sends one request and gives the answer's text (a problem in plain words when it fails).
    fn fetch(&self, _req: &Request) -> Result<String, String> {
        Err(String::new())
    }
    /// Whether the phone is on Wi-Fi (or a network that isn't metered).
    fn on_wifi(&self) -> bool {
        true
    }
    /// Shows a notification.
    fn show(&self, _notice: &Notice) {}
    /// Runs a background job soon.
    fn run_job(&self, _job: &str, _network: bool) {}
    /// Runs a background job every `minutes` (0 stops it).
    fn every(&self, _job: &str, _minutes: i64) {}
    /// Draws the widgets again.
    fn widgets_changed(&self) {}
    /// A line in the phone's log: ids and counts only.
    fn log(&self, _line: &str) {}
}

/// The phone's time zone, as jiff knows it (UTC when the name isn't known).
pub fn tz(phone: &dyn Phone) -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get(&phone.zone()).unwrap_or(jiff::tz::TimeZone::UTC)
}

/// The Keystore name of a source's key (`sources_qld_key`) or of NSW's secret (`sources_nsw_secret`): plain names, as the shell asks.
pub fn key_name(source: &str, field: &str) -> String {
    format!("sources_{source}_{field}")
}

/// The background jobs.
pub mod jobs {
    /// Plenty Connect's sync.
    pub const SYNC: &str = "sync";
    /// A scheduled backup.
    pub const BACKUP: &str = "backup";
    /// Prices refreshed, then alerts checked (Settings › Fuel data › Refresh every, Price alerts › Check every).
    pub const REFRESH: &str = "refresh";
    /// Charger lists refreshed (Charger maps › Refresh charger lists).
    pub const CHARGERS: &str = "chargers";
}
