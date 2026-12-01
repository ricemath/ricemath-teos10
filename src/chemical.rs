//! Chemical potentials and the dilution coefficient of seawater from the in-situ temperature.
//!
//! Status: planned. Row `CHEMICAL-POTENTIALS` writes this module and its test file
//! `tests/chemical.rs`, and sets `status: implemented` in `spec/chemical.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn chem_potential_water_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn chem_potential_relative_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn dilution_coefficient_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (arguments `a1 = sa`, `a2 = t`, `a3 = p`).
//!
//! Inputs: `crate::error::check_state(sa, t, p)`; `chem_potential_relative_t` and
//! `dilution_coefficient_t` then also `crate::error::check_positive("sa", sa)`. With
//! `g`, `g_s`, `g_ss` from `crate::gibbs::gibbs_unchecked` (SA derivatives per g/kg), exactly
//! these forms (units J/g, as in TEOS-10); each result goes through `crate::error::value`:
//!
//! ```text
//! chem_potential_water_t     = (g - sa * g_s) / 1000     (sa = 0: g / 1000, g_s is not used)
//! chem_potential_relative_t  = g_s
//! dilution_coefficient_t     = sa * g_ss
//! ```
//!
//! Fixture rows: `k = 16`.
