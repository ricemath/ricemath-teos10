//! Potential enthalpy and Conservative Temperature, and their inverses.
//!
//! Row `CONSERVATIVE-TEMPERATURE`. Spec: `spec/conservative.yaml`.
//! Tests: `tests/conservative.rs`.
//!
//! Public functions (the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn pot_enthalpy_from_pt<T: Float>(sa: T, pt: T) -> Result<T, Error>
//! pub fn ct_from_pt<T: Float>(sa: T, pt: T) -> Result<T, Error>
//! pub fn pt_from_ct<T: Float>(sa: T, ct: T) -> Result<T, Error>
//! pub fn ct_from_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn t_from_ct<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (arguments in the order of the signature).
//!
//! Inputs, in the order of the arguments: `sa` by `crate::error::check_non_negative("sa", sa)`;
//! `pt`, `ct`, `t` by `crate::error::check_finite` (names `"pt"`, `"ct"`, `"t"`); `p` by
//! `check_non_negative("p", p)`. Each result goes through `crate::error::value`.
//!
//! Method, with `g`, `g_t`, `g_tt` from `crate::gibbs::gibbs_unchecked(.., sa, x, 0)` at the
//! sea pressure 0 and `T0`, `CP0` of `crate::constants`:
//!
//! ```text
//! h0(x)                 = g(sa, x, 0) - (T0 + x) * g_t(sa, x, 0)        (J/kg)
//! pot_enthalpy_from_pt  = h0(pt)
//! ct_from_pt            = h0(pt) / CP0                                    (degrees C)
//! pt_from_ct            = root of r(x) = h0(x) / CP0 - ct, r'(x) = -(T0 + x) * g_tt(sa, x, 0) / CP0,
//!                         by crate::solve::newton from x0 = ct
//! ct_from_t             = ct_from_pt(sa, crate::potential::pt0_from_t(sa, t, p))
//! t_from_ct             = crate::potential::pt_from_t(sa, pt_from_ct(sa, ct), 0, p)
//! ```
//!
//! `r'` is positive in the TEOS-10 range (`g_tt < 0`), so the root is unique. Fixture rows:
//! `k = 16` for `pot_enthalpy_from_pt` and `ct_from_pt`, `k = 32` for the three functions with
//! a root.
//!
//! Entropy conversions (spec `spec/entropy_conv.yaml`, tests `tests/entropy_conv.rs`):
//!
//! ```text
//! pub fn entropy_from_pt<T: Float>(sa: T, pt: T) -> Result<T, Error>
//! pub fn pt_from_entropy<T: Float>(sa: T, entropy: T) -> Result<T, Error>
//! pub fn entropy_from_ct<T: Float>(sa: T, ct: T) -> Result<T, Error>
//! pub fn ct_from_entropy<T: Float>(sa: T, entropy: T) -> Result<T, Error>
//! ```

use crate::constants::{CP0, T0};
use crate::error::{Error, check_finite, check_non_negative, check_state, value};
use crate::float::Float;
use crate::gibbs::gibbs_unchecked;
use crate::potential::{pt_from_t, pt0_from_t};
use crate::solve::newton;

/// Potential enthalpy at sea pressure zero, J/kg, without input or result checks.
fn h0<T: Float>(sa: T, x: T) -> T {
    gibbs_unchecked(0, 0, 0, sa, x, T::ZERO)
        - (T::from_f64(T0) + x) * gibbs_unchecked(0, 1, 0, sa, x, T::ZERO)
}

/// Specific entropy `-g_t(sa, pt, 0)`, J/(kg K), from potential temperature.
///
/// `sa` is Absolute Salinity (g/kg, finite and at least zero); `pt` is the potential
/// temperature at sea pressure zero (degrees C, ITS-90, finite).
///
/// # Usage
///
/// Use to obtain specific entropy from potential temperature.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"` or `"pt"` for an invalid input, checked in
/// argument order; [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::entropy_from_pt;
/// let cold = entropy_from_pt(35.0_f64, 5.0).unwrap();
/// let warm = entropy_from_pt(35.0_f64, 10.0).unwrap();
/// assert!(warm > cold);
/// ```
///
/// # See also
///
/// [`pt_from_entropy`].
pub fn entropy_from_pt<T: Float>(sa: T, pt: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_finite("pt", pt)?;
    value(-gibbs_unchecked(0, 1, 0, sa, pt, T::ZERO))
}

/// Potential temperature at sea pressure zero from specific entropy, degrees C.
///
/// Solves `-g_t(sa, pt, 0) = entropy` by Newton steps with derivative `-g_tt`, starting at
/// `T0 (exp(entropy / CP0) - 1)`. `sa` is Absolute Salinity (g/kg, finite and at least
/// zero); `entropy` is the specific entropy (J/(kg K), finite).
///
/// # Usage
///
/// Use to recover potential temperature from specific entropy.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"` or `"entropy"` for an invalid input, checked in
/// argument order; [`Error::NoConvergence`] if Newton iteration does not stop;
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::{entropy_from_pt, pt_from_entropy};
/// let entropy = entropy_from_pt(35.0_f64, 10.0).unwrap();
/// let pt = pt_from_entropy(35.0_f64, entropy).unwrap();
/// assert!((pt - 10.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`entropy_from_pt`].
pub fn pt_from_entropy<T: Float>(sa: T, entropy: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_finite("entropy", entropy)?;
    let start = T::from_f64(T0) * ((entropy / T::from_f64(CP0)).exp() - T::ONE);
    let root = newton(
        |x| {
            let residual = -gibbs_unchecked(0, 1, 0, sa, x, T::ZERO) - entropy;
            let slope = -gibbs_unchecked(0, 2, 0, sa, x, T::ZERO);
            Ok((residual, slope))
        },
        start,
    )?;
    value(root)
}

/// Specific entropy `entropy_from_pt(sa, pt_from_ct(sa, ct))`, J/(kg K).
///
/// `sa` is Absolute Salinity (g/kg, finite and at least zero); `ct` is Conservative
/// Temperature (degrees C, finite).
///
/// # Usage
///
/// Use to obtain specific entropy from Conservative Temperature.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"` or `"ct"` for an invalid input, checked in
/// argument order; errors from [`pt_from_ct`] pass through, including
/// [`Error::NoConvergence`]; [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::entropy_from_ct;
/// let cold = entropy_from_ct(35.0_f64, 5.0).unwrap();
/// let warm = entropy_from_ct(35.0_f64, 10.0).unwrap();
/// assert!(warm > cold);
/// ```
///
/// # See also
///
/// [`ct_from_entropy`].
pub fn entropy_from_ct<T: Float>(sa: T, ct: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_finite("ct", ct)?;
    entropy_from_pt(sa, pt_from_ct(sa, ct)?)
}

/// Conservative Temperature `ct_from_pt(sa, pt_from_entropy(sa, entropy))`, degrees C.
///
/// `sa` is Absolute Salinity (g/kg, finite and at least zero); `entropy` is the specific
/// entropy (J/(kg K), finite).
///
/// # Usage
///
/// Use to recover Conservative Temperature from specific entropy.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"` or `"entropy"` for an invalid input, checked in
/// argument order; errors from [`pt_from_entropy`] pass through, including
/// [`Error::NoConvergence`]; [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::{ct_from_entropy, entropy_from_ct};
/// let entropy = entropy_from_ct(35.0_f64, 10.0).unwrap();
/// let ct = ct_from_entropy(35.0_f64, entropy).unwrap();
/// assert!((ct - 10.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`entropy_from_ct`].
pub fn ct_from_entropy<T: Float>(sa: T, entropy: T) -> Result<T, Error> {
    ct_from_pt(sa, pt_from_entropy(sa, entropy)?)
}

/// Potential enthalpy `g(sa, pt, 0) - (T0 + pt) g_t(sa, pt, 0)`, J/kg.
///
/// # Usage
///
/// Use for potential enthalpy in J/kg at sea pressure zero; use [`ct_from_pt`]
/// for the same quantity divided by the reference heat capacity.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0); `pt` is potential
/// temperature referenced to sea pressure zero in degrees C (ITS-90, finite).
/// Do not pass in-situ temperature at depth: first use [`crate::pt0_from_t`].
/// Do not substitute Practical Salinity for Absolute Salinity.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`.
/// Inputs are checked in argument order (`sa`, `pt`).
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{pot_enthalpy_from_pt, enthalpy_t};
/// let h = pot_enthalpy_from_pt(35.0_f64, 10.0).unwrap();
/// // At sea pressure zero, potential enthalpy equals in-situ enthalpy.
/// assert_eq!(h, enthalpy_t(35.0_f64, 10.0, 0.0).unwrap());
/// ```
///
/// # See also
///
/// - [`ct_from_pt`]: potential enthalpy divided by the reference heat capacity.
/// - [`crate::pt0_from_t`]: potential temperature from in-situ temperature.
pub fn pot_enthalpy_from_pt<T: Float>(sa: T, pt: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_finite("pt", pt)?;
    value(h0(sa, pt))
}

/// Conservative Temperature `h0(sa, pt) / CP0`, degrees C.
///
/// # Usage
///
/// Use to convert potential temperature at sea pressure zero to Conservative
/// Temperature; use [`ct_from_t`] when the input is in-situ temperature at depth.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0); `pt` is potential
/// temperature at sea pressure zero in degrees C (ITS-90, finite).
/// The result is in degrees C. Do not pass potential temperature referenced to
/// another pressure, or substitute Practical Salinity for Absolute Salinity.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`.
/// Inputs are checked in argument order (`sa`, `pt`).
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{ct_from_pt, pot_enthalpy_from_pt};
/// use ricemath_teos10::constants::CP0;
/// let ct = ct_from_pt(35.0_f64, 10.0).unwrap();
/// assert_eq!(ct, pot_enthalpy_from_pt(35.0_f64, 10.0).unwrap() / CP0);
/// ```
///
/// # See also
///
/// - [`pt_from_ct`]: inverse conversion.
/// - [`ct_from_t`]: conversion from in-situ temperature.
/// - [`pot_enthalpy_from_pt`]: potential enthalpy in J/kg.
pub fn ct_from_pt<T: Float>(sa: T, pt: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_finite("pt", pt)?;
    value(h0(sa, pt) / T::from_f64(CP0))
}

/// Potential temperature at sea pressure zero from Conservative Temperature, degrees C.
///
/// # Usage
///
/// Use to recover potential temperature at sea pressure zero from Conservative
/// Temperature; use [`t_from_ct`] for in-situ temperature at a specified pressure.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0); `ct` is Conservative
/// Temperature in degrees C (finite). The result is in degrees C (ITS-90).
/// Do not treat the result as in-situ temperature at depth, or substitute
/// Practical Salinity for Absolute Salinity.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`.
/// Inputs are checked in argument order (`sa`, `ct`).
/// [`Error::NoConvergence`] if a temperature solve has a zero slope, a nonfinite
/// step, or fails to converge within 50 steps.
/// [`Error::NoValue`] if an intermediate temperature or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{pt_from_ct, t_from_ct};
/// let pt = pt_from_ct(35.0_f64, 10.0).unwrap();
/// // At sea pressure zero, in-situ and potential temperatures coincide.
/// assert_eq!(pt, t_from_ct(35.0_f64, 10.0, 0.0).unwrap());
/// ```
///
/// # See also
///
/// - [`ct_from_pt`]: inverse conversion.
/// - [`t_from_ct`]: in-situ temperature at a specified pressure.
pub fn pt_from_ct<T: Float>(sa: T, ct: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_finite("ct", ct)?;
    let cp0 = T::from_f64(CP0);
    let root = newton(
        |x| {
            let residual = h0(sa, x) / cp0 - ct;
            let slope = -(T::from_f64(T0) + x) * gibbs_unchecked(0, 2, 0, sa, x, T::ZERO) / cp0;
            Ok((residual, slope))
        },
        ct,
    )?;
    value(root)
}

/// Conservative Temperature `ct_from_pt(sa, pt0_from_t(sa, t, p))`, degrees C.
///
/// # Usage
///
/// Use to convert a measured in-situ temperature to Conservative Temperature;
/// use [`ct_from_pt`] if temperature is already potential temperature at sea pressure zero.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). The result is in degrees C.
/// Do not supply absolute pressure or Practical Salinity.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`.
/// Inputs are checked in argument order (`sa`, `t`, `p`).
/// [`Error::NoConvergence`] if a temperature solve has a zero slope, a nonfinite
/// step, or fails to converge within 50 steps.
/// [`Error::NoValue`] if an intermediate temperature or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{ct_from_t, ct_from_pt, pt0_from_t};
/// let ct = ct_from_t(35.0_f64, 10.0, 1000.0).unwrap();
/// let pt = pt0_from_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert_eq!(ct, ct_from_pt(35.0_f64, pt).unwrap());
/// ```
///
/// # See also
///
/// - [`t_from_ct`]: inverse conversion.
/// - [`ct_from_pt`]: conversion from potential temperature at sea pressure zero.
pub fn ct_from_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    let pt = pt0_from_t(sa, t, p)?;
    value(ct_from_pt(sa, pt)?)
}

/// In-situ temperature `pt_from_t(sa, pt_from_ct(sa, ct), 0, p)`, degrees C (ITS-90).
///
/// # Usage
///
/// Use to convert Conservative Temperature to in-situ temperature at `p`;
/// use [`pt_from_ct`] for potential temperature at sea pressure zero.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `ct` is Conservative
/// Temperature in degrees C (finite), and `p` is sea pressure in dbar
/// (finite, at least 0). The result is in degrees C (ITS-90).
/// Do not supply absolute pressure or treat Conservative Temperature as in-situ temperature.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`.
/// Inputs are checked in argument order (`sa`, `ct`, `p`).
/// [`Error::NoConvergence`] if a temperature solve has a zero slope, a nonfinite
/// step, or fails to converge within 50 steps.
/// [`Error::NoValue`] if an intermediate temperature or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{t_from_ct, pt_from_ct, pt_from_t};
/// let t = t_from_ct(35.0_f64, 10.0, 1000.0).unwrap();
/// let pt = pt_from_ct(35.0_f64, 10.0).unwrap();
/// assert_eq!(t, pt_from_t(35.0_f64, pt, 0.0, 1000.0).unwrap());
/// ```
///
/// # See also
///
/// - [`ct_from_t`]: inverse conversion.
/// - [`pt_from_ct`]: potential temperature at sea pressure zero.
pub fn t_from_ct<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_finite("ct", ct)?;
    check_non_negative("p", p)?;
    let pt = pt_from_ct(sa, ct)?;
    value(pt_from_t(sa, pt, T::ZERO, p)?)
}
