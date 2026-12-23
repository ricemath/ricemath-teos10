//! The buoyancy frequency squared `N^2` of a water column.
//!
//! Row `N-SQUARED`. Spec: `spec/stability.yaml`. Tests: `tests/stability.rs`.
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

use crate::constants::DBAR_TO_PA;
use crate::ct_props::{alpha, beta, rho};
use crate::error::{Error, check_finite, check_non_negative, check_positive, invalid, value};
use crate::float::Float;

/// Gives the squared buoyancy frequency `N^2` between two measurements, in 1/s^2. A positive value
/// means stable layers: the heavier water lies below the lighter water.
///
/// # Usage
///
/// Use this for two bottles; use [`n_squared_profile`] for a whole profile.
/// `sa1`, `sa2` are finite and positive Absolute Salinities (g/kg); `ct1`, `ct2`
/// are finite Conservative Temperatures (degrees C). `p1`, `p2` are finite,
/// nonnegative sea pressures (dbar), with `p2 > p1`; `grav` is finite and positive
/// (m/s^2). Supply gravity yourself. Zero salinity is not supported.
/// Use sea pressure, not absolute pressure, and Conservative, not in-situ temperature.
///
/// `N^2 = grav^2 rho (beta (sa2 - sa1) - alpha (ct2 - ct1)) / (DBAR_TO_PA (p2 - p1))`,
/// with [`rho`], [`alpha`] and [`beta`] evaluated at the arithmetic midpoint.
/// Positive values describe stable stratification.
///
/// # Errors
///
/// [`Error::InvalidInput`] names nonfinite inputs, nonpositive salinity or gravity,
/// negative pressure, or `"p2"` when `p2 <= p1`. Checks follow signature order,
/// with pressure ordering before gravity. Midpoint errors from [`rho`], [`alpha`]
/// and [`beta`] pass through, including invalid inputs caused by midpoint overflow.
/// [`Error::NoConvergence`] occurs if a midpoint temperature inversion fails;
/// [`Error::NoValue`] occurs if a midpoint property or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::n_squared;
/// let n2 = n_squared(35.0_f64, 10.0, 0.0, 35.0, 5.0, 1000.0, 9.81).unwrap();
/// assert!(n2 > 0.0); // Colder water below gives stable stratification.
/// ```
///
/// # How it fits
///
/// It calls [`rho`], [`alpha`] and [`beta`], so give
/// Conservative Temperature; [`ct_from_t`](crate::ct_from_t) makes it from in-situ temperature.
/// [`n_squared_profile`] does the same for a whole column. Background:
/// [Brunt-Vaisala
/// frequency](https://en.wikipedia.org/wiki/Brunt%E2%80%93V%C3%A4is%C3%A4l%C3%A4_frequency).
///
/// # See also
///
/// - [`n_squared_profile`]: fills caller-owned outputs for neighbouring bottles.
/// - [`rho`]: midpoint density from Absolute Salinity and Conservative Temperature.
/// - [`alpha`]: thermal expansion with respect to Conservative Temperature.
/// - [`beta`]: haline contraction at constant Conservative Temperature.
///
/// # Specification
/// Spec `spec/stability.yaml` range note (the function group): sa1, sa2 > 0; ct finite; p >= 0 and p2 > p1; grav > 0 (else `InvalidInput` with the name); profile lengths n >= 2, outputs n - 1
/// Input units: `sa1` g/kg; `ct1` degrees C; `p1` sea dbar; `sa2` g/kg; `ct2` degrees C; `p2` sea dbar; `grav` m/s^2. Result units: 1/s^2.
/// Citations: TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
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

/// Gives the squared buoyancy frequency `N^2` for each pair of neighbouring points of a profile, in
/// 1/s^2, and the mid pressure of each pair. Use it for a full cast from a ship or a float.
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
/// # How it fits
///
/// Convert in-situ temperatures with [`ct_from_t`](crate::ct_from_t) and practical salinities with
/// [`sa_from_sp`](crate::sa_from_sp) before you call it. [`n_squared`] does one
/// pair. Background: [Brunt-Vaisala
/// frequency](https://en.wikipedia.org/wiki/Brunt%E2%80%93V%C3%A4is%C3%A4l%C3%A4_frequency).
///
/// # See also
///
/// - [`n_squared`]: evaluates one pair without output slices.
/// - [`crate::ct_from_t`]: converts in-situ to Conservative Temperature for the profile.
/// - [`crate::sa_from_sp`]: converts Practical to Absolute Salinity with a supplied anomaly.
///
/// # Specification
/// Spec `spec/stability.yaml` range note (the function group): sa1, sa2 > 0; ct finite; p >= 0 and p2 > p1; grav > 0 (else `InvalidInput` with the name); profile lengths n >= 2, outputs n - 1
/// Input units: `sa` g/kg; `ct` degrees C; `p` sea dbar; `grav` m/s^2; `n2` 1/s^2; `p_mid` sea dbar. Result units: 1/s^2 and dbar (output slices).
/// Citations: TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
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

/// Midpoint terms of two bottles after the input checks of [`n_squared`] (no gravity).
/// Returns `(alpha, beta, d_ct, d_sa)` with differences upper minus lower.
fn pair_terms<T: Float>(
    sa1: T,
    ct1: T,
    p1: T,
    sa2: T,
    ct2: T,
    p2: T,
) -> Result<(T, T, T, T), Error> {
    check_positive("sa1", sa1)?;
    check_finite("ct1", ct1)?;
    check_non_negative("p1", p1)?;
    check_positive("sa2", sa2)?;
    check_finite("ct2", ct2)?;
    check_non_negative("p2", p2)?;
    if p2 <= p1 {
        return Err(invalid("p2", "must be greater than p1"));
    }
    let sa = (sa1 + sa2) / T::TWO;
    let ct = (ct1 + ct2) / T::TWO;
    let p = (p1 + p2) / T::TWO;
    Ok((alpha(sa, ct, p)?, beta(sa, ct, p)?, ct1 - ct2, sa1 - sa2))
}

/// Turner angle of two bottles, in degrees.
///
/// # Usage
///
/// Use this for two bottles; use [`turner_profile`] for a profile. Inputs as for
/// [`n_squared`] without gravity: finite positive `sa1`, `sa2` (g/kg), finite `ct1`,
/// `ct2` (degrees C), sea pressures `p2 > p1 >= 0` (dbar); bottle 1 is the upper one.
///
/// `Tu = atan2(alpha d_ct + beta d_sa, alpha d_ct - beta d_sa)` in degrees, with
/// `d_ct = ct1 - ct2`, `d_sa = sa1 - sa2` and [`alpha`], [`beta`] at the midpoint.
/// Between -45 and 45 degrees the column is unstable in density; above 45 is salt
/// fingering, below -45 diffusive convection.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad input in signature order, or `"p2"` when
/// `p2 <= p1`. Errors of [`alpha`] and [`beta`] pass through. [`Error::NoValue`] when
/// the result is not finite.
///
/// # Examples
///
/// ```
/// let tu = ricemath_teos10::stability::turner_angle(35.0_f64, 15.0, 0.0, 34.97, 14.8, 10.0)
///     .unwrap();
/// assert!(tu > 45.0); // Warm, salty water above cold, fresh water: salt fingering.
/// ```
///
/// # See also
///
/// - [`stability_ratio`]: the density ratio of the same pair.
/// - [`turner_profile`]: the angle for each neighbour pair of a profile.
///
/// # Specification
/// Spec `spec/turner.yaml` range note (the function group): sa1, sa2 > 0; ct finite; p >= 0 and p2 > p1; `R_rho` `NoValue` when dSA = 0; |lat| <= 90; z finite and <= 0 (m); profile lengths n >= 2, outputs n - 1
/// Input units: `sa1` g/kg; `ct1` degrees C; `p1` sea dbar; `sa2` g/kg; `ct2` degrees C; `p2` sea dbar. Result units: degrees.
/// Citations: TEOS-10 manual (read: none; locator: "missing"); Moritz (read: none; locator: "missing").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn turner_angle<T: Float>(sa1: T, ct1: T, p1: T, sa2: T, ct2: T, p2: T) -> Result<T, Error> {
    let (al, be, d_ct, d_sa) = pair_terms(sa1, ct1, p1, sa2, ct2, p2)?;
    let radians = (al * d_ct + be * d_sa).atan2(al * d_ct - be * d_sa);
    value(radians * T::from_f64(180.0 / core::f64::consts::PI))
}

/// Stability ratio `R_rho` of two bottles (no unit).
///
/// # Usage
///
/// Use this for two bottles; use [`turner_profile`] for a profile. Inputs and order as
/// for [`turner_angle`]. `R_rho = alpha d_ct / (beta d_sa)` at the midpoint, with
/// `d_ct = ct1 - ct2` and `d_sa = sa1 - sa2`. Values above 1 are salt fingering;
/// between 0 and 1 diffusive; negative values are density unstable.
///
/// # Errors
///
/// As [`turner_angle`]. [`Error::NoValue`] also when `d_sa` is 0.
///
/// # Examples
///
/// ```
/// let r = ricemath_teos10::stability::stability_ratio(35.0_f64, 15.0, 0.0, 34.97, 14.8, 10.0)
///     .unwrap();
/// assert!(r > 1.0); // Salt fingering.
/// ```
///
/// # See also
///
/// - [`turner_angle`]: the same pair as an angle.
/// - [`turner_profile`]: both quantities for each neighbour pair of a profile.
///
/// # Specification
/// Spec `spec/turner.yaml` range note (the function group): sa1, sa2 > 0; ct finite; p >= 0 and p2 > p1; `R_rho` `NoValue` when dSA = 0; |lat| <= 90; z finite and <= 0 (m); profile lengths n >= 2, outputs n - 1
/// Input units: `sa1` g/kg; `ct1` degrees C; `p1` sea dbar; `sa2` g/kg; `ct2` degrees C; `p2` sea dbar. Result units: dimensionless.
/// Citations: TEOS-10 manual (read: none; locator: "missing"); Moritz (read: none; locator: "missing").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn stability_ratio<T: Float>(sa1: T, ct1: T, p1: T, sa2: T, ct2: T, p2: T) -> Result<T, Error> {
    let (al, be, d_ct, d_sa) = pair_terms(sa1, ct1, p1, sa2, ct2, p2)?;
    if d_sa == T::ZERO {
        return Err(Error::NoValue {
            reason: "the salinity difference is zero",
        });
    }
    value(al * d_ct / (be * d_sa))
}

/// Turner angle (degrees) and stability ratio for each neighbour pair of a profile.
///
/// # Usage
///
/// Use this for a profile; use [`turner_angle`] for one pair. `sa`, `ct`, `p` have equal
/// length `n >= 2`; the outputs `tu`, `rsubrho`, `p_mid` have length `n - 1`. Order
/// bottles from shallow to deep. `p_mid` is the arithmetic pressure midpoint (dbar).
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"sa"` (fewer than two bottles), then `"ct"`, `"p"`,
/// `"tu"`, `"rsubrho"`, `"p_mid"` for a length mismatch, in that order. Each pair passes
/// through the errors of [`turner_angle`] and [`stability_ratio`]. The first error stops
/// the profile; earlier pairs remain written.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::stability::turner_profile;
/// let (mut tu, mut rr, mut mid) = ([0.0_f64], [0.0], [0.0]);
/// turner_profile(&[35.0, 34.97], &[15.0, 14.8], &[0.0, 10.0], &mut tu, &mut rr, &mut mid)
///     .unwrap();
/// assert!(tu[0] > 45.0);
/// assert_eq!(mid[0], 5.0); // dbar
/// ```
///
/// # See also
///
/// - [`turner_angle`]: one pair, angle only.
/// - [`stability_ratio`]: one pair, ratio only.
///
/// # Specification
/// Spec `spec/turner.yaml` range note (the function group): sa1, sa2 > 0; ct finite; p >= 0 and p2 > p1; `R_rho` `NoValue` when dSA = 0; |lat| <= 90; z finite and <= 0 (m); profile lengths n >= 2, outputs n - 1
/// Input units: `sa` g/kg; `ct` degrees C; `p` sea dbar; `tu` degrees; `rsubrho` dimensionless; `p_mid` sea dbar. Result units: degrees, dimensionless and dbar (output slices).
/// Citations: TEOS-10 manual (read: none; locator: "missing"); Moritz (read: none; locator: "missing").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn turner_profile<T: Float>(
    sa: &[T],
    ct: &[T],
    p: &[T],
    tu: &mut [T],
    rsubrho: &mut [T],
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
    if tu.len() != sa.len() - 1 {
        return Err(invalid("tu", "length must equal sa length minus one"));
    }
    if rsubrho.len() != sa.len() - 1 {
        return Err(invalid("rsubrho", "length must equal sa length minus one"));
    }
    if p_mid.len() != sa.len() - 1 {
        return Err(invalid("p_mid", "length must equal sa length minus one"));
    }
    for (((salinities, temperatures), pressures), ((angle, ratio), mid)) in sa
        .windows(2)
        .zip(ct.windows(2))
        .zip(p.windows(2))
        .zip(tu.iter_mut().zip(rsubrho.iter_mut()).zip(p_mid.iter_mut()))
    {
        let ([sa1, sa2], [ct1, ct2], [p1, p2]) = (salinities, temperatures, pressures) else {
            continue; // Each window has exactly two elements.
        };
        *angle = turner_angle(*sa1, *ct1, *p1, *sa2, *ct2, *p2)?;
        *ratio = stability_ratio(*sa1, *ct1, *p1, *sa2, *ct2, *p2)?;
        *mid = (*p1 + *p2) / T::TWO;
    }
    Ok(())
}

/// Gravity from latitude and height, in m/s^2.
///
/// # Usage
///
/// `lat` is the latitude in degrees, finite with `|lat| <= 90`; `z` is the height in
/// metres, finite and at most 0 (negative below the surface). The result feeds the
/// `grav` argument of [`n_squared`].
///
/// `s = sin^2(lat)`, `g = 9.780327 (1 + (5.2792e-3 + 2.32e-5 s) s) (1 - 2.26e-7 z)`.
/// The sine is computed by `libm` in `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] with `"lat"` or `"z"` (checked in that order).
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// let g = ricemath_teos10::stability::grav(0.0_f64, 0.0).unwrap();
/// assert_eq!(g, 9.780_327);
/// ```
///
/// # See also
///
/// - [`n_squared`]: takes the gravity this function returns.
///
/// # Specification
/// Spec `spec/turner.yaml` range note (the function group): sa1, sa2 > 0; ct finite; p >= 0 and p2 > p1; `R_rho` `NoValue` when dSA = 0; |lat| <= 90; z finite and <= 0 (m); profile lengths n >= 2, outputs n - 1
/// Input units: `lat` degrees; `z` m. Result units: m/s^2.
/// Citations: TEOS-10 manual (read: none; locator: "missing"); Moritz (read: none; locator: "missing").
/// f32: the sine and its square use f64 before conversion to f32; the remaining arithmetic uses f32.
pub fn grav<T: Float>(lat: T, z: T) -> Result<T, Error> {
    if !lat.is_finite() || lat.abs() > T::from_f64(90.0) {
        return Err(invalid("lat", "must be finite, absolute value at most 90"));
    }
    if !z.is_finite() || z > T::ZERO {
        return Err(invalid("z", "must be finite and at most 0"));
    }
    let sine = libm::sin(lat.to_f64() * (core::f64::consts::PI / 180.0));
    let s = T::from_f64(sine * sine);
    value(
        T::from_f64(9.780_327)
            * (T::ONE + (T::from_f64(5.2792e-3) + T::from_f64(2.32e-5) * s) * s)
            * (T::ONE - T::from_f64(2.26e-7) * z),
    )
}

// ---- Uncertain forms (part 6): stability functions with exact derivatives. ----

use crate::ct_props::{D, rho_alpha_beta_d};
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, corner_p, corner_u,
    propagate_call, std_from_gradient, u_call, upper_near,
};

/// The gradient `[sa1, ct1, p1, sa2, ct2, p2, grav]` of `n_squared`.
fn n_squared_gradient(
    v: [f64; 7],
    _need: [bool; 7],
    _u: [f64; 7],
    _r: Option<&[[f64; 7]; 7]>,
) -> Result<[f64; 7], UncertainError> {
    let [sa1, ct1, p1, sa2, ct2, p2, g] = v;
    let mid = [
        f64::midpoint(sa1, sa2),
        f64::midpoint(ct1, ct2),
        f64::midpoint(p1, p2),
    ];
    let [r, al, be] = rho_alpha_beta_d(mid)?;
    let (ds, dc, dp) = (sa2 - sa1, ct2 - ct1, p2 - p1);
    let inner = be.v * ds - al.v * dc;
    let x = r.v * inner;
    let at = |a: &D, i: usize| a.d.get(i).copied().unwrap_or(0.0);
    let xm = |i: usize| at(&r, i) * inner + r.v * (at(&be, i) * ds - at(&al, i) * dc);
    let c = g * g / (dp * DBAR_TO_PA);
    Ok([
        c * (0.5 * xm(0) - r.v * be.v),
        c * (0.5 * xm(1) + r.v * al.v),
        c * (0.5 * xm(2) + x / dp),
        c * (0.5 * xm(0) + r.v * be.v),
        c * (0.5 * xm(1) - r.v * al.v),
        c * (0.5 * xm(2) - x / dp),
        2.0 * g * x / (dp * DBAR_TO_PA),
    ])
}

fn n_squared_near(
    v: [f64; 7],
    u: [f64; 7],
    _r: Option<&[[f64; 7]; 7]>,
) -> (Option<&'static str>, f64) {
    let _ = (v, u);
    (None, 0.0)
}

/// The terms `a = alpha (ct1 - ct2)` and `b = beta (sa1 - sa2)` with their gradients.
fn ab_terms(v: [f64; 6]) -> Result<([f64; 2], [[f64; 6]; 2]), UncertainError> {
    let [sa1, ct1, p1, sa2, ct2, p2] = v;
    let mid = [
        f64::midpoint(sa1, sa2),
        f64::midpoint(ct1, ct2),
        f64::midpoint(p1, p2),
    ];
    let [_, al, be] = rho_alpha_beta_d(mid)?;
    let (dct, dsa) = (ct1 - ct2, sa1 - sa2);
    let mut da = [0.0_f64; 6];
    let mut db = [0.0_f64; 6];
    for (i, (a, b)) in da.iter_mut().zip(db.iter_mut()).enumerate() {
        let m = i % 3;
        *a = 0.5 * al.d.get(m).copied().unwrap_or(0.0) * dct;
        *b = 0.5 * be.d.get(m).copied().unwrap_or(0.0) * dsa;
    }
    da[1] += al.v;
    da[4] -= al.v;
    db[0] += be.v;
    db[3] -= be.v;
    Ok(([al.v * dct, be.v * dsa], [da, db]))
}

fn turner_angle_gradient(
    v: [f64; 6],
    _need: [bool; 6],
    u: [f64; 6],
    r: Option<&[[f64; 6]; 6]>,
) -> Result<[f64; 6], UncertainError> {
    let ([a, b], [da, db]) = ab_terms(v)?;
    let sa = std_from_gradient(&da, &u, r);
    let sb = std_from_gradient(&db, &u, r);
    let rr = a * a + b * b;
    if rr <= 4.0 * (sa * sa + sb * sb) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "sa1, ct1, sa2 and ct2: the angle depends on the direction near the point where both density terms are 0",
        }));
    }
    let k = 180.0 / core::f64::consts::PI / rr;
    let mut g = [0.0_f64; 6];
    for (o, (x, y)) in g.iter_mut().zip(da.iter().zip(db.iter())) {
        *o = k * (a * y - b * x);
    }
    Ok(g)
}

fn turner_angle_near(
    v: [f64; 6],
    u: [f64; 6],
    _r: Option<&[[f64; 6]; 6]>,
) -> (Option<&'static str>, f64) {
    let _ = (v, u);
    (None, 0.0)
}

fn stability_ratio_gradient(
    v: [f64; 6],
    _need: [bool; 6],
    _u: [f64; 6],
    _r: Option<&[[f64; 6]; 6]>,
) -> Result<[f64; 6], UncertainError> {
    let ([a, b], [da, db]) = ab_terms(v)?;
    let mut g = [0.0_f64; 6];
    for (o, (x, y)) in g.iter_mut().zip(da.iter().zip(db.iter())) {
        *o = (x * b - a * y) / (b * b);
    }
    Ok(g)
}

fn stability_ratio_near(
    v: [f64; 6],
    u: [f64; 6],
    _r: Option<&[[f64; 6]; 6]>,
) -> (Option<&'static str>, f64) {
    let _ = (v, u);
    (None, 0.0)
}

fn grav_gradient(
    v: [f64; 2],
    _need: [bool; 2],
    _u: [f64; 2],
    _r: Option<&[[f64; 2]; 2]>,
) -> Result<[f64; 2], UncertainError> {
    let [lat, z] = v;
    let rad = lat * (core::f64::consts::PI / 180.0);
    let (sn, cs) = (libm::sin(rad), libm::cos(rad));
    if !(sn.is_finite() && cs.is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "lat: the slope is not finite",
        }));
    }
    let s = sn * sn;
    let ds = 2.0 * sn * cs * (core::f64::consts::PI / 180.0);
    let depth = 1.0 - 2.26e-7 * z;
    let bracket = 1.0 + (5.2792e-3 + 2.32e-5 * s) * s;
    Ok([
        9.780_327 * depth * (5.2792e-3 + 2.0 * 2.32e-5 * s) * ds,
        -9.780_327 * bracket * 2.26e-7,
    ])
}

fn grav_near(v: [f64; 2], u: [f64; 2], _r: Option<&[[f64; 2]; 2]>) -> (Option<&'static str>, f64) {
    let a = [v[0].abs(), v[1]];
    (
        upper_near(&a, &u, [Some(90.0), Some(0.0)], ["lat", "z"]),
        0.0,
    )
}

/// Gives [`n_squared`] with a standard deviation, from one [`Measured`] for each of `sa1`, `ct1`, `p1`, `sa2`, `ct2`, `p2`, `grav`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input whose nominal value +/- 2 `std_dev`
/// leaves its range or reaches a corner.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`n_squared`]. The result is in 1/s^2.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`n_squared`]; [`UncertainError::Unavailable`] when
/// the slope is infinite, has no single value, or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::stability::{n_squared, n_squared_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = n_squared_u(Measured::new(34.5_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(100.0), Measured::new(34.7, 0.01).unwrap(), Measured::exact(9.0), Measured::exact(200.0), Measured::exact(9.81)).unwrap();
/// assert_eq!(r.value.to_bits(), n_squared(34.5_f64, 10.0, 100.0, 34.7, 9.0, 200.0, 9.81).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`n_squared_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`n_squared`]: the plain call.
pub fn n_squared_u<T: Float>(
    sa1: Measured<T>,
    ct1: Measured<T>,
    p1: Measured<T>,
    sa2: Measured<T>,
    ct2: Measured<T>,
    p2: Measured<T>,
    grav: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = n_squared(
        sa1.value(),
        ct1.value(),
        p1.value(),
        sa2.value(),
        ct2.value(),
        p2.value(),
        grav.value(),
    )?;
    let vf = [
        sa1.value(),
        ct1.value(),
        p1.value(),
        sa2.value(),
        ct2.value(),
        p2.value(),
        grav.value(),
    ]
    .map(Float::to_f64);
    let uf = [
        sa1.std_dev(),
        ct1.std_dev(),
        p1.std_dev(),
        sa2.std_dev(),
        ct2.std_dev(),
        p2.std_dev(),
        grav.std_dev(),
    ]
    .map(Float::to_f64);
    let rfr: Option<&[[f64; 7]; 7]> = None;
    let r = u_call(
        plain,
        [
            sa1.value(),
            ct1.value(),
            p1.value(),
            sa2.value(),
            ct2.value(),
            p2.value(),
            grav.value(),
        ],
        [
            sa1.std_dev(),
            ct1.std_dev(),
            p1.std_dev(),
            sa2.std_dev(),
            ct2.std_dev(),
            p2.std_dev(),
            grav.std_dev(),
        ],
        [true, false, true, true, false, true, true],
        ["sa1", "ct1", "p1", "sa2", "ct2", "p2", "grav"],
        |v, need| n_squared_gradient(v, need, uf, rfr),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        n_squared_near(vf, uf, rfr)
    };
    Ok(corner_u(r, near, step))
}

/// Gives [`n_squared`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite or has no single value gives
/// [`UncertainError::Unavailable`].
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::stability::n_squared_propagate;
/// let r = n_squared_propagate([34.5_f64, 10.0, 100.0, 34.7, 9.0, 200.0, 9.81], [0.01, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`n_squared_u`]: one measured number for each input.
/// - [`n_squared`]: the plain call.
pub fn n_squared_propagate<T: Float>(
    value: [T; 7],
    std_dev: [T; 7],
    correlation: Option<&[[T; 7]; 7]>,
) -> Result<Propagated<T, 7>, UncertainError> {
    let [sa1, ct1, p1, sa2, ct2, p2, grav] = value;
    let plain = n_squared(sa1, ct1, p1, sa2, ct2, p2, grav)?;
    let vf = value.map(Float::to_f64);
    let uf = std_dev.map(Float::to_f64);
    let rf = correlation.map(|r| r.map(|row| row.map(Float::to_f64)));
    let rfr = rf.as_ref();
    let r = propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true, true, false, true, true],
        ["sa1", "ct1", "p1", "sa2", "ct2", "p2", "grav"],
        |v, need| n_squared_gradient(v, need, uf, rfr),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        n_squared_near(vf, uf, rfr)
    };
    Ok(corner_p(r, near, step))
}

/// Gives [`turner_angle`] with a standard deviation, from one [`Measured`] for each of `sa1`, `ct1`, `p1`, `sa2`, `ct2`, `p2`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input whose nominal value +/- 2 `std_dev`
/// leaves its range or reaches a corner. Where both density-ratio terms are 0 the angle depends on the direction: the output is unavailable within 2 `std_dev` of that point.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`turner_angle`]. The result is in degrees.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`turner_angle`]; [`UncertainError::Unavailable`] when
/// the slope is infinite, has no single value, or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::stability::{turner_angle, turner_angle_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = turner_angle_u(Measured::new(34.5_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(100.0), Measured::new(34.7, 0.01).unwrap(), Measured::exact(9.0), Measured::exact(200.0)).unwrap();
/// assert_eq!(r.value.to_bits(), turner_angle(34.5_f64, 10.0, 100.0, 34.7, 9.0, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`turner_angle_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`turner_angle`]: the plain call.
pub fn turner_angle_u<T: Float>(
    sa1: Measured<T>,
    ct1: Measured<T>,
    p1: Measured<T>,
    sa2: Measured<T>,
    ct2: Measured<T>,
    p2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = turner_angle(
        sa1.value(),
        ct1.value(),
        p1.value(),
        sa2.value(),
        ct2.value(),
        p2.value(),
    )?;
    let vf = [
        sa1.value(),
        ct1.value(),
        p1.value(),
        sa2.value(),
        ct2.value(),
        p2.value(),
    ]
    .map(Float::to_f64);
    let uf = [
        sa1.std_dev(),
        ct1.std_dev(),
        p1.std_dev(),
        sa2.std_dev(),
        ct2.std_dev(),
        p2.std_dev(),
    ]
    .map(Float::to_f64);
    let rfr: Option<&[[f64; 6]; 6]> = None;
    let r = u_call(
        plain,
        [
            sa1.value(),
            ct1.value(),
            p1.value(),
            sa2.value(),
            ct2.value(),
            p2.value(),
        ],
        [
            sa1.std_dev(),
            ct1.std_dev(),
            p1.std_dev(),
            sa2.std_dev(),
            ct2.std_dev(),
            p2.std_dev(),
        ],
        [true, false, true, true, false, true],
        ["sa1", "ct1", "p1", "sa2", "ct2", "p2"],
        |v, need| turner_angle_gradient(v, need, uf, rfr),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        turner_angle_near(vf, uf, rfr)
    };
    Ok(corner_u(r, near, step))
}

/// Gives [`turner_angle`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite or has no single value gives
/// [`UncertainError::Unavailable`]. Where both density-ratio terms are 0 the angle depends on the direction: the output is unavailable within 2 `std_dev` of that point.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::stability::turner_angle_propagate;
/// let r = turner_angle_propagate([34.5_f64, 10.0, 100.0, 34.7, 9.0, 200.0], [0.01, 0.0, 0.0, 0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`turner_angle_u`]: one measured number for each input.
/// - [`turner_angle`]: the plain call.
pub fn turner_angle_propagate<T: Float>(
    value: [T; 6],
    std_dev: [T; 6],
    correlation: Option<&[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    let [sa1, ct1, p1, sa2, ct2, p2] = value;
    let plain = turner_angle(sa1, ct1, p1, sa2, ct2, p2)?;
    let vf = value.map(Float::to_f64);
    let uf = std_dev.map(Float::to_f64);
    let rf = correlation.map(|r| r.map(|row| row.map(Float::to_f64)));
    let rfr = rf.as_ref();
    let r = propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true, true, false, true],
        ["sa1", "ct1", "p1", "sa2", "ct2", "p2"],
        |v, need| turner_angle_gradient(v, need, uf, rfr),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        turner_angle_near(vf, uf, rfr)
    };
    Ok(corner_p(r, near, step))
}

/// Gives [`stability_ratio`] with a standard deviation, from one [`Measured`] for each of `sa1`, `ct1`, `p1`, `sa2`, `ct2`, `p2`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input whose nominal value +/- 2 `std_dev`
/// leaves its range or reaches a corner.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`stability_ratio`]. The result is in 1.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`stability_ratio`]; [`UncertainError::Unavailable`] when
/// the slope is infinite, has no single value, or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::stability::{stability_ratio, stability_ratio_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = stability_ratio_u(Measured::new(34.5_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(100.0), Measured::new(34.7, 0.01).unwrap(), Measured::exact(9.0), Measured::exact(200.0)).unwrap();
/// assert_eq!(r.value.to_bits(), stability_ratio(34.5_f64, 10.0, 100.0, 34.7, 9.0, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`stability_ratio_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`stability_ratio`]: the plain call.
pub fn stability_ratio_u<T: Float>(
    sa1: Measured<T>,
    ct1: Measured<T>,
    p1: Measured<T>,
    sa2: Measured<T>,
    ct2: Measured<T>,
    p2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = stability_ratio(
        sa1.value(),
        ct1.value(),
        p1.value(),
        sa2.value(),
        ct2.value(),
        p2.value(),
    )?;
    let vf = [
        sa1.value(),
        ct1.value(),
        p1.value(),
        sa2.value(),
        ct2.value(),
        p2.value(),
    ]
    .map(Float::to_f64);
    let uf = [
        sa1.std_dev(),
        ct1.std_dev(),
        p1.std_dev(),
        sa2.std_dev(),
        ct2.std_dev(),
        p2.std_dev(),
    ]
    .map(Float::to_f64);
    let rfr: Option<&[[f64; 6]; 6]> = None;
    let r = u_call(
        plain,
        [
            sa1.value(),
            ct1.value(),
            p1.value(),
            sa2.value(),
            ct2.value(),
            p2.value(),
        ],
        [
            sa1.std_dev(),
            ct1.std_dev(),
            p1.std_dev(),
            sa2.std_dev(),
            ct2.std_dev(),
            p2.std_dev(),
        ],
        [true, false, true, true, false, true],
        ["sa1", "ct1", "p1", "sa2", "ct2", "p2"],
        |v, need| stability_ratio_gradient(v, need, uf, rfr),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        stability_ratio_near(vf, uf, rfr)
    };
    Ok(corner_u(r, near, step))
}

/// Gives [`stability_ratio`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite or has no single value gives
/// [`UncertainError::Unavailable`].
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::stability::stability_ratio_propagate;
/// let r = stability_ratio_propagate([34.5_f64, 10.0, 100.0, 34.7, 9.0, 200.0], [0.01, 0.0, 0.0, 0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`stability_ratio_u`]: one measured number for each input.
/// - [`stability_ratio`]: the plain call.
pub fn stability_ratio_propagate<T: Float>(
    value: [T; 6],
    std_dev: [T; 6],
    correlation: Option<&[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    let [sa1, ct1, p1, sa2, ct2, p2] = value;
    let plain = stability_ratio(sa1, ct1, p1, sa2, ct2, p2)?;
    let vf = value.map(Float::to_f64);
    let uf = std_dev.map(Float::to_f64);
    let rf = correlation.map(|r| r.map(|row| row.map(Float::to_f64)));
    let rfr = rf.as_ref();
    let r = propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true, true, false, true],
        ["sa1", "ct1", "p1", "sa2", "ct2", "p2"],
        |v, need| stability_ratio_gradient(v, need, uf, rfr),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        stability_ratio_near(vf, uf, rfr)
    };
    Ok(corner_p(r, near, step))
}

/// Gives [`grav`] with a standard deviation, from one [`Measured`] for each of `lat`, `z`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input whose nominal value +/- 2 `std_dev`
/// leaves its range or reaches a corner. The warning names `lat` or `z` when +/- 2 `std_dev` passes its upper limit.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`grav`]. The result is in m/s^2.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`grav`]; [`UncertainError::Unavailable`] when
/// the slope is infinite, has no single value, or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::stability::{grav, grav_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = grav_u(Measured::new(45.0_f64, 0.1).unwrap(), Measured::exact(-100.0)).unwrap();
/// assert_eq!(r.value.to_bits(), grav(45.0_f64, -100.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`grav_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`grav`]: the plain call.
pub fn grav_u<T: Float>(lat: Measured<T>, z: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = grav(lat.value(), z.value())?;
    let vf = [lat.value(), z.value()].map(Float::to_f64);
    let uf = [lat.std_dev(), z.std_dev()].map(Float::to_f64);
    let rfr: Option<&[[f64; 2]; 2]> = None;
    let r = u_call(
        plain,
        [lat.value(), z.value()],
        [lat.std_dev(), z.std_dev()],
        [false, false],
        ["lat", "z"],
        |v, need| grav_gradient(v, need, uf, rfr),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        grav_near(vf, uf, rfr)
    };
    Ok(corner_u(r, near, step))
}

/// Gives [`grav`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite or has no single value gives
/// [`UncertainError::Unavailable`]. The warning names `lat` or `z` when +/- 2 `std_dev` passes its upper limit.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::stability::grav_propagate;
/// let r = grav_propagate([45.0_f64, -100.0], [0.1, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`grav_u`]: one measured number for each input.
/// - [`grav`]: the plain call.
pub fn grav_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [lat, z] = value;
    let plain = grav(lat, z)?;
    let vf = value.map(Float::to_f64);
    let uf = std_dev.map(Float::to_f64);
    let rf = correlation.map(|r| r.map(|row| row.map(Float::to_f64)));
    let rfr = rf.as_ref();
    let r = propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [false, false],
        ["lat", "z"],
        |v, need| grav_gradient(v, need, uf, rfr),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        grav_near(vf, uf, rfr)
    };
    Ok(corner_p(r, near, step))
}
