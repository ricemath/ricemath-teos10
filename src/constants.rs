//! The constants of TEOS-10 that the functions use, as `f64` values.
//!
//! Design point C2 (`PLAN.md`). A function converts a constant to its float type with
//! `Float::from_f64`.

/// The Standard Ocean Reference Salinity `SSO`, g/kg: the Absolute Salinity of standard seawater.
pub const SSO: f64 = 35.165_04;

/// `uPS = SSO / 35`, g/kg: the Reference Salinity is `SR = uPS SP`.
pub const UPS: f64 = 1.004_715_428_571_428_6;

/// The constant `cp0` of the Conservative Temperature, J/(kg K): `CT = h0 / cp0`, with `h0` the
/// potential enthalpy at the sea pressure 0.
pub const CP0: f64 = 3_991.867_957_119_63;

/// The Celsius zero point `T0`, K: `T = T0 + t`.
pub const T0: f64 = 273.15;

/// The standard atmosphere `P0`, Pa: the absolute pressure is `P0 + 10^4 p` with `p` in dbar.
pub const P0: f64 = 101_325.0;

/// Pa per dbar.
pub const DBAR_TO_PA: f64 = 1e4;

#[cfg(test)]
mod tests {
    use super::{CP0, DBAR_TO_PA, P0, SSO, T0, UPS};
    use crate::float::Float;

    #[test]
    fn values() {
        assert!(Float::abs(UPS * 35.0 - SSO) <= 4.0 * f64::EPSILON * SSO);
        assert_eq!(Float::abs(CP0 - 3_991.867_957_119_63).to_bits(), 0);
        assert_eq!((T0 + P0 + DBAR_TO_PA).to_bits(), 111_598.15_f64.to_bits());
    }
}
