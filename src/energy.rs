//! Entropy, enthalpy, internal energy and isobaric heat capacity of seawater from the in-situ
//! temperature.
//!
//! Status: planned. Row `ENERGY-T` writes this module and its test file `tests/energy.rs`,
//! and sets `status: implemented` in `spec/energy.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn entropy_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn enthalpy_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn internal_energy_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn cp_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (arguments `a1 = sa`, `a2 = t`, `a3 = p`).
//!
//! Inputs: `crate::error::check_state(sa, t, p)` (names `"sa"`, `"t"`, `"p"`). Then, with
//! `g = crate::gibbs::gibbs_unchecked(0, 0, 0, ..)`, `g_t`, `g_tt`, `g_p` the derivatives of
//! the same function, `big_t = T0 + t` and `pa = P0 + DBAR_TO_PA * p` (constants of
//! `crate::constants`, converted by `T::from_f64`), exactly these forms; each result goes
//! through `crate::error::value`:
//!
//! ```text
//! entropy_t          = -g_t                              J/(kg K)
//! enthalpy_t         = g - big_t * g_t                   J/kg
//! internal_energy_t  = g - big_t * g_t - pa * g_p        J/kg
//! cp_t               = -big_t * g_tt                     J/(kg K)
//! ```
//!
//! The entropy and the enthalpy are 0 at SA = SSO, t = 0, p = 0 (the reference state of
//! TEOS-10) up to the rounding of the coefficients; the scale of those fixture rows holds the
//! term sums, so an absolute error of a few `EPSILON` times the term sums passes.
