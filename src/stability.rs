/// Buoyancy frequency squared for each neighbour pair of a profile, in 1/s^2.
///
/// # Usage
///
/// Use this for a profile; use [`n_squared`] for a single pair of bottles.
/// `sa`, `ct`, `p` have equal length `n >= 2`; outputs `n2`, `p_mid` have length `n - 1`.
/// `sa` is finite and positive Absolute Salinity (g/kg); `ct` is finite Conservative
/// Temperature (degrees C); `p` is finite, nonnegative, strictly increasing sea
/// pressure (dbar). `grav` is finite and positive (m/s^2), supplied by the caller.
/// Do not use zero salinity or in-situ temperature. Outputs are `N^2` (1/s^2)
/// and arithmetic pressure midpoints (dbar); order bottles from shallow to deep.
///
/// # Errors
///
/// [`Error::InvalidInput`] names an invalid length (`"sa"` for fewer than two bottles,
/// then `"ct"`, `"p"`, `"n2"`, `"p_mid"` for mismatches, checked in that order).
/// Each pair passes through [`n_squared`] errors: [`Error::InvalidInput`] for invalid
/// bottle inputs or gravity, [`Error::NoConvergence`] for failed temperature inversions,
/// and [`Error::NoValue`] for nonfinite properties or results.
/// The first error stops evaluation; earlier pairs remain written.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::n_squared_profile;
/// let mut n2 = [0.0];
/// let mut p_mid = [0.0];
/// n_squared_profile(
///     &[35.0_f64, 35.0], &[10.0, 5.0], &[0.0, 1000.0], 9.81,
///     &mut n2, &mut p_mid,
/// ).unwrap();
/// assert!(n2[0] > 0.0); // Stable stratification, in 1/s^2.
/// assert_eq!(p_mid[0], 500.0); // dbar
/// ```
///
/// # See also
///
/// - [`n_squared`]: evaluates one pair without output slices.
/// - [`crate::ct_from_t`]: converts in-situ to Conservative Temperature for the profile.
/// - [`crate::sa_from_sp`]: converts Practical to Absolute Salinity with a supplied anomaly.
pub fn n_squared_profile<T: Float>(sa: &[T], ct: &[T], p: &[T], grav: T, n2: &mut [T], p_mid: &mut [T]) -> Result<(), Error>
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

use crate::constants::DBAR_TO_PA;
use crate::ct_props::{alpha, beta, rho};
use crate::error::{Error, check_finite, check_non_negative, check_positive, invalid, value};
use crate::float::Float;

/// Buoyancy frequency squared of two bottles, in 1/s^2.
///
/// `N^2 = grav^2 rho (beta (sa2 - sa1) - alpha (ct2 - ct1)) / (DBAR_TO_PA (p2 - p1))`,
/// with density `rho`, thermal expansion `alpha` and haline contraction `beta` evaluated
/// at the arithmetic midpoint. Positive values describe stable stratification.
/// Salinities are finite and positive (g/kg), Conservative Temperatures are finite
/// (degrees C), sea pressures are finite and nonnegative (dbar), with `p2 > p1`.
/// Caller-given gravity `grav` is finite and positive (m/s^2).
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument in signature order;
/// the pressure ordering check (`"p2"`) precedes the gravity check.
/// Errors from [`rho`], [`alpha`] and [`beta`] pass through.
/// [`Error::NoValue`] reports a nonfinite result.
///
/// # Example
///
/// ```
/// let n2 = ricemath_teos10::stability::n_squared(
///     35.0_f64, 10.0, 0.0, 35.0, 5.0, 1000.0, 9.81,
/// ).unwrap();
/// assert!(n2 > 0.0 && n2 < 1e-3); // 1/s^2
/// ```
pub fn n_squared<T: Float>(
    sa1: T,
    ct1: T,
    p1: T,
    sa2: T,
    ct2: T,
    p2: T,
    grav: T,
) -> Result<T, Error> {
    check_positive("sa1", sa1)?;
    check_finite("ct1", ct1)?;
    check_non_negative("p1", p1)?;
    check_positive("sa2", sa2)?;
    check_finite("ct2", ct2)?;
    check_non_negative("p2", p2)?;
    if p2 <= p1 {
        return Err(invalid("p2", "must be greater than p1"));
    }
    check_positive("grav", grav)?;
    let sa = (sa1 + sa2) / T::TWO;
    let ct = (ct1 + ct2) / T::TWO;
    let p = (p1 + p2) / T::TWO;
    let density = rho(sa, ct, p)?;
    let expansion = alpha(sa, ct, p)?;
    let contraction = beta(sa, ct, p)?;
    value(
        grav * grav * density * (contraction * (sa2 - sa1) - expansion * (ct2 - ct1))
            / ((p2 - p1) * T::from_f64(DBAR_TO_PA)),
    )
}

/// Buoyancy frequency squared for each neighbour pair of a profile, in 1/s^2.
///
/// Applies [`n_squared`], `grav^2 rho (beta dSA - alpha dCT) / (DBAR_TO_PA dp)`,
/// to each pair and writes its arithmetic pressure midpoint to `p_mid` (dbar).
/// `sa`, `ct` and `p` must have the same length `n >= 2`; `n2` and `p_mid` must
/// have length `n - 1`. Salinities are finite and positive (g/kg), Conservative
/// Temperatures are finite (degrees C), sea pressures are finite, nonnegative and
/// strictly increasing (dbar). Gravity is finite and positive (m/s^2).
///
/// # Errors
///
/// [`Error::InvalidInput`] names an invalid length (`"sa"`, `"ct"`, `"p"`, `"n2"`,
/// `"p_mid"`, checked in that order). Each pair passes through errors from
/// [`n_squared`]. The first error stops evaluation; earlier pairs remain written.
///
/// # Example
///
/// ```
/// let mut n2 = [0.0];
/// let mut p_mid = [0.0];
/// ricemath_teos10::stability::n_squared_profile(
///     &[35.0_f64, 35.0], &[10.0, 5.0], &[0.0, 1000.0], 9.81,
///     &mut n2, &mut p_mid,
/// ).unwrap();
/// assert!(n2[0] > 0.0 && n2[0] < 1e-3); // 1/s^2
/// assert!((p_mid[0] - 500.0).abs() < 1e-10); // dbar
/// ```
pub fn n_squared_profile<T: Float>(
    sa: &[T],
    ct: &[T],
    p: &[T],
    grav: T,
    n2: &mut [T],
    p_mid: &mut [T],
) -> Result<(), Error> {
    if sa.len() < 2 {
        return Err(invalid("sa", "must contain at least two bottles"));
    }
    if ct.len() != sa.len() {
        return Err(invalid("ct", "length must equal sa length"));
    }
    if p.len() != sa.len() {
        return Err(invalid("p", "length must equal sa length"));
    }
    if n2.len() != sa.len() - 1 {
        return Err(invalid("n2", "length must equal sa length minus one"));
    }
    if p_mid.len() != sa.len() - 1 {
        return Err(invalid("p_mid", "length must equal sa length minus one"));
    }
    for (((salinities, temperatures), pressures), (out, mid)) in sa
        .windows(2)
        .zip(ct.windows(2))
        .zip(p.windows(2))
        .zip(n2.iter_mut().zip(p_mid.iter_mut()))
    {
        let ([sa1, sa2], [ct1, ct2], [p1, p2]) = (salinities, temperatures, pressures) else {
            continue; // Each window has exactly two elements.
        };
        *out = n_squared(*sa1, *ct1, *p1, *sa2, *ct2, *p2, grav)?;
        *mid = (*p1 + *p2) / T::TWO;
    }
    Ok(())
}
