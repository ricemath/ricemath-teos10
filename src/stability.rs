//! The buoyancy frequency squared `N^2` of a water column.
//!
//! Status: planned. Row `N-SQUARED` writes this module and its test file `tests/stability.rs`,
//! and sets `status: implemented` in `spec/stability.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn n_squared<T: Float>(sa1: T, ct1: T, p1: T, sa2: T, ct2: T, p2: T, grav: T) -> Result<T, Error>
//! pub fn n_squared_profile<T: Float>(sa: &[T], ct: &[T], p: &[T], grav: T, n2: &mut [T], p_mid: &mut [T]) -> Result<(), Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function `n_squared`
//! (arguments `a1` .. `a7` in the order of the signature). `n_squared_profile` has no fixture
//! rows: its route P test compares it with `n_squared` of each pair (bit-equal).
//!
//! Inputs of `n_squared`, in this order: `sa1` by `crate::error::check_positive("sa1", sa1)`,
//! `ct1` by `check_finite`, `p1` by `check_non_negative`, the same for `sa2`, `ct2`, `p2`; then
//! `p2 > p1` (else `InvalidInput` `"p2"`, the second bottle is deeper); then `grav` by
//! `check_positive("grav", grav)` (m/s^2; the caller gives the gravity). The result goes
//! through `crate::error::value`.
//!
//! Method, at the mid point `sa = (sa1 + sa2) / 2`, `ct = (ct1 + ct2) / 2`, `p = (p1 + p2) / 2`,
//! with `rho`, `alpha`, `beta` of `crate::ct_props` at that point (pass their errors through):
//!
//! ```text
//! n_squared = grav * grav * rho * (beta * (sa2 - sa1) - alpha * (ct2 - ct1)) / ((p2 - p1) * DBAR_TO_PA)
//! ```
//!
//! in 1/s^2 (`DBAR_TO_PA` of `crate::constants`). `n_squared_profile`: `sa`, `ct` and `p` have
//! the same length `n >= 2` (else `InvalidInput` `"ct"` or `"p"` for a length that differs
//! from `sa`, `"sa"` for `n < 2`), `n2` and `p_mid` have the length `n - 1` (else
//! `InvalidInput` `"n2"` or `"p_mid"`); then for each pair of neighbours `n2[i] = n_squared(..)`
//! and `p_mid[i] = (p[i] + p[i + 1]) / 2`, with iterators (`zip`, `windows`), no indexing. The
//! first error stops the profile. Fixture rows: `k = 32`.
