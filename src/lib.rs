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
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! All thermodynamic functions are available at the crate root and through their modules,
//! for example `ricemath_teos10::pt_from_t` and `ricemath_teos10::potential::pt_from_t`.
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
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

mod error;
mod float;
mod generated;
mod number;
mod solve;

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub mod batch;
pub mod bulk;
pub mod chemical;
pub mod conservative;
pub mod constants;
pub mod ct_props;
pub mod density;
pub mod energy;
pub mod frazil;
pub mod freezing;
pub mod freezing_air;
pub mod geostrophy;
pub mod gibbs;
pub mod ice;
pub mod potential;
pub mod salinity;
pub mod stability;
pub mod uncertain;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of the thermodynamic functions.
pub use chemical::{
    chem_potential_relative_t, chem_potential_relative_t_ratio, chem_potential_water_t,
    chem_potential_water_t_ratio, dilution_coefficient_t, dilution_coefficient_t_ratio,
};
pub use conservative::{
    ct_from_pt, ct_from_pt_ratio, ct_from_t, ct_from_t_ratio, pot_enthalpy_from_pt,
    pot_enthalpy_from_pt_ratio, pt_from_ct, pt_from_ct_ratio, t_from_ct, t_from_ct_ratio,
};
pub use ct_props::{
    alpha, alpha_ratio, beta, beta_ratio, rho, rho_ratio, sigma0, sigma0_ratio, sound_speed,
    sound_speed_ratio, specvol, specvol_ratio,
};
pub use density::{
    alpha_wrt_t, alpha_wrt_t_ratio, beta_const_t, beta_const_t_ratio, kappa_const_t,
    kappa_const_t_ratio, kappa_t, kappa_t_ratio, rho_t, rho_t_ratio, sound_speed_t,
    sound_speed_t_ratio, specvol_t, specvol_t_ratio,
};
pub use energy::{
    cp_t, cp_t_ratio, enthalpy_t, enthalpy_t_ratio, entropy_t, entropy_t_ratio, internal_energy_t,
    internal_energy_t_ratio,
};
pub use freezing::{ct_freezing, ct_freezing_ratio, t_freezing, t_freezing_ratio};
pub use freezing_air::{
    ct_freezing_air, ct_freezing_air_ratio, t_freezing_air, t_freezing_air_ratio,
};
pub use gibbs::{gibbs, gibbs_propagate, gibbs_ratio, gibbs_u};
pub use ice::{gibbs_ice, gibbs_ice_ratio, rho_ice, rho_ice_ratio};
pub use potential::{pt_from_t, pt_from_t_ratio, pt0_from_t, pt0_from_t_ratio};
pub use salinity::{
    sa_from_sp, sa_from_sp_ratio, sp_from_sa, sp_from_sa_ratio, sp_from_sr, sp_from_sr_ratio,
    sr_from_sp, sr_from_sp_ratio,
};
pub use stability::{
    grav_ratio, n_squared, n_squared_profile, n_squared_ratio, stability_ratio_ratio,
    turner_angle_ratio,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
