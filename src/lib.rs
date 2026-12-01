//! TEOS-10 seawater thermodynamics for `f32` and `f64`, from the Gibbs functions.
//!
//! The Thermodynamic Equation Of Seawater 2010 (TEOS-10) defines every thermodynamic property
//! of seawater from one Gibbs function `g(SA, t, p)`: the pure water part and the saline part of
//! IAPWS-08. This crate evaluates that function and its derivatives and builds the properties on
//! them: the potential temperature, the Conservative Temperature and its inverses, density,
//! specific volume, expansion and contraction coefficients, sound speed, entropy, enthalpy,
//! heat capacity, chemical potentials, the Gibbs function of ice Ih (IAPWS-06), the freezing
//! temperature, the salinity conversions and the buoyancy frequency `N^2`. Every function
//! returns a value or an [`Error`]. The functions are generic over the sealed trait [`Float`].
//!
//! Units are the units of TEOS-10: Absolute Salinity `sa` in g/kg, temperatures `t`, `pt`, `ct`
//! in degrees C (ITS-90), sea pressure `p` in dbar (the absolute pressure minus 10.1325 dbar),
//! results in SI units (J/kg, kg/m^3, m/s, 1/K, ...); a derivative with respect to the pressure
//! is per Pa. The crate implements the Gibbs function route only: the 75-term polynomial of the
//! specific volume is not in it (`PLAN.md`).
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`gibbs`](mod@gibbs) and [`potential`] are written. Each other function
//! module holds the description of the functions that a row writes; functions are called by
//! their module path, for example `ricemath_teos10::potential::pt_from_t`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_teos10::{gibbs, pt0_from_t};
//! // The density at SA = 35 g/kg, t = 10 degrees C, p = 1000 dbar is 1 / g_p.
//! let rho = 1.0 / gibbs(0, 0, 1, 35.0_f64, 10.0, 1000.0).unwrap();
//! assert!((rho - 1031.305_621_388_466).abs() < 1e-9);
//! // Its potential temperature at the surface.
//! let pt = pt0_from_t(35.0_f64, 10.0, 1000.0).unwrap();
//! assert!((pt - 9.879_380_072_781_62).abs() < 1e-12);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod float;
mod generated;
mod solve;

pub mod chemical;
pub mod conservative;
pub mod constants;
pub mod ct_props;
pub mod density;
pub mod energy;
pub mod freezing;
pub mod gibbs;
pub mod ice;
pub mod potential;
pub mod salinity;
pub mod stability;

pub use error::Error;
pub use float::Float;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use gibbs::gibbs;
pub use potential::{pt_from_t, pt0_from_t};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
