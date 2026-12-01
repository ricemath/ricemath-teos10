//! Density, specific volume, expansion and compression coefficients and the sound speed of
//! seawater from the in-situ temperature.
//!
//! Status: planned. Row `DENSITY-T` writes this module and its test file `tests/density.rs`,
//! and sets `status: implemented` in `spec/density.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn rho_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn specvol_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn alpha_wrt_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn beta_const_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn kappa_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn kappa_const_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn sound_speed_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (arguments `a1 = sa`, `a2 = t`, `a3 = p`).
//!
//! Inputs: `crate::error::check_state(sa, t, p)` first (names `"sa"`, `"t"`, `"p"`);
//! `beta_const_t` then also `crate::error::check_positive("sa", sa)` (it uses an SA
//! derivative). Then the Gibbs derivatives from `crate::gibbs::gibbs_unchecked(ns, nt, np, sa,
//! t, p)` (per Pa for p) and exactly these forms; each result goes through
//! `crate::error::value`:
//!
//! ```text
//! rho_t          = 1 / g_p                                 kg/m^3
//! specvol_t      = g_p                                     m^3/kg
//! alpha_wrt_t    = g_tp / g_p                              1/K    (thermal expansion)
//! beta_const_t   = -g_sp / g_p                             kg/g   (haline contraction, const t)
//! kappa_t        = (g_tp * g_tp - g_tt * g_pp) / (g_p * g_tt)   1/Pa (isentropic compressibility)
//! kappa_const_t  = -g_pp / g_p                             1/Pa   (isothermal compressibility)
//! sound_speed_t  = g_p * sqrt(g_tt / (g_tp * g_tp - g_tt * g_pp))   m/s
//! ```
//!
//! The tolerances of the fixture rows (`k = 16`, scale = |o| + the sensitivity to the rounding of
//! each Gibbs term sum and of each input) are met by these forms with the term sums of
//! `gibbs_unchecked`.
