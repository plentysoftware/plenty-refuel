//! The refresh plan (handover §8.10 and §8.11, Declan's answer R2): on each refresh, which sources this phone asks
//! itself and which come from the household's server.
//!
//! - With Plenty Connect's `refuel-prices` and **Use the server's prices first** on, the phone asks the server only,
//!   and calls a state itself only when the server doesn't have it and the phone has a key for it.
//! - A state is called only with its switch on under Going online, and (except WA) a key on this phone.
//! - NSW waits for its call budget; Victoria is asked once a day; Only on Wi-Fi holds everything when off Wi-Fi.

use refuel::budget::{nsw_spacing, CallBudget};
use refuel::sources::{fuel_sources, Access};

/// What the plan needs to know.
#[derive(Debug, Clone, Default)]
pub struct Facts {
    /// Now (ms).
    pub now: i64,
    /// Sources with a key on this phone (`qld`, `nsw`…).
    pub keys: Vec<String>,
    /// Sources switched on under Going online.
    pub online: Vec<String>,
    /// The server offers `refuel-prices`, and the person wants its prices first.
    pub server_first: bool,
    /// The states the server has (`qld`, `wa`…).
    pub server_has: Vec<String>,
    /// When each source was last asked (id, ms).
    pub last: Vec<(String, i64)>,
    /// The refresh the person chose (ms).
    pub every_ms: i64,
    /// Only on Wi-Fi, and not on Wi-Fi now.
    pub held_off_wifi: bool,
    /// NSW's budget, and this key's id.
    pub nsw: Option<(CallBudget, String)>,
}

/// One step of a refresh.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Ask the household's server for these states' changes.
    Server(Vec<String>),
    /// Ask this source itself.
    Source(String),
}

/// Where Plenty Connect's Refuel endpoints live on the household's server (`/api/v1/refuel/sources`, `…/prices`…).
pub const SERVER_PATH: &str = "/api/v1/refuel";

const DAY: i64 = 24 * 60 * 60_000;

/// Works out the refresh's steps.
pub fn steps(f: &Facts) -> Vec<Step> {
    steps_with(f, refuel::sources::SERVER_ONLY)
}

/// [`steps`] with a given server-only list (states never called from a phone).
pub fn steps_with(f: &Facts, server_only: &[&str]) -> Vec<Step> {
    if f.held_off_wifi {
        return Vec::new();
    }
    let mut out = Vec::new();
    if f.server_first && !f.server_has.is_empty() {
        out.push(Step::Server(f.server_has.clone()));
    }
    for src in fuel_sources() {
        let id = src.id.to_string();
        if src.access == Access::NotOffered || !f.online.contains(&id) {
            continue;
        }
        if f.server_first && f.server_has.contains(&id) {
            continue;
        }
        if !refuel::sources::phone_key_allowed_in(src.id, server_only) {
            continue;
        }
        if src.access != Access::Open && !f.keys.contains(&id) {
            continue;
        }
        let last = f
            .last
            .iter()
            .find(|(s, _)| *s == id)
            .map(|(_, t)| *t)
            .unwrap_or(0);
        let wait = match src.id {
            "vic" => DAY,
            "nsw" => match &f.nsw {
                Some((b, key)) => {
                    let s = nsw_spacing(b, key, f.now, f.every_ms);
                    if s.stopped {
                        continue;
                    }
                    s.every_ms
                }
                None => f.every_ms,
            },
            _ => f.every_ms,
        };
        if f.now - last >= wait {
            out.push(Step::Source(id));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: i64 = 60_000;

    fn base() -> Facts {
        Facts {
            now: 1_797_382_800_000,
            keys: vec!["qld".into(), "nsw".into()],
            online: ["qld", "nsw", "wa", "sa", "vic", "nt"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            every_ms: 30 * MIN,
            ..Facts::default()
        }
    }

    #[test]
    fn alone_it_asks_the_states_it_has_keys_for_and_wa() {
        let s = steps(&base());
        assert_eq!(
            s,
            vec![
                Step::Source("qld".into()),
                Step::Source("nsw".into()),
                Step::Source("wa".into())
            ]
        );
    }

    #[test]
    fn server_first_leaves_the_servers_states_alone() {
        let mut f = base();
        f.server_first = true;
        f.server_has = vec!["qld".into(), "wa".into()];
        assert_eq!(f.clone().server_has.len(), 2);
        let s = steps(&f);
        assert_eq!(
            s,
            vec![
                Step::Server(vec!["qld".into(), "wa".into()]),
                Step::Source("nsw".into())
            ]
        );
    }

    #[test]
    fn switches_waits_and_wifi() {
        let mut f = base();
        f.online.retain(|s| s != "wa");
        f.last = vec![("qld".into(), f.now - 10 * MIN)];
        assert_eq!(steps(&f), vec![Step::Source("nsw".into())]);
        f.held_off_wifi = true;
        assert!(steps(&f).is_empty());
    }

    #[test]
    fn server_only_states_are_never_called_from_the_phone() {
        let s = steps_with(&base(), &["qld", "sa"]);
        assert_eq!(
            s,
            vec![Step::Source("nsw".into()), Step::Source("wa".into())]
        );
    }
}
