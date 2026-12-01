//! Reference Salinity and Absolute Salinity from Practical Salinity, and back.
//!
//! Status: planned. Row `SALINITY` writes this module and its test file
//! `tests/salinity.rs`, and sets `status: implemented` in `spec/salinity.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn sr_from_sp<T: Float>(sp: T) -> Result<T, Error>
//! pub fn sp_from_sr<T: Float>(sr: T) -> Result<T, Error>
//! pub fn sa_from_sp<T: Float>(sp: T, delta_sa: T) -> Result<T, Error>
//! pub fn sp_from_sa<T: Float>(sa: T, delta_sa: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! The Reference Salinity is `SR = UPS * SP` (g/kg) with `UPS = SSO / 35` of
//! `crate::constants`; `SP` (Practical Salinity) has no unit. The Absolute Salinity is
//! `SA = SR + delta_sa`: the caller gives the Absolute Salinity Anomaly `delta_sa` (g/kg; 0 for
//! standard seawater). The global atlas of `delta_sa` is not in release 0.1 (`PLAN.md`).
//!
//! ```text
//! sr_from_sp  = UPS * sp                       sp finite and >= 0 (name "sp")
//! sp_from_sr  = sr / UPS                       sr finite and >= 0 (name "sr")
//! sa_from_sp  = UPS * sp + delta_sa            sp as above; delta_sa finite (name "delta_sa");
//!                                              a result below 0 is Error::NoValue
//! sp_from_sa  = (sa - delta_sa) / UPS          sa finite and >= 0 (name "sa"); delta_sa finite;
//!                                              sa - delta_sa below 0 is Error::NoValue
//! ```
//!
//! Use `crate::error::{check_non_negative, check_finite, value}`. Fixture rows: `k = 16`.
