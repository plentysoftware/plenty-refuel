//! The sums on every card (design handover §8.2 to §8.4): fill-up cost, "worth the drive?", and charge time and
//! cost. Money stays whole (tenths of a cent, then cents); only power and time are decimals.
//!
//! The worked example in §8.4: 77 kWh usable, 20% to 80%, a 350 kW charger, a car that takes 175 kW on DC: about
//! 24 minutes, 46.2 kWh, $28.18 at 61c a kWh.
//!
//! ```
//! use refuel::sums::{charge, Charge};
//! let c = charge(&Charge { battery_kwh: 77.0, from: 20, to: 80, charger_kw: 350.0, car_kw: 175.0, dc: true, price: Some(610) });
//! assert_eq!(c.minutes.round(), 24.0);
//! assert_eq!(c.added_wh, 46_200);
//! assert_eq!(c.cost, Some(2818));
//! assert_eq!(refuel::sums::time_words(c.minutes), "About 24 min");
//! ```

use crate::geo::ROAD;
use crate::money::{cost_cents, dollars, Cents, Milli, Tenths};
use crate::words::{fill, w};

/// A price with a discount taken off (§8.7): never below zero.
pub fn discounted(price: Tenths, discount: Tenths) -> Tenths {
    (price - discount.max(0)).max(0)
}

/// What a fill-up costs (§8.2): `price` (tenths of a cent a litre, any discount already taken off) × the car's
/// usual fill-up in whole litres.
pub fn fill_cost(price: Tenths, fill_litres: i64) -> Cents {
    cost_cents(price, fill_litres.saturating_mul(1000))
}

/// "Fill up about $98.20".
pub fn fill_words(cost: Cents) -> String {
    fill("rf_fill_up_about", &[&dollars(cost)])
}

/// One station as "worth the drive?" sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct Option_ {
    /// Its name.
    pub name: String,
    /// Its price (any discount taken off), tenths of a cent a litre.
    pub price: Tenths,
    /// Straight-line km from the person.
    pub km: f64,
}

/// The "worth the drive?" sum (§8.3), comparing `this` station with the closest one that has the fuel:
/// saving = (closest price − this price) × fill litres − extra fuel cost, where the extra fuel cost is
/// 2 × (this distance − closest distance) × uses (L/100 km) / 100 × this price, distances on roads (× 1.3).
/// Returns the saving in cents (negative: a loss).
pub fn worth_the_drive(
    this: &Option_,
    closest: &Option_,
    fill_litres: i64,
    uses_l100: f64,
) -> Cents {
    let price_gap = closest.price - this.price;
    let gain = cost_cents(price_gap, fill_litres.saturating_mul(1000));
    let extra_km = (this.km - closest.km) * ROAD;
    let extra_litres = 2.0 * extra_km * uses_l100.max(0.0) / 100.0;
    let extra: Milli = crate::money::milli(extra_litres);
    gain - cost_cents(this.price, extra)
}

/// The "worth the drive?" line on a station (§5.5, §8.3), or none when it's within 50c either way. `this` is the
/// station on screen; `cheaper` the cheapest one near. When this one is the cheapest, it says so.
pub fn worth_words(
    this: &Option_,
    cheapest: &Option_,
    fill_litres: i64,
    uses_l100: f64,
) -> Option<String> {
    if this.name == cheapest.name || this.price <= cheapest.price {
        return Some(w("rf_worth_cheapest"));
    }
    // seen from the station on screen: going to the cheaper one instead
    let saving = worth_the_drive(cheapest, this, fill_litres, uses_l100);
    if saving.abs() < 50 {
        return None;
    }
    let cheaper_by = crate::money::cents_word(this.price - cheapest.price);
    let further = cheapest.km - this.km;
    let dist = if further >= 0.0 {
        fill("rf_worth_further", &[&crate::geo::distance_words(further)])
    } else {
        fill("rf_worth_closer", &[&crate::geo::distance_words(-further)])
    };
    let end = if saving >= 0 {
        fill("rf_worth_save", &[&dollars(saving)])
    } else {
        fill("rf_worth_lose", &[&dollars(-saving)])
    };
    Some(fill(
        "rf_worth_line",
        &[&cheapest.name, &cheaper_by, &dist, &end],
    ))
}

/// What a charge needs to know.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Charge {
    /// Battery you can use, kWh.
    pub battery_kwh: f64,
    /// Charge now, %.
    pub from: u8,
    /// Charge to, %.
    pub to: u8,
    /// The charger's output, kW.
    pub charger_kw: f64,
    /// The car's top speed on this kind of charger (DC or AC), kW.
    pub car_kw: f64,
    /// DC (fast) or AC.
    pub dc: bool,
    /// The price, tenths of a cent a kWh (none: unknown; Some(0): free).
    pub price: Option<Tenths>,
}

/// What a charge comes to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Charged {
    /// About how long, minutes.
    pub minutes: f64,
    /// Energy into the battery, watt-hours (thousandths of a kWh).
    pub added_wh: Milli,
    /// Energy paid for, watt-hours (AC: with the losses).
    pub paid_wh: Milli,
    /// What it costs, cents (none: the price isn't known).
    pub cost: Option<Cents>,
    /// The top speed the car reaches here, kW.
    pub top_kw: f64,
}

/// The DC taper (§8.4): the share of the car's top DC speed it takes at a state of charge.
fn taper(soc: f64) -> f64 {
    if soc < 50.0 {
        0.75
    } else if soc <= 80.0 {
        0.6
    } else {
        0.3
    }
}

/// AC losses (§8.4): 10% of what's drawn never reaches the battery.
const AC_EFFICIENCY: f64 = 0.9;

/// Charge time and cost (§8.4), worked in 1% steps.
///
/// - Energy added = battery × (to − from) / 100.
/// - DC: power at each step = min(charger, car × taper(soc)), the taper 0.75 below 50%, 0.6 from 50% to 80%,
///   0.3 above 80% (each step's middle decides).
/// - AC: power = min(charger, car) × 0.9, flat to 95%, then half; energy paid for = added / 0.9.
/// - Cost = energy paid for × price.
pub fn charge(c: &Charge) -> Charged {
    let from = c.from.min(100);
    let to = c.to.min(100).max(from);
    let step_kwh = c.battery_kwh.max(0.0) / 100.0;
    let mut hours = 0.0;
    let top = c.charger_kw.min(c.car_kw).max(0.0);
    for soc in from..to {
        let mid = f64::from(soc) + 0.5;
        let kw = if c.dc {
            c.charger_kw.min(c.car_kw * taper(mid))
        } else {
            let flat = top * AC_EFFICIENCY;
            if mid > 95.0 {
                flat / 2.0
            } else {
                flat
            }
        };
        if kw > 0.0 {
            hours += step_kwh / kw;
        } else {
            hours = f64::INFINITY;
        }
    }
    let added = c.battery_kwh.max(0.0) * f64::from(to - from) / 100.0;
    let added_wh = crate::money::milli(added);
    let paid_wh = if c.dc {
        added_wh
    } else {
        crate::money::milli(added / AC_EFFICIENCY)
    };
    let top_kw = if c.dc {
        c.charger_kw.min(c.car_kw)
    } else {
        top
    };
    Charged {
        minutes: hours * 60.0,
        added_wh,
        paid_wh,
        cost: c.price.map(|p| cost_cents(p, paid_wh)),
        top_kw,
    }
}

/// A charge time as said (§8.4): "About 4 min" (under 10 minutes, whole minutes), to the nearest minute up to an
/// hour, then "About 1 hr 20 min" (nearest 5 minutes).
pub fn time_words(minutes: f64) -> String {
    if !minutes.is_finite() || minutes < 0.0 {
        return w("rf_time_unknown");
    }
    let m = minutes.round().max(1.0) as i64;
    if m < 60 {
        return fill("rf_about_min", &[&m.to_string()]);
    }
    let m = ((minutes / 5.0).round() as i64) * 5;
    let (h, rest) = (m / 60, m % 60);
    if rest == 0 {
        fill("rf_about_hr", &[&h.to_string()])
    } else {
        fill("rf_about_hr_min", &[&h.to_string(), &rest.to_string()])
    }
}

/// The calculator's lines (§5.8): "46.2 kWh added · about $28.20" (or "Free"), and the speed note.
pub fn charge_lines(c: &Charge, r: &Charged) -> (String, String) {
    let kwh = crate::money::amount(r.added_wh);
    let first = match r.cost {
        Some(0) => fill("rf_added_free", &[&kwh]),
        Some(cost) => fill("rf_added_cost", &[&kwh, &dollars(cost)]),
        None => fill("rf_added", &[&kwh]),
    };
    let top = crate::model::trim(r.top_kw);
    let second = if c.car_kw <= c.charger_kw {
        fill("rf_top_speed_car", &[&top])
    } else {
        fill("rf_top_speed_charger", &[&top])
    };
    (first, second)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ex() -> Charge {
        Charge {
            battery_kwh: 77.0,
            from: 20,
            to: 80,
            charger_kw: 350.0,
            car_kw: 175.0,
            dc: true,
            price: Some(610),
        }
    }

    #[test]
    fn the_worked_example_in_8_4() {
        let r = charge(&ex());
        // 20% to 50% at 131.25 kW, 50% to 80% at 105 kW: 10.56 + 13.2 minutes
        assert!((r.minutes - 23.76).abs() < 0.01, "{}", r.minutes);
        assert_eq!(time_words(r.minutes), "About 24 min");
        assert_eq!(r.added_wh, 46_200);
        assert_eq!(r.cost, Some(2818));
        assert_eq!(r.top_kw, 175.0);
        let (a, b) = charge_lines(&ex(), &r);
        assert_eq!(a, "46.2 kWh added · about $28.18");
        assert!(b.contains("175 kW"), "{b}");
    }

    #[test]
    fn a_slow_charger_caps_it_and_the_taper_slows_past_80() {
        let slow = charge(&Charge {
            charger_kw: 50.0,
            ..ex()
        });
        // 50 kW below the car's tapered speed everywhere: 46.2 kWh at 50 kW = 55.4 min
        assert!((slow.minutes - 55.44).abs() < 0.01);
        let high = charge(&Charge {
            from: 80,
            to: 100,
            ..ex()
        });
        // 15.4 kWh at 52.5 kW
        assert!((high.minutes - 17.6).abs() < 0.01, "{}", high.minutes);
        let free = charge(&Charge {
            price: Some(0),
            ..ex()
        });
        assert_eq!(free.cost, Some(0));
        assert_eq!(charge_lines(&ex(), &free).0, "46.2 kWh added · Free");
        assert_eq!(
            charge(&Charge {
                price: None,
                ..ex()
            })
            .cost,
            None
        );
    }

    #[test]
    fn ac_has_losses_and_halves_past_95() {
        let ac = Charge {
            battery_kwh: 60.0,
            from: 10,
            to: 100,
            charger_kw: 22.0,
            car_kw: 11.0,
            dc: false,
            price: Some(300),
        };
        let r = charge(&ac);
        // 85 steps of 0.6 kWh at 9.9 kW, then 5 at 4.95 kW
        let want = (85.0 * 0.6 / 9.9 + 5.0 * 0.6 / 4.95) * 60.0;
        assert!((r.minutes - want).abs() < 0.01);
        assert_eq!(r.added_wh, 54_000);
        assert_eq!(r.paid_wh, 60_000, "54 kWh / 0.9");
        assert_eq!(r.cost, Some(1800));
        assert_eq!(time_words(r.minutes), "About 5 hr 45 min");
    }

    #[test]
    fn times_round_as_the_handover_says() {
        assert_eq!(time_words(3.6), "About 4 min");
        assert_eq!(time_words(0.2), "About 1 min");
        assert_eq!(time_words(42.4), "About 42 min");
        assert_eq!(time_words(59.4), "About 59 min");
        assert_eq!(time_words(78.0), "About 1 hr 20 min");
        assert_eq!(time_words(121.0), "About 2 hr");
        assert_eq!(time_words(f64::INFINITY), "Can't charge here");
        let none = charge(&Charge {
            charger_kw: 0.0,
            ..ex()
        });
        assert!(none.minutes.is_infinite());
    }

    #[test]
    fn fill_up_cost_and_discounts() {
        assert_eq!(fill_cost(1969, 50), 9845);
        assert_eq!(fill_words(9845), "Fill up about $98.45");
        assert_eq!(discounted(1987, 40), 1947);
        assert_eq!(discounted(30, 40), 0, "never below zero");
        assert_eq!(discounted(1987, -5), 1987);
    }

    #[test]
    fn worth_the_drive_sums() {
        let here = Option_ {
            name: "Puma Bohle Plains".into(),
            price: 1969,
            km: 1.2,
        };
        let cheap = Option_ {
            name: "United Condon".into(),
            price: 1929,
            km: 2.4,
        };
        // going to United: (196.9 − 192.9) × 50 L = $2.00, less 2 × 1.2 × 1.3 × 6.1/100 L × 192.9c = 36.7c
        let s = worth_the_drive(&cheap, &here, 50, 6.1);
        assert_eq!(s, 200 - 37);
        let line = worth_words(&here, &cheap, 50, 6.1).unwrap();
        assert_eq!(
            line,
            "United Condon is 4c cheaper but 1.2 km further. You'd save about $1.63 after the extra fuel."
        );
        assert_eq!(
            worth_words(&cheap, &cheap, 50, 6.1).unwrap(),
            "This is the cheapest near you."
        );
        // far away and only a little cheaper: a loss
        let far = Option_ {
            name: "Far Away".into(),
            price: 1959,
            km: 30.0,
        };
        let lose = worth_words(&here, &far, 50, 6.1).unwrap();
        assert!(
            lose.ends_with("You'd lose about $8.45 driving there."),
            "{lose}"
        );
        // within 50c either way: no line
        let near = Option_ {
            name: "Near".into(),
            price: 1968,
            km: 1.3,
        };
        assert_eq!(worth_words(&here, &near, 50, 6.1), None);
    }
}
