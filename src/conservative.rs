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
//!
//! First derivatives (spec `spec/ct_derivs.yaml`, tests `tests/ct_derivs.rs`):
//! Entropy conservation and the CT differential give, with `A = T0+pt`:
//! ```text
//! g_tt(pt,0) dpt = (g_st(t,p)-g_st(pt,0)) dSA + g_tt(t,p) dt + g_tp(t,p) dp
//! CP0 dCT = (g_s(pt,0)-A g_st(pt,0)) dSA - A g_tt(pt,0) dpt
//! ```
//! Substitution
//! gives `[g_s(pt,0)-A g_st(t,p), -A g_tt(t,p), -A g_tp(t,p)] / CP0`.
//! Pressure derivatives are per Pa. At zero salinity the logarithmic terms cancel;
//! evaluate that combination at SA=1e-40 in f64 (the omitted sqrt(SA) terms are
//! below f64 rounding). This avoids evaluating either singular derivative at zero.
//! Enthalpy inversion uses `dh/dCT = CP0 (T0+t)/(T0+pt)` at fixed SA and p.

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
///
/// # Specification
/// Spec `spec/entropy_conv.yaml` range note (the function group): sa finite and >= 0; pt, ct, entropy finite (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `pt` degrees C (ITS-90). Result units: J/(kg K).
/// Citations: TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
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
///
/// # Specification
/// Spec `spec/entropy_conv.yaml` range note (the function group): sa finite and >= 0; pt, ct, entropy finite (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `entropy` J/(kg K). Result units: degrees C (ITS-90).
/// Citations: TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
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
///
/// # Specification
/// Spec `spec/entropy_conv.yaml` range note (the function group): sa finite and >= 0; pt, ct, entropy finite (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `ct` degrees C. Result units: J/(kg K).
/// Citations: TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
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
///
/// # Specification
/// Spec `spec/entropy_conv.yaml` range note (the function group): sa finite and >= 0; pt, ct, entropy finite (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `entropy` J/(kg K). Result units: degrees C (ITS-90).
/// Citations: TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn ct_from_entropy<T: Float>(sa: T, entropy: T) -> Result<T, Error> {
    ct_from_pt(sa, pt_from_entropy(sa, entropy)?)
}

/// Gives the potential enthalpy: the heat content of the water at sea pressure 0, in J/kg, from its
/// potential temperature. It is the step towards Conservative Temperature.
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
/// # How it fits
///
/// [`ct_from_pt`] divides the result by a fixed heat capacity.
/// [`enthalpy_t`](crate::enthalpy_t) gives the enthalpy at the real pressure. Background:
/// [Enthalpy](https://en.wikipedia.org/wiki/Enthalpy).
///
/// # See also
///
/// - [`ct_from_pt`]: potential enthalpy divided by the reference heat capacity.
/// - [`crate::pt0_from_t`]: potential temperature from in-situ temperature.
///
/// # Specification
/// Spec `spec/conservative.yaml` range note (the function group): sa finite and >= 0; pt, ct, t finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `pt` degrees C (ITS-90). Result units: J/kg.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn pot_enthalpy_from_pt<T: Float>(sa: T, pt: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_finite("pt", pt)?;
    value(h0(sa, pt))
}

/// Changes potential temperature into Conservative Temperature, in degrees C. Use Conservative
/// Temperature when you track heat in the ocean.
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
/// # How it fits
///
/// [`pot_enthalpy_from_pt`] gives the heat content before the
/// division. [`pt_from_ct`] is the inverse. When you hold the in-situ
/// temperature, use [`ct_from_t`]. Background:
/// [Enthalpy](https://en.wikipedia.org/wiki/Enthalpy).
///
/// # See also
///
/// - [`pt_from_ct`]: inverse conversion.
/// - [`ct_from_t`]: conversion from in-situ temperature.
/// - [`pot_enthalpy_from_pt`]: potential enthalpy in J/kg.
///
/// # Specification
/// Spec `spec/conservative.yaml` range note (the function group): sa finite and >= 0; pt, ct, t finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `pt` degrees C (ITS-90). Result units: degrees C (ITS-90).
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn ct_from_pt<T: Float>(sa: T, pt: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_finite("pt", pt)?;
    value(h0(sa, pt) / T::from_f64(CP0))
}

/// Changes Conservative Temperature into potential temperature at sea pressure 0, in degrees C.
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
/// # How it fits
///
/// [`t_from_ct`] goes on from here to the temperature at a depth.
/// [`ct_from_pt`] is the inverse. Background: [Newton's
/// method](https://en.wikipedia.org/wiki/Newton%27s_method).
///
/// # See also
///
/// - [`ct_from_pt`]: inverse conversion.
/// - [`t_from_ct`]: in-situ temperature at a specified pressure.
///
/// # Specification
/// Spec `spec/conservative.yaml` range note (the function group): sa finite and >= 0; pt, ct, t finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `ct` degrees C. Result units: degrees C (ITS-90).
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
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

/// Changes the temperature that you measure into Conservative Temperature, in degrees C.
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
/// # How it fits
///
/// Call it first when your data are in-situ temperatures and you need the Conservative Temperature
/// group ([`rho`](crate::rho), [`specvol`](crate::specvol), [`alpha`](crate::alpha),
/// [`beta`](crate::beta), [`sound_speed`](crate::sound_speed), [`sigma0`](crate::sigma0)).
/// [`t_from_ct`] is the inverse. Background: [Conservative
/// Temperature](https://en.wikipedia.org/wiki/TEOS-10).
///
/// # See also
///
/// - [`t_from_ct`]: inverse conversion.
/// - [`ct_from_pt`]: conversion from potential temperature at sea pressure zero.
///
/// # Specification
/// Spec `spec/conservative.yaml` range note (the function group): sa finite and >= 0; pt, ct, t finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: degrees C (ITS-90).
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn ct_from_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    let pt = pt0_from_t(sa, t, p)?;
    value(ct_from_pt(sa, pt)?)
}

/// Changes Conservative Temperature back into the in-situ temperature (ITS-90) that a thermometer
/// reads at sea pressure `p`, in degrees C.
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
/// # How it fits
///
/// Each function of the Conservative Temperature group does this step inside. Call it yourself when
/// you want the thermometer temperature. Background: [Potential
/// temperature](https://en.wikipedia.org/wiki/Potential_temperature).
///
/// # See also
///
/// - [`ct_from_t`]: inverse conversion.
/// - [`pt_from_ct`]: potential temperature at sea pressure zero.
///
/// # Specification
/// Spec `spec/conservative.yaml` range note (the function group): sa finite and >= 0; pt, ct, t finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `ct` degrees C; `p` sea dbar. Result units: degrees C (ITS-90).
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn t_from_ct<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_finite("ct", ct)?;
    check_non_negative("p", p)?;
    let pt = pt_from_ct(sa, ct)?;
    value(pt_from_t(sa, pt, T::ZERO, p)?)
}

/// First CT derivatives `[CT_SA, CT_pt]` at zero sea pressure.
///
/// # Usage
/// Use with finite SA >= 0 in g/kg and finite potential temperature in degrees C.
/// Results are in K/(g/kg) and K/K, including the right limit at SA = 0.
/// # Errors
/// [`Error::InvalidInput`] for invalid inputs in argument order; [`Error::NoValue`]
/// if a result is not finite.
/// # Examples
/// ```
/// let d = ricemath_teos10::conservative::ct_first_derivatives(35.0_f64, 10.0).unwrap();
/// assert!(d[1] > 0.0);
/// ```
/// # See also
/// [`pt_first_derivatives`], [`ct_first_derivatives_wrt_t`].
///
/// # Specification
/// Spec `spec/ct_derivs.yaml` range note (the function group): sa and p finite and >= 0; temperatures and h finite; zero-SA combinations evaluated from the right at SA=1e-40; pressure derivatives per Pa
/// Input units: `sa` g/kg; `pt` degrees C (ITS-90). Result units: K/(g/kg), K/K.
/// Citations: TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "missing").
/// f32: arithmetic uses f32, except the zero-SA salinity derivative combination uses f64 at SA=1e-40 before conversion to f32.
pub fn ct_first_derivatives<T: Float>(sa: T, pt: T) -> Result<[T; 2], Error> {
    check_non_negative("sa", sa)?;
    check_finite("pt", pt)?;
    let [s, thermal, _] = ct_first_derivatives_wrt_t(sa, pt, T::ZERO)?;
    Ok([s, thermal])
}

/// First CT derivatives `[CT_SA, CT_t, CT_p]` from in-situ temperature.
///
/// # Usage
/// SA is in g/kg, t in degrees C, sea pressure p in dbar. SA and p must be
/// nonnegative; all inputs must be finite. Results are per (g/kg), K, and Pa.
/// # Errors
/// [`Error::InvalidInput`] in argument order; [`Error::NoValue`] for nonfinite
/// results; [`Error::NoConvergence`] if the potential-temperature solve fails.
/// # Examples
/// ```
/// let d = ricemath_teos10::conservative::ct_first_derivatives_wrt_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!(d[1] > 0.0);
/// ```
/// # See also
/// [`ct_first_derivatives`], [`ct_from_t`].
///
/// # Specification
/// Spec `spec/ct_derivs.yaml` range note (the function group): sa and p finite and >= 0; temperatures and h finite; zero-SA combinations evaluated from the right at SA=1e-40; pressure derivatives per Pa
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: K/(g/kg), K/K, K/Pa.
/// Citations: TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "missing").
/// f32: arithmetic uses f32, except the zero-SA salinity derivative combination uses f64 at SA=1e-40 before conversion to f32.
pub fn ct_first_derivatives_wrt_t<T: Float>(sa: T, t: T, p: T) -> Result<[T; 3], Error> {
    check_state(sa, t, p)?;
    let pt = pt0_from_t(sa, t, p)?;
    // The zero-salinity right limit needs f64 cancellation even for f32 inputs.
    let salinity = if sa == T::ZERO {
        let a = T0 + pt.to_f64();
        T::from_f64(
            (gibbs_unchecked(1, 0, 0, 1e-40, pt.to_f64(), 0.0)
                - a * gibbs_unchecked(1, 1, 0, 1e-40, t.to_f64(), p.to_f64()))
                / CP0,
        )
    } else {
        (gibbs_unchecked(1, 0, 0, sa, pt, T::ZERO)
            - (T::from_f64(T0) + pt) * gibbs_unchecked(1, 1, 0, sa, t, p))
            / T::from_f64(CP0)
    };
    let factor = -(T::from_f64(T0) + pt) / T::from_f64(CP0);
    Ok([
        value(salinity)?,
        value(factor * gibbs_unchecked(0, 2, 0, sa, t, p))?,
        value(factor * gibbs_unchecked(0, 1, 1, sa, t, p))?,
    ])
}

/// First potential-temperature derivatives `[pt_SA, pt_CT]` at fixed CT or SA.
///
/// # Usage
/// SA is finite and nonnegative in g/kg; CT is finite in degrees C.
/// Results are in K/(g/kg) and K/K; zero salinity uses the right limit.
/// # Errors
/// [`Error::InvalidInput`] in argument order; [`Error::NoValue`] for nonfinite
/// results; [`Error::NoConvergence`] if the temperature solve fails.
/// # Examples
/// ```
/// let d = ricemath_teos10::conservative::pt_first_derivatives(35.0_f64, 10.0).unwrap();
/// assert!(d[1] > 0.0);
/// ```
/// # See also
/// [`ct_first_derivatives`], [`pt_from_ct`].
///
/// # Specification
/// Spec `spec/ct_derivs.yaml` range note (the function group): sa and p finite and >= 0; temperatures and h finite; zero-SA combinations evaluated from the right at SA=1e-40; pressure derivatives per Pa
/// Input units: `sa` g/kg; `ct` degrees C. Result units: K/(g/kg), K/K.
/// Citations: TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "missing").
/// f32: arithmetic uses f32, except the zero-SA salinity derivative combination uses f64 at SA=1e-40 before conversion to f32.
pub fn pt_first_derivatives<T: Float>(sa: T, ct: T) -> Result<[T; 2], Error> {
    let pt = pt_from_ct(sa, ct)?;
    let [s, thermal] = ct_first_derivatives(sa, pt)?;
    Ok([value(-s / thermal)?, value(T::ONE / thermal)?])
}

/// Conservative Temperature from specific enthalpy, using the exact Gibbs route.
///
/// # Usage
/// SA is finite and nonnegative in g/kg, h is finite in J/kg, and sea pressure p
/// is finite and nonnegative in dbar. Returns CT in degrees C.
/// # Errors
/// [`Error::InvalidInput`] in argument order; [`Error::NoValue`] for nonfinite
/// results; [`Error::NoConvergence`] if a Newton solve fails.
/// # Examples
/// ```
/// let h = ricemath_teos10::ct_props::enthalpy(35.0_f64, 10.0, 1000.0).unwrap();
/// let ct = ricemath_teos10::conservative::ct_from_enthalpy(35.0, h, 1000.0).unwrap();
/// assert!((ct - 10.0).abs() < 1e-9);
/// ```
/// # See also
/// [`crate::ct_props::enthalpy`], [`ct_from_pt`].
///
/// # Specification
/// Spec `spec/ct_derivs.yaml` range note (the function group): sa and p finite and >= 0; temperatures and h finite; zero-SA combinations evaluated from the right at SA=1e-40; pressure derivatives per Pa
/// Input units: `sa` g/kg; `h` J/kg; `p` sea dbar. Result units: degrees C (ITS-90).
/// Citations: TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "missing").
/// f32: temperature conversion and outer arithmetic use f32; delegated enthalpy/internal energy use f64 accumulation followed by one rounding to f32.
pub fn ct_from_enthalpy<T: Float>(sa: T, h: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_finite("h", h)?;
    check_non_negative("p", p)?;
    value(newton(
        |ct| {
            let residual = crate::ct_props::enthalpy(sa, ct, p)? - h;
            let pt = pt_from_ct(sa, ct)?;
            let t = t_from_ct(sa, ct, p)?;
            let slope = T::from_f64(CP0) * (T::from_f64(T0) + t) / (T::from_f64(T0) + pt);
            Ok((residual, slope))
        },
        h / T::from_f64(CP0),
    )?)
}
