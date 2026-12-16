//! Fuels, plugs and the choices in the fuel bar (design handover §2, §5.1). Fuel names are always **U91, U95, U98,
//! E10, E85, Diesel, Premium diesel, LPG** (never P95 or P98); each state's own codes are read into these.
//!
//! ```
//! use refuel::fuel::{Choice, Fuel, Plug};
//! assert_eq!(Fuel::from_code("u95"), Some(Fuel::U95));
//! assert_eq!(Fuel::U95.name(), "U95");
//! assert_eq!(Choice::parse("plug:ccs2"), Some(Choice::Plug(Plug::Ccs2)));
//! ```

use serde::{Deserialize, Serialize};

/// A fuel sold at a pump.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Fuel {
    /// Unleaded 91.
    U91,
    /// Premium unleaded 95.
    U95,
    /// Premium unleaded 98.
    U98,
    /// Unleaded with 10% ethanol.
    E10,
    /// 85% ethanol.
    E85,
    /// Diesel.
    Diesel,
    /// Premium diesel.
    #[serde(rename = "premium_diesel")]
    PremiumDiesel,
    /// LPG (autogas).
    Lpg,
}

impl Fuel {
    /// Every fuel, in the bar's and the menu's order.
    pub const ALL: [Fuel; 8] = [
        Fuel::U91,
        Fuel::U95,
        Fuel::U98,
        Fuel::E10,
        Fuel::E85,
        Fuel::Diesel,
        Fuel::PremiumDiesel,
        Fuel::Lpg,
    ];

    /// The name a person sees.
    pub fn name(self) -> &'static str {
        match self {
            Fuel::U91 => "U91",
            Fuel::U95 => "U95",
            Fuel::U98 => "U98",
            Fuel::E10 => "E10",
            Fuel::E85 => "E85",
            Fuel::Diesel => "Diesel",
            Fuel::PremiumDiesel => "Premium diesel",
            Fuel::Lpg => "LPG",
        }
    }

    /// The code kept in records and settings ("u91", "premium_diesel").
    pub fn code(self) -> &'static str {
        match self {
            Fuel::U91 => "u91",
            Fuel::U95 => "u95",
            Fuel::U98 => "u98",
            Fuel::E10 => "e10",
            Fuel::E85 => "e85",
            Fuel::Diesel => "diesel",
            Fuel::PremiumDiesel => "premium_diesel",
            Fuel::Lpg => "lpg",
        }
    }

    /// From the code kept in records ([`Fuel::code`]), any case.
    pub fn from_code(s: &str) -> Option<Fuel> {
        let s = s.trim().to_ascii_lowercase();
        Fuel::ALL.into_iter().find(|f| f.code() == s)
    }

    /// Whether a car that runs on `runs_on` uses it (for the first open's choice cards).
    pub fn for_runs_on(runs_on: RunsOn) -> &'static [Fuel] {
        match runs_on {
            RunsOn::Petrol | RunsOn::Phev => {
                &[Fuel::U91, Fuel::U95, Fuel::U98, Fuel::E10, Fuel::E85]
            }
            RunsOn::Diesel => &[Fuel::Diesel, Fuel::PremiumDiesel],
            RunsOn::Lpg => &[Fuel::Lpg],
            RunsOn::Electric => &[],
        }
    }
}

/// What a car runs on (handover §7.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum RunsOn {
    /// Petrol.
    #[default]
    Petrol,
    /// Diesel.
    Diesel,
    /// LPG.
    Lpg,
    /// Electric.
    Electric,
    /// Plug-in hybrid: fuel and a plug.
    Phev,
}

impl RunsOn {
    /// Every kind, in the first open's order.
    pub const ALL: [RunsOn; 5] = [
        RunsOn::Petrol,
        RunsOn::Diesel,
        RunsOn::Lpg,
        RunsOn::Electric,
        RunsOn::Phev,
    ];

    /// Whether it takes fuel.
    pub fn fuel(self) -> bool {
        !matches!(self, RunsOn::Electric)
    }

    /// Whether it plugs in.
    pub fn plugs(self) -> bool {
        matches!(self, RunsOn::Electric | RunsOn::Phev)
    }

    /// The word key for its name.
    pub fn word(self) -> &'static str {
        match self {
            RunsOn::Petrol => "rf_runs_petrol",
            RunsOn::Diesel => "rf_runs_diesel",
            RunsOn::Lpg => "rf_runs_lpg",
            RunsOn::Electric => "rf_runs_electric",
            RunsOn::Phev => "rf_runs_phev",
        }
    }
}

/// A charging plug (the kinds a car can take; others at a charger are kept as [`Plug::Other`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Plug {
    /// Type 2 (Mennekes), AC.
    Type2,
    /// CCS2 (Combo 2), DC fast.
    Ccs2,
    /// CHAdeMO, DC fast.
    Chademo,
    /// Anything else (a wall socket, Tesla's own older plug, Type 1).
    Other,
}

impl Plug {
    /// The plugs a car can be given (the car form's tick list).
    pub const CAR: [Plug; 3] = [Plug::Type2, Plug::Ccs2, Plug::Chademo];

    /// The name a person sees.
    pub fn name(self) -> &'static str {
        match self {
            Plug::Type2 => "Type 2",
            Plug::Ccs2 => "CCS2",
            Plug::Chademo => "CHAdeMO",
            Plug::Other => "Other",
        }
    }

    /// The code kept in records ("type2").
    pub fn code(self) -> &'static str {
        match self {
            Plug::Type2 => "type2",
            Plug::Ccs2 => "ccs2",
            Plug::Chademo => "chademo",
            Plug::Other => "other",
        }
    }

    /// From its code, any case.
    pub fn from_code(s: &str) -> Option<Plug> {
        match s.trim().to_ascii_lowercase().as_str() {
            "type2" => Some(Plug::Type2),
            "ccs2" => Some(Plug::Ccs2),
            "chademo" => Some(Plug::Chademo),
            "other" => Some(Plug::Other),
            _ => None,
        }
    }

    /// Whether it's DC (fast).
    pub fn dc(self) -> bool {
        matches!(self, Plug::Ccs2 | Plug::Chademo)
    }
}

/// One choice in the fuel bar: a fuel, charging with your car's plugs, or one plug.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Choice {
    /// A fuel.
    Fuel(Fuel),
    /// ⚡ Charging (your car's plugs).
    Charging,
    /// ⚡ One plug (CCS2 fast, Type 2, CHAdeMO).
    Plug(Plug),
}

impl Choice {
    /// Every choice in the Other menu's order: the fuels, then charging.
    pub fn all() -> Vec<Choice> {
        let mut v: Vec<Choice> = Fuel::ALL.into_iter().map(Choice::Fuel).collect();
        v.push(Choice::Charging);
        v.extend(
            [Plug::Ccs2, Plug::Type2, Plug::Chademo]
                .into_iter()
                .map(Choice::Plug),
        );
        v
    }

    /// As kept in `fuels.starred` ("u91", "charging", "plug:ccs2").
    pub fn code(self) -> String {
        match self {
            Choice::Fuel(f) => f.code().to_string(),
            Choice::Charging => "charging".to_string(),
            Choice::Plug(p) => format!("plug:{}", p.code()),
        }
    }

    /// From its code.
    pub fn parse(s: &str) -> Option<Choice> {
        if s == "charging" {
            return Some(Choice::Charging);
        }
        if let Some(p) = s.strip_prefix("plug:") {
            return Plug::from_code(p).map(Choice::Plug);
        }
        Fuel::from_code(s).map(Choice::Fuel)
    }

    /// The chip's words ("U91", "Charging", "CCS2 fast").
    pub fn label(self) -> String {
        match self {
            Choice::Fuel(f) => f.name().to_string(),
            Choice::Charging => crate::words::w("rf_charging"),
            Choice::Plug(Plug::Ccs2) => crate::words::w("rf_ccs2_fast"),
            Choice::Plug(p) => p.name().to_string(),
        }
    }

    /// Whether it's charging (a bolt on its chip; Nearby shows chargers).
    pub fn charging(self) -> bool {
        !matches!(self, Choice::Fuel(_))
    }

    /// The fuel, when it's one.
    pub fn fuel(self) -> Option<Fuel> {
        match self {
            Choice::Fuel(f) => Some(f),
            _ => None,
        }
    }
}

/// The starred choices from `fuels.starred`, in order, unknown codes left out and no repeats.
pub fn starred(codes: &[String]) -> Vec<Choice> {
    let mut out: Vec<Choice> = Vec::new();
    for c in codes.iter().filter_map(|c| Choice::parse(c)) {
        if !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

/// What the bar shows: the starred choices that fit (`fits` of them at the current text size), with any that don't
/// fit moved into Other (their star kept), and fuels no state offers here hidden (§5.1). Returns (in the bar, in
/// Other's menu, in menu order).
pub fn bar(starred: &[Choice], offered: &[Fuel], fits: usize) -> (Vec<Choice>, Vec<Choice>) {
    let shown: Vec<Choice> = starred
        .iter()
        .copied()
        .filter(|c| c.fuel().is_none_or(|f| offered.contains(&f)))
        .collect();
    let in_bar: Vec<Choice> = shown.iter().copied().take(fits).collect();
    let menu = Choice::all()
        .into_iter()
        .filter(|c| c.fuel().is_none_or(|f| offered.contains(&f)))
        .filter(|c| !in_bar.contains(c))
        .collect();
    (in_bar, menu)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip() {
        for f in Fuel::ALL {
            assert_eq!(Fuel::from_code(f.code()), Some(f));
        }
        for c in Choice::all() {
            assert_eq!(Choice::parse(&c.code()), Some(c));
        }
        assert_eq!(Fuel::from_code("p95"), None, "never P95");
        assert_eq!(Fuel::PremiumDiesel.name(), "Premium diesel");
    }

    #[test]
    fn starred_ones_that_dont_fit_move_into_other() {
        let s = starred(&[
            "u91".into(),
            "charging".into(),
            "diesel".into(),
            "u91".into(),
            "zz".into(),
        ]);
        assert_eq!(
            s,
            vec![
                Choice::Fuel(Fuel::U91),
                Choice::Charging,
                Choice::Fuel(Fuel::Diesel)
            ]
        );
        let offered = [Fuel::U91, Fuel::U95, Fuel::Diesel];
        let (in_bar, menu) = bar(&s, &offered, 2);
        assert_eq!(in_bar, vec![Choice::Fuel(Fuel::U91), Choice::Charging]);
        assert!(
            menu.contains(&Choice::Fuel(Fuel::Diesel)),
            "the one that didn't fit is in Other"
        );
        assert!(
            !menu.contains(&Choice::Fuel(Fuel::E85)),
            "E85 isn't offered here, so it's hidden"
        );
        assert!(!menu.contains(&Choice::Fuel(Fuel::U91)));
    }

    #[test]
    fn runs_on_rules() {
        assert!(RunsOn::Phev.fuel() && RunsOn::Phev.plugs());
        assert!(!RunsOn::Electric.fuel());
        assert!(Fuel::for_runs_on(RunsOn::Electric).is_empty());
        assert!(Plug::Ccs2.dc() && !Plug::Type2.dc());
    }
}
