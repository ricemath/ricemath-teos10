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
pub fn ct_from_entropy<T: Float>(sa: T, entropy: T) -> Result<T, Error> {
    ct_from_pt(sa, pt_from_entropy(sa, entropy)?)
}

/// Potential enthalpy `g(sa, pt, 0) - (T0 + pt) g_t(sa, pt, 0)`, J/kg.
///
/// `sa` is Absolute Salinity (g/kg, finite and at least zero); `pt` is the potential
/// temperature at sea pressure zero (degrees C, ITS-90, finite).
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"` or `"pt"` for an invalid input, checked in
/// argument order; [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_teos10::conservative::pot_enthalpy_from_pt;
/// let h = pot_enthalpy_from_pt(35.0_f64, 10.0).unwrap();
/// // Potential enthalpy is between 39 and 41 kJ/kg at this state.
/// assert!(h > 39_000.0 && h < 41_000.0);
/// ```
pub fn pot_enthalpy_from_pt<T: Float>(sa: T, pt: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_finite("pt", pt)?;
    value(h0(sa, pt))
}

/// Conservative Temperature `h0(sa, pt) / CP0`, degrees C.
///
/// `sa` is Absolute Salinity (g/kg, finite and at least zero); `pt` is the potential
/// temperature at sea pressure zero (degrees C, ITS-90, finite). `h0` is the potential
/// enthalpy in J/kg and `CP0` is in J/(kg K).
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"` or `"pt"` for an invalid input, checked in
/// argument order; [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_teos10::conservative::ct_from_pt;
/// let ct = ct_from_pt(35.0_f64, 10.0).unwrap();
/// assert!((ct - 10.0).abs() < 0.1);
/// ```
pub fn ct_from_pt<T: Float>(sa: T, pt: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_finite("pt", pt)?;
    value(h0(sa, pt) / T::from_f64(CP0))
}

/// Potential temperature at sea pressure zero from Conservative Temperature, degrees C.
///
/// Solves `h0(sa, pt) / CP0 = ct` by Newton steps starting at `ct`, with derivative
/// `-(T0 + pt) g_tt(sa, pt, 0) / CP0`. `sa` is Absolute Salinity (g/kg, finite and at
/// least zero); `ct` is Conservative Temperature (degrees C, finite).
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"` or `"ct"` for an invalid input, checked in
/// argument order; [`Error::NoConvergence`] if Newton iteration does not stop;
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_teos10::conservative::pt_from_ct;
/// let pt = pt_from_ct(35.0_f64, 10.0).unwrap();
/// assert!((pt - 10.0).abs() < 0.1);
/// ```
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
/// `sa` is Absolute Salinity (g/kg, finite and at least zero); `t` is in-situ
/// temperature (degrees C, ITS-90, finite); `p` is sea pressure (dbar, finite and at
/// least zero). Potential enthalpy is evaluated after an isentropic move to sea pressure zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"`, `"t"` or `"p"` for an invalid input, checked
/// in argument order; errors from [`pt0_from_t`] pass through, including
/// [`Error::NoConvergence`]; [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_teos10::conservative::ct_from_t;
/// let ct = ct_from_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!((ct - 10.0).abs() < 0.2);
/// ```
pub fn ct_from_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    let pt = pt0_from_t(sa, t, p)?;
    value(ct_from_pt(sa, pt)?)
}

/// In-situ temperature `pt_from_t(sa, pt_from_ct(sa, ct), 0, p)`, degrees C (ITS-90).
///
/// `sa` is Absolute Salinity (g/kg, finite and at least zero); `ct` is Conservative
/// Temperature (degrees C, finite); `p` is sea pressure (dbar, finite and at least zero).
/// The potential temperature at sea pressure zero is moved isentropically to `p`.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"`, `"ct"` or `"p"` for an invalid input, checked
/// in argument order; errors from [`pt_from_ct`] and [`pt_from_t`] pass through, including
/// [`Error::NoConvergence`]; [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_teos10::conservative::t_from_ct;
/// let t = t_from_ct(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!((t - 10.0).abs() < 0.2);
/// ```
pub fn t_from_ct<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_finite("ct", ct)?;
    check_non_negative("p", p)?;
    let pt = pt_from_ct(sa, ct)?;
    value(pt_from_t(sa, pt, T::ZERO, p)?)
}
