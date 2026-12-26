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
///
/// # References
///
/// Method: `docs/methods/conservative.md#entropy_from_pt` (kind: definition).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/conservative.md#pt_from_entropy` (kind: algorithm).
///
/// - formula: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
/// Status: the sources are not complete yet (no read source; an iteration or composition whose method was not derived from a read source).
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
///
/// # References
///
/// Method: `docs/methods/conservative.md#entropy_from_ct` (kind: algorithm).
///
/// - formula: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
/// Status: the sources are not complete yet (no read source; an iteration or composition whose method was not derived from a read source).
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
///
/// # References
///
/// Method: `docs/methods/conservative.md#ct_from_entropy` (kind: algorithm).
///
/// - formula: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
/// Status: the sources are not complete yet (no read source; an iteration or composition whose method was not derived from a read source).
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
///
/// # References
///
/// Method: `docs/methods/conservative.md#pot_enthalpy_from_pt` (kind: definition).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/conservative.md#ct_from_pt` (kind: definition).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/conservative.md#pt_from_ct` (kind: algorithm).
///
/// - formula: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
/// Status: the sources are not complete yet (no read source; an iteration or composition whose method was not derived from a read source).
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
///
/// # References
///
/// Method: `docs/methods/conservative.md#ct_from_t` (kind: algorithm).
///
/// - formula: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
/// Status: the sources are not complete yet (no read source; an iteration or composition whose method was not derived from a read source).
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
///
/// # References
///
/// Method: `docs/methods/conservative.md#t_from_ct` (kind: algorithm).
///
/// - formula: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
/// Status: the sources are not complete yet (no read source; an iteration or composition whose method was not derived from a read source).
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
///
/// # References
///
/// Method: `docs/methods/conservative.md#ct_first_derivatives` (kind: derived).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/conservative.md#ct_first_derivatives_wrt_t` (kind: derived).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/conservative.md#pt_first_derivatives` (kind: derived).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/conservative.md#ct_from_enthalpy` (kind: algorithm).
///
/// - formula: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
/// Status: the sources are not complete yet (no read source; an iteration or composition whose method was not derived from a read source).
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

use crate::potential::{pt_gradient, pt0_gradient};
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, check_correlation,
    check_std_devs, propagate_call, require_sa_slope, u_call,
};

/// The Gibbs derivative `(ns, nt, np)` in `f64` at sea pressure 0.
fn g0(ns: u32, nt: u32, sa: f64, t: f64) -> f64 {
    gibbs_unchecked(ns, nt, 0, sa, t, 0.0)
}

/// The partial derivative of the potential enthalpy `h0(sa, x)` with respect to `sa`.
fn h_sa(sa: f64, x: f64) -> f64 {
    g0(1, 0, sa, x) - (T0 + x) * g0(1, 1, sa, x)
}

/// The partial derivative of the potential enthalpy `h0(sa, x)` with respect to `x`.
fn h_x(sa: f64, x: f64) -> f64 {
    -(T0 + x) * g0(0, 2, sa, x)
}

/// The gradient `[sa, ct]` of the root `x` of `h0(sa, x) / cp0 = ct` (implicit derivative).
pub(crate) fn pt_from_ct_derivs(
    sa: f64,
    ct: f64,
    need_sa: bool,
) -> Result<(f64, [f64; 2]), UncertainError> {
    let x = pt_from_ct::<f64>(sa, ct)?;
    let hx = h_x(sa, x);
    let ds = if need_sa {
        require_sa_slope(sa)?;
        -h_sa(sa, x) / hx
    } else {
        0.0
    };
    Ok((x, [ds, CP0 / hx]))
}

/// The gradient `[sa, entropy]` of the root `x` of `-g_t(sa, x, 0) = entropy` (implicit derivative).
fn pt_from_entropy_derivs(
    sa: f64,
    entropy: f64,
    need_sa: bool,
) -> Result<(f64, [f64; 2]), UncertainError> {
    let x = pt_from_entropy::<f64>(sa, entropy)?;
    let gtt = g0(0, 2, sa, x);
    let ds = if need_sa {
        require_sa_slope(sa)?;
        -g0(1, 1, sa, x) / gtt
    } else {
        0.0
    };
    Ok((x, [ds, -1.0 / gtt]))
}

/// The gradient `[sa, pt]` of `entropy_from_pt`.
fn entropy_from_pt_gradient(v: [f64; 2], need: [bool; 2]) -> Result<[f64; 2], UncertainError> {
    let [sa, pt] = v;
    let ds = if need[0] {
        require_sa_slope(sa)?;
        -g0(1, 1, sa, pt)
    } else {
        0.0
    };
    Ok([ds, -g0(0, 2, sa, pt)])
}

/// The gradient `[sa, entropy]` of `pt_from_entropy`.
fn pt_from_entropy_u_gradient(v: [f64; 2], need: [bool; 2]) -> Result<[f64; 2], UncertainError> {
    let [sa, entropy] = v;
    Ok(pt_from_entropy_derivs(sa, entropy, need[0])?.1)
}

/// The gradient `[sa, ct]` of `entropy_from_ct` (chain through the root `pt`).
fn entropy_from_ct_gradient(v: [f64; 2], need: [bool; 2]) -> Result<[f64; 2], UncertainError> {
    let [sa, ct] = v;
    let (pt, d) = pt_from_ct_derivs(sa, ct, need[0])?;
    let gtt = g0(0, 2, sa, pt);
    let ds = if need[0] {
        -g0(1, 1, sa, pt) - gtt * d[0]
    } else {
        0.0
    };
    Ok([ds, -gtt * d[1]])
}

/// The gradient `[sa, entropy]` of `ct_from_entropy` (chain through the root `pt`).
fn ct_from_entropy_gradient(v: [f64; 2], need: [bool; 2]) -> Result<[f64; 2], UncertainError> {
    let [sa, entropy] = v;
    let (pt, d) = pt_from_entropy_derivs(sa, entropy, need[0])?;
    let ds = if need[0] {
        (h_sa(sa, pt) + h_x(sa, pt) * d[0]) / CP0
    } else {
        0.0
    };
    Ok([ds, h_x(sa, pt) * d[1] / CP0])
}

/// The gradient `[sa, pt]` of `pot_enthalpy_from_pt`.
fn pot_enthalpy_gradient(v: [f64; 2], need: [bool; 2]) -> Result<[f64; 2], UncertainError> {
    let [sa, pt] = v;
    let ds = if need[0] {
        require_sa_slope(sa)?;
        h_sa(sa, pt)
    } else {
        0.0
    };
    Ok([ds, h_x(sa, pt)])
}

/// The gradient `[sa, pt]` of `ct_from_pt`.
fn ct_from_pt_gradient(v: [f64; 2], need: [bool; 2]) -> Result<[f64; 2], UncertainError> {
    let [a, b] = pot_enthalpy_gradient(v, need)?;
    Ok([a / CP0, b / CP0])
}

/// The gradient `[sa, ct]` of `pt_from_ct`.
fn pt_from_ct_u_gradient(v: [f64; 2], need: [bool; 2]) -> Result<[f64; 2], UncertainError> {
    let [sa, ct] = v;
    Ok(pt_from_ct_derivs(sa, ct, need[0])?.1)
}

/// The gradient `[sa, t, p]` of `ct_from_t` (chain through `pt0_from_t`).
fn ct_from_t_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    let [sa, t, p] = v;
    let d = pt0_gradient(v, need)?;
    let pt = pt0_from_t::<f64>(sa, t, p)?;
    let hx = h_x(sa, pt);
    let ds = if need[0] {
        (h_sa(sa, pt) + hx * d[0]) / CP0
    } else {
        0.0
    };
    Ok([ds, hx * d[1] / CP0, hx * d[2] / CP0])
}

/// The gradient `[sa, ct, p]` of `t_from_ct` (chain through `pt_from_ct` and `pt_from_t`).
pub(crate) fn t_from_ct_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    let [sa, ct, p] = v;
    let (pt, d) = pt_from_ct_derivs(sa, ct, need[0])?;
    let a = pt_gradient([sa, pt, 0.0, p], [need[0], true, false, true])?;
    let ds = if need[0] { a[0] + a[1] * d[0] } else { 0.0 };
    Ok([ds, a[1] * d[1], a[3]])
}

/// Gives [`entropy_from_pt`] with a standard deviation, from one [`Measured`] for each of `sa`, `pt`.
/// The value has the same bits as the plain result: the specific entropy in J/(kg K). The `std_dev` is calculated in `f64`
/// with exact derivatives (the implicit derivative where the plain function iterates) and
/// rounded once. The warning `near_limit` names the first input whose value minus 2 `std_dev` is
/// below 0, for an input with that lower limit. At `sa = 0` the slope with respect to `sa` is
/// infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`entropy_from_pt`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`entropy_from_pt`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::{entropy_from_pt, entropy_from_pt_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = entropy_from_pt_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), entropy_from_pt(35.0_f64, 10.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`entropy_from_pt_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`entropy_from_pt`]: the plain call.
///
/// # References
///
/// Same method and sources as `entropy_from_pt` (a u form).
pub fn entropy_from_pt_u<T: Float>(
    sa: Measured<T>,
    pt: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = entropy_from_pt(sa.value(), pt.value())?;
    u_call(
        plain,
        [sa.value(), pt.value()],
        [sa.std_dev(), pt.std_dev()],
        [true, false],
        ["sa", "pt"],
        entropy_from_pt_gradient,
    )
}

/// Gives [`entropy_from_pt`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::conservative::entropy_from_pt_propagate;
/// let r = entropy_from_pt_propagate([35.0_f64, 10.0_f64], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`entropy_from_pt_u`]: one measured number for each input.
/// - [`entropy_from_pt`]: the plain call.
///
/// # References
///
/// Same method and sources as `entropy_from_pt` (a propagate form).
pub fn entropy_from_pt_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, pt] = value;
    let plain = entropy_from_pt(sa, pt)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false],
        ["sa", "pt"],
        entropy_from_pt_gradient,
    )
}

/// Gives [`pt_from_entropy`] with a standard deviation, from one [`Measured`] for each of `sa`, `entropy`.
/// The value has the same bits as the plain result: the potential temperature in degrees C. The `std_dev` is calculated in `f64`
/// with exact derivatives (the implicit derivative where the plain function iterates) and
/// rounded once. The warning `near_limit` names the first input whose value minus 2 `std_dev` is
/// below 0, for an input with that lower limit. At `sa = 0` the slope with respect to `sa` is
/// infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`pt_from_entropy`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`pt_from_entropy`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::{pt_from_entropy, pt_from_entropy_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = pt_from_entropy_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(-5.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), pt_from_entropy(35.0_f64, -5.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`pt_from_entropy_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`pt_from_entropy`]: the plain call.
///
/// # References
///
/// Same method and sources as `pt_from_entropy` (a u form).
/// Status: the sources are not complete yet (same as pt_from_entropy, which is incomplete).
pub fn pt_from_entropy_u<T: Float>(
    sa: Measured<T>,
    entropy: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = pt_from_entropy(sa.value(), entropy.value())?;
    u_call(
        plain,
        [sa.value(), entropy.value()],
        [sa.std_dev(), entropy.std_dev()],
        [true, false],
        ["sa", "entropy"],
        pt_from_entropy_u_gradient,
    )
}

/// Gives [`pt_from_entropy`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::conservative::pt_from_entropy_propagate;
/// let r = pt_from_entropy_propagate([35.0_f64, -5.0_f64], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`pt_from_entropy_u`]: one measured number for each input.
/// - [`pt_from_entropy`]: the plain call.
///
/// # References
///
/// Same method and sources as `pt_from_entropy` (a propagate form).
/// Status: the sources are not complete yet (same as pt_from_entropy, which is incomplete).
pub fn pt_from_entropy_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, entropy] = value;
    let plain = pt_from_entropy(sa, entropy)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false],
        ["sa", "entropy"],
        pt_from_entropy_u_gradient,
    )
}

/// Gives [`entropy_from_ct`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`.
/// The value has the same bits as the plain result: the specific entropy in J/(kg K). The `std_dev` is calculated in `f64`
/// with exact derivatives (the implicit derivative where the plain function iterates) and
/// rounded once. The warning `near_limit` names the first input whose value minus 2 `std_dev` is
/// below 0, for an input with that lower limit. At `sa = 0` the slope with respect to `sa` is
/// infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`entropy_from_ct`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`entropy_from_ct`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::{entropy_from_ct, entropy_from_ct_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = entropy_from_ct_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), entropy_from_ct(35.0_f64, 10.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`entropy_from_ct_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`entropy_from_ct`]: the plain call.
///
/// # References
///
/// Same method and sources as `entropy_from_ct` (a u form).
/// Status: the sources are not complete yet (same as entropy_from_ct, which is incomplete).
pub fn entropy_from_ct_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = entropy_from_ct(sa.value(), ct.value())?;
    u_call(
        plain,
        [sa.value(), ct.value()],
        [sa.std_dev(), ct.std_dev()],
        [true, false],
        ["sa", "ct"],
        entropy_from_ct_gradient,
    )
}

/// Gives [`entropy_from_ct`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::conservative::entropy_from_ct_propagate;
/// let r = entropy_from_ct_propagate([35.0_f64, 10.0_f64], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`entropy_from_ct_u`]: one measured number for each input.
/// - [`entropy_from_ct`]: the plain call.
///
/// # References
///
/// Same method and sources as `entropy_from_ct` (a propagate form).
/// Status: the sources are not complete yet (same as entropy_from_ct, which is incomplete).
pub fn entropy_from_ct_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, ct] = value;
    let plain = entropy_from_ct(sa, ct)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false],
        ["sa", "ct"],
        entropy_from_ct_gradient,
    )
}

/// Gives [`ct_from_entropy`] with a standard deviation, from one [`Measured`] for each of `sa`, `entropy`.
/// The value has the same bits as the plain result: the Conservative Temperature in degrees C. The `std_dev` is calculated in `f64`
/// with exact derivatives (the implicit derivative where the plain function iterates) and
/// rounded once. The warning `near_limit` names the first input whose value minus 2 `std_dev` is
/// below 0, for an input with that lower limit. At `sa = 0` the slope with respect to `sa` is
/// infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`ct_from_entropy`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`ct_from_entropy`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::{ct_from_entropy, ct_from_entropy_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = ct_from_entropy_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(-5.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), ct_from_entropy(35.0_f64, -5.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ct_from_entropy_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`ct_from_entropy`]: the plain call.
///
/// # References
///
/// Same method and sources as `ct_from_entropy` (a u form).
/// Status: the sources are not complete yet (same as ct_from_entropy, which is incomplete).
pub fn ct_from_entropy_u<T: Float>(
    sa: Measured<T>,
    entropy: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = ct_from_entropy(sa.value(), entropy.value())?;
    u_call(
        plain,
        [sa.value(), entropy.value()],
        [sa.std_dev(), entropy.std_dev()],
        [true, false],
        ["sa", "entropy"],
        ct_from_entropy_gradient,
    )
}

/// Gives [`ct_from_entropy`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::conservative::ct_from_entropy_propagate;
/// let r = ct_from_entropy_propagate([35.0_f64, -5.0_f64], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`ct_from_entropy_u`]: one measured number for each input.
/// - [`ct_from_entropy`]: the plain call.
///
/// # References
///
/// Same method and sources as `ct_from_entropy` (a propagate form).
/// Status: the sources are not complete yet (same as ct_from_entropy, which is incomplete).
pub fn ct_from_entropy_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, entropy] = value;
    let plain = ct_from_entropy(sa, entropy)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false],
        ["sa", "entropy"],
        ct_from_entropy_gradient,
    )
}

/// Gives [`pot_enthalpy_from_pt`] with a standard deviation, from one [`Measured`] for each of `sa`, `pt`.
/// The value has the same bits as the plain result: the potential enthalpy in J/kg. The `std_dev` is calculated in `f64`
/// with exact derivatives (the implicit derivative where the plain function iterates) and
/// rounded once. The warning `near_limit` names the first input whose value minus 2 `std_dev` is
/// below 0, for an input with that lower limit. At `sa = 0` the slope with respect to `sa` is
/// infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`pot_enthalpy_from_pt`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`pot_enthalpy_from_pt`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::{pot_enthalpy_from_pt, pot_enthalpy_from_pt_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = pot_enthalpy_from_pt_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), pot_enthalpy_from_pt(35.0_f64, 10.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`pot_enthalpy_from_pt_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`pot_enthalpy_from_pt`]: the plain call.
///
/// # References
///
/// Same method and sources as `pot_enthalpy_from_pt` (a u form).
pub fn pot_enthalpy_from_pt_u<T: Float>(
    sa: Measured<T>,
    pt: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = pot_enthalpy_from_pt(sa.value(), pt.value())?;
    u_call(
        plain,
        [sa.value(), pt.value()],
        [sa.std_dev(), pt.std_dev()],
        [true, false],
        ["sa", "pt"],
        pot_enthalpy_gradient,
    )
}

/// Gives [`pot_enthalpy_from_pt`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::conservative::pot_enthalpy_from_pt_propagate;
/// let r = pot_enthalpy_from_pt_propagate([35.0_f64, 10.0_f64], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`pot_enthalpy_from_pt_u`]: one measured number for each input.
/// - [`pot_enthalpy_from_pt`]: the plain call.
///
/// # References
///
/// Same method and sources as `pot_enthalpy_from_pt` (a propagate form).
pub fn pot_enthalpy_from_pt_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, pt] = value;
    let plain = pot_enthalpy_from_pt(sa, pt)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false],
        ["sa", "pt"],
        pot_enthalpy_gradient,
    )
}

/// Gives [`ct_from_pt`] with a standard deviation, from one [`Measured`] for each of `sa`, `pt`.
/// The value has the same bits as the plain result: the Conservative Temperature in degrees C. The `std_dev` is calculated in `f64`
/// with exact derivatives (the implicit derivative where the plain function iterates) and
/// rounded once. The warning `near_limit` names the first input whose value minus 2 `std_dev` is
/// below 0, for an input with that lower limit. At `sa = 0` the slope with respect to `sa` is
/// infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`ct_from_pt`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`ct_from_pt`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::{ct_from_pt, ct_from_pt_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = ct_from_pt_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), ct_from_pt(35.0_f64, 10.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ct_from_pt_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`ct_from_pt`]: the plain call.
///
/// # References
///
/// Same method and sources as `ct_from_pt` (a u form).
pub fn ct_from_pt_u<T: Float>(
    sa: Measured<T>,
    pt: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = ct_from_pt(sa.value(), pt.value())?;
    u_call(
        plain,
        [sa.value(), pt.value()],
        [sa.std_dev(), pt.std_dev()],
        [true, false],
        ["sa", "pt"],
        ct_from_pt_gradient,
    )
}

/// Gives [`ct_from_pt`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::conservative::ct_from_pt_propagate;
/// let r = ct_from_pt_propagate([35.0_f64, 10.0_f64], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`ct_from_pt_u`]: one measured number for each input.
/// - [`ct_from_pt`]: the plain call.
///
/// # References
///
/// Same method and sources as `ct_from_pt` (a propagate form).
pub fn ct_from_pt_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, pt] = value;
    let plain = ct_from_pt(sa, pt)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false],
        ["sa", "pt"],
        ct_from_pt_gradient,
    )
}

/// Gives [`pt_from_ct`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`.
/// The value has the same bits as the plain result: the potential temperature in degrees C. The `std_dev` is calculated in `f64`
/// with exact derivatives (the implicit derivative where the plain function iterates) and
/// rounded once. The warning `near_limit` names the first input whose value minus 2 `std_dev` is
/// below 0, for an input with that lower limit. At `sa = 0` the slope with respect to `sa` is
/// infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`pt_from_ct`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`pt_from_ct`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::{pt_from_ct, pt_from_ct_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = pt_from_ct_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), pt_from_ct(35.0_f64, 10.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`pt_from_ct_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`pt_from_ct`]: the plain call.
///
/// # References
///
/// Same method and sources as `pt_from_ct` (a u form).
/// Status: the sources are not complete yet (same as pt_from_ct, which is incomplete).
pub fn pt_from_ct_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = pt_from_ct(sa.value(), ct.value())?;
    u_call(
        plain,
        [sa.value(), ct.value()],
        [sa.std_dev(), ct.std_dev()],
        [true, false],
        ["sa", "ct"],
        pt_from_ct_u_gradient,
    )
}

/// Gives [`pt_from_ct`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::conservative::pt_from_ct_propagate;
/// let r = pt_from_ct_propagate([35.0_f64, 10.0_f64], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`pt_from_ct_u`]: one measured number for each input.
/// - [`pt_from_ct`]: the plain call.
///
/// # References
///
/// Same method and sources as `pt_from_ct` (a propagate form).
/// Status: the sources are not complete yet (same as pt_from_ct, which is incomplete).
pub fn pt_from_ct_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, ct] = value;
    let plain = pt_from_ct(sa, ct)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false],
        ["sa", "ct"],
        pt_from_ct_u_gradient,
    )
}

/// Gives [`ct_from_t`] with a standard deviation, from one [`Measured`] for each of `sa`, `t`, `p`.
/// The value has the same bits as the plain result: the Conservative Temperature in degrees C. The `std_dev` is calculated in `f64`
/// with exact derivatives (the implicit derivative where the plain function iterates) and
/// rounded once. The warning `near_limit` names the first input whose value minus 2 `std_dev` is
/// below 0, for an input with that lower limit. At `sa = 0` the slope with respect to `sa` is
/// infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`ct_from_t`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`ct_from_t`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::{ct_from_t, ct_from_t_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = ct_from_t_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0_f64), Measured::exact(1000.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), ct_from_t(35.0_f64, 10.0_f64, 1000.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ct_from_t_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`ct_from_t`]: the plain call.
///
/// # References
///
/// Same method and sources as `ct_from_t` (a u form).
/// Status: the sources are not complete yet (same as ct_from_t, which is incomplete).
pub fn ct_from_t_u<T: Float>(
    sa: Measured<T>,
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = ct_from_t(sa.value(), t.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), t.value(), p.value()],
        [sa.std_dev(), t.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "t", "p"],
        ct_from_t_gradient,
    )
}

/// Gives [`ct_from_t`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::conservative::ct_from_t_propagate;
/// let r = ct_from_t_propagate([35.0_f64, 10.0_f64, 1000.0_f64], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`ct_from_t_u`]: one measured number for each input.
/// - [`ct_from_t`]: the plain call.
///
/// # References
///
/// Same method and sources as `ct_from_t` (a propagate form).
/// Status: the sources are not complete yet (same as ct_from_t, which is incomplete).
pub fn ct_from_t_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, t, p] = value;
    let plain = ct_from_t(sa, t, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "t", "p"],
        ct_from_t_gradient,
    )
}

/// Gives [`t_from_ct`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`, `p`.
/// The value has the same bits as the plain result: the in-situ temperature in degrees C. The `std_dev` is calculated in `f64`
/// with exact derivatives (the implicit derivative where the plain function iterates) and
/// rounded once. The warning `near_limit` names the first input whose value minus 2 `std_dev` is
/// below 0, for an input with that lower limit. At `sa = 0` the slope with respect to `sa` is
/// infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`t_from_ct`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`t_from_ct`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::{t_from_ct, t_from_ct_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = t_from_ct_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0_f64), Measured::exact(1000.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), t_from_ct(35.0_f64, 10.0_f64, 1000.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`t_from_ct_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`t_from_ct`]: the plain call.
///
/// # References
///
/// Same method and sources as `t_from_ct` (a u form).
/// Status: the sources are not complete yet (same as t_from_ct, which is incomplete).
pub fn t_from_ct_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = t_from_ct(sa.value(), ct.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), ct.value(), p.value()],
        [sa.std_dev(), ct.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "ct", "p"],
        t_from_ct_gradient,
    )
}

/// Gives [`t_from_ct`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::conservative::t_from_ct_propagate;
/// let r = t_from_ct_propagate([35.0_f64, 10.0_f64, 1000.0_f64], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`t_from_ct_u`]: one measured number for each input.
/// - [`t_from_ct`]: the plain call.
///
/// # References
///
/// Same method and sources as `t_from_ct` (a propagate form).
/// Status: the sources are not complete yet (same as t_from_ct, which is incomplete).
pub fn t_from_ct_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, ct, p] = value;
    let plain = t_from_ct(sa, ct, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "ct", "p"],
        t_from_ct_gradient,
    )
}

// ---- Uncertain forms (part 4): the CT derivatives and `ct_from_enthalpy`. ----

use crate::ct_props::{D, St, enthalpy_gradient};

/// The state of the derivatives at `[sa, t, p]`: the base variables are `sa`, `t`, `p`.
fn wrt_t_state(v: [f64; 3], need: [bool; 3]) -> Result<St, UncertainError> {
    let [sa, t, p] = v;
    let pg = pt0_gradient(v, [need[0], true, true])?;
    let pt = pt0_from_t::<f64>(sa, t, p)?;
    Ok(St {
        sa,
        t: D {
            v: t,
            d: [0.0, 1.0, 0.0],
        },
        p,
        pt: D { v: pt, d: pg },
        need_sa: need[0],
    })
}

/// The three outputs `[CT_SA, CT_t, CT_p]` with their derivatives. `CT_SA` is the right limit at
/// `sa = 0` and has no derivative there.
fn wrt_t_outputs(s: &St) -> [Result<D, UncertainError>; 3] {
    let big = s.big_pt();
    let factor = -big / D::k(CP0);
    let first = if s.sa <= 0.0 {
        Err(UncertainError::Unavailable(Unavailable {
            reason: "sa: the right limit of the output at sa = 0 has no derivative",
        }))
    } else {
        Ok((s.g_surface_s() - big * s.g(1, 1, 0)) / D::k(CP0))
    };
    [first, Ok(factor * s.g(0, 2, 0)), Ok(factor * s.g(0, 1, 1))]
}

fn pick<E>(outs: [Result<D, E>; 3], k: usize) -> Result<D, E> {
    let [a, b, c] = outs;
    match k {
        0 => a,
        1 => b,
        _ => c,
    }
}

fn ct_first_wrt_t_gradient(
    v: [f64; 3],
    need: [bool; 3],
    k: usize,
) -> Result<[f64; 3], UncertainError> {
    let s = wrt_t_state(v, need)?;
    Ok(pick(wrt_t_outputs(&s), k)?.d)
}

fn ct_first_gradient(v: [f64; 2], need: [bool; 2], k: usize) -> Result<[f64; 2], UncertainError> {
    let g = ct_first_wrt_t_gradient([v[0], v[1], 0.0], [need[0], need[1], false], k)?;
    Ok([g[0], g[1]])
}

fn pt_first_gradient(v: [f64; 2], need: [bool; 2], k: usize) -> Result<[f64; 2], UncertainError> {
    let [sa, ct] = v;
    let (pt, pg) = pt_from_ct_derivs(sa, ct, need[0])?;
    let s = wrt_t_state([sa, pt, 0.0], [need[0], true, false])?;
    let [first, thermal, _] = wrt_t_outputs(&s);
    let thermal = thermal?;
    let out = if k == 0 {
        -first? / thermal
    } else {
        D::k(1.0) / thermal
    };
    Ok([out.d[0] + out.d[1] * pg[0], out.d[1] * pg[1]])
}

fn ct_from_enthalpy_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    let [sa, h, p] = v;
    let ct = ct_from_enthalpy::<f64>(sa, h, p)?;
    let e = enthalpy_gradient([sa, ct, p], [need[0], true, true])?;
    Ok([-e[0] / e[1], 1.0 / e[1], -e[2] / e[1]])
}

/// Gives [`ct_from_enthalpy`] with a standard deviation, from one [`Measured`] for each of `sa`, `h`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the slope with respect to `sa` is infinite: the result is an
/// error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`ct_from_enthalpy`]. The result is in degrees C.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`ct_from_enthalpy`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::{ct_from_enthalpy, ct_from_enthalpy_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = ct_from_enthalpy_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), ct_from_enthalpy(35.0_f64, 10.0, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ct_from_enthalpy_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`ct_from_enthalpy`]: the plain call.
///
/// # References
///
/// Same method and sources as `ct_from_enthalpy` (a u form).
/// Status: the sources are not complete yet (same as ct_from_enthalpy, which is incomplete).
pub fn ct_from_enthalpy_u<T: Float>(
    sa: Measured<T>,
    h: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = ct_from_enthalpy(sa.value(), h.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), h.value(), p.value()],
        [sa.std_dev(), h.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "h", "p"],
        ct_from_enthalpy_gradient,
    )
}

/// Gives [`ct_from_enthalpy`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::conservative::ct_from_enthalpy_propagate;
/// let r = ct_from_enthalpy_propagate([35.0_f64, 10.0, 1000.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`ct_from_enthalpy_u`]: one measured number for each input.
/// - [`ct_from_enthalpy`]: the plain call.
///
/// # References
///
/// Same method and sources as `ct_from_enthalpy` (a propagate form).
/// Status: the sources are not complete yet (same as ct_from_enthalpy, which is incomplete).
pub fn ct_from_enthalpy_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, h, p] = value;
    let plain = ct_from_enthalpy(sa, h, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "h", "p"],
        ct_from_enthalpy_gradient,
    )
}

/// Gives [`ct_first_derivatives`] with a standard deviation for each of its 2 outputs (`CT_SA`, `CT_pt`), from one
/// [`Measured`] for each of `sa`, `pt`. Each value has the same bits as the plain result. Each
/// output is a `Result`: an output with no finite slope is `Err(Unavailable)` with the reason,
/// and the other outputs are normal. At `sa = 0` the first output is the right limit and has no
/// derivative, so it is unavailable when an input has a `std_dev` above 0. The warning
/// `near_limit` names the first input with a lower limit 0 whose value minus 2 `std_dev` is
/// below 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`ct_first_derivatives`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`ct_first_derivatives`] for the whole call.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::{ct_first_derivatives, ct_first_derivatives_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = ct_first_derivatives_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0)).unwrap();
/// let plain = ct_first_derivatives(35.0_f64, 10.0).unwrap();
/// assert_eq!(r[1].as_ref().unwrap().value.to_bits(), plain[1].to_bits());
/// assert!(r[1].as_ref().unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ct_first_derivatives_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`ct_first_derivatives`]: the plain call.
///
/// # References
///
/// Same method and sources as `ct_first_derivatives` (a u form).
pub fn ct_first_derivatives_u<T: Float>(
    sa: Measured<T>,
    pt: Measured<T>,
) -> Result<[Result<Uncertain<T>, UncertainError>; 2], UncertainError> {
    let plain = ct_first_derivatives(sa.value(), pt.value())?;
    let mut idx = 0_usize;
    Ok(plain.map(|pv| {
        let k = idx;
        idx = idx.wrapping_add(1);
        u_call(
            pv,
            [sa.value(), pt.value()],
            [sa.std_dev(), pt.std_dev()],
            [true, false],
            ["sa", "pt"],
            |v, need| ct_first_gradient(v, need, k),
        )
    }))
}

/// Gives [`ct_first_derivatives`] with the gradient of each output, for arrays of value and `std_dev` and an
/// optional correlation matrix. The gradient holds the partial derivative of every input, also
/// of an exact input. An output with no finite slope is `Err(Unavailable)`; the first output is
/// unavailable at `sa = 0`.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradients.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and the plain error as
/// [`UncertainError::Plain`], each for the whole call.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::ct_first_derivatives_propagate;
/// let r = ct_first_derivatives_propagate([35.0_f64, 10.0], [0.01, 0.0], None).unwrap();
/// assert!(r[1].as_ref().unwrap().output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ct_first_derivatives_u`]: one measured number for each input.
/// - [`ct_first_derivatives`]: the plain call.
///
/// # References
///
/// Same method and sources as `ct_first_derivatives` (a propagate form).
pub fn ct_first_derivatives_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<[Result<Propagated<T, 2>, UncertainError>; 2], UncertainError> {
    let [sa, pt] = value;
    let plain = ct_first_derivatives(sa, pt)?;
    check_std_devs(&std_dev, &["sa", "pt"])?;
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let mut idx = 0_usize;
    Ok(plain.map(|pv| {
        let k = idx;
        idx = idx.wrapping_add(1);
        propagate_call(
            pv,
            value,
            std_dev,
            correlation,
            [true, false],
            ["sa", "pt"],
            |v, need| ct_first_gradient(v, need, k),
        )
    }))
}

/// Gives [`ct_first_derivatives_wrt_t`] with a standard deviation for each of its 3 outputs (`CT_SA`, `CT_t`, `CT_p`), from one
/// [`Measured`] for each of `sa`, `t`, `p`. Each value has the same bits as the plain result. Each
/// output is a `Result`: an output with no finite slope is `Err(Unavailable)` with the reason,
/// and the other outputs are normal. At `sa = 0` the first output is the right limit and has no
/// derivative, so it is unavailable when an input has a `std_dev` above 0. The warning
/// `near_limit` names the first input with a lower limit 0 whose value minus 2 `std_dev` is
/// below 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`ct_first_derivatives_wrt_t`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`ct_first_derivatives_wrt_t`] for the whole call.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::{ct_first_derivatives_wrt_t, ct_first_derivatives_wrt_t_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = ct_first_derivatives_wrt_t_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(1000.0)).unwrap();
/// let plain = ct_first_derivatives_wrt_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert_eq!(r[1].as_ref().unwrap().value.to_bits(), plain[1].to_bits());
/// assert!(r[1].as_ref().unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ct_first_derivatives_wrt_t_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`ct_first_derivatives_wrt_t`]: the plain call.
///
/// # References
///
/// Same method and sources as `ct_first_derivatives_wrt_t` (a u form).
pub fn ct_first_derivatives_wrt_t_u<T: Float>(
    sa: Measured<T>,
    t: Measured<T>,
    p: Measured<T>,
) -> Result<[Result<Uncertain<T>, UncertainError>; 3], UncertainError> {
    let plain = ct_first_derivatives_wrt_t(sa.value(), t.value(), p.value())?;
    let mut idx = 0_usize;
    Ok(plain.map(|pv| {
        let k = idx;
        idx = idx.wrapping_add(1);
        u_call(
            pv,
            [sa.value(), t.value(), p.value()],
            [sa.std_dev(), t.std_dev(), p.std_dev()],
            [true, false, true],
            ["sa", "t", "p"],
            |v, need| ct_first_wrt_t_gradient(v, need, k),
        )
    }))
}

/// Gives [`ct_first_derivatives_wrt_t`] with the gradient of each output, for arrays of value and `std_dev` and an
/// optional correlation matrix. The gradient holds the partial derivative of every input, also
/// of an exact input. An output with no finite slope is `Err(Unavailable)`; the first output is
/// unavailable at `sa = 0`.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradients.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and the plain error as
/// [`UncertainError::Plain`], each for the whole call.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::ct_first_derivatives_wrt_t_propagate;
/// let r = ct_first_derivatives_wrt_t_propagate([35.0_f64, 10.0, 1000.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r[1].as_ref().unwrap().output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ct_first_derivatives_wrt_t_u`]: one measured number for each input.
/// - [`ct_first_derivatives_wrt_t`]: the plain call.
///
/// # References
///
/// Same method and sources as `ct_first_derivatives_wrt_t` (a propagate form).
pub fn ct_first_derivatives_wrt_t_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<[Result<Propagated<T, 3>, UncertainError>; 3], UncertainError> {
    let [sa, t, p] = value;
    let plain = ct_first_derivatives_wrt_t(sa, t, p)?;
    check_std_devs(&std_dev, &["sa", "t", "p"])?;
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let mut idx = 0_usize;
    Ok(plain.map(|pv| {
        let k = idx;
        idx = idx.wrapping_add(1);
        propagate_call(
            pv,
            value,
            std_dev,
            correlation,
            [true, false, true],
            ["sa", "t", "p"],
            |v, need| ct_first_wrt_t_gradient(v, need, k),
        )
    }))
}

/// Gives [`pt_first_derivatives`] with a standard deviation for each of its 2 outputs (`pt_SA`, `pt_CT`), from one
/// [`Measured`] for each of `sa`, `ct`. Each value has the same bits as the plain result. Each
/// output is a `Result`: an output with no finite slope is `Err(Unavailable)` with the reason,
/// and the other outputs are normal. At `sa = 0` the first output is the right limit and has no
/// derivative, so it is unavailable when an input has a `std_dev` above 0. The warning
/// `near_limit` names the first input with a lower limit 0 whose value minus 2 `std_dev` is
/// below 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`pt_first_derivatives`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`pt_first_derivatives`] for the whole call.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::{pt_first_derivatives, pt_first_derivatives_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = pt_first_derivatives_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0)).unwrap();
/// let plain = pt_first_derivatives(35.0_f64, 10.0).unwrap();
/// assert_eq!(r[1].as_ref().unwrap().value.to_bits(), plain[1].to_bits());
/// assert!(r[1].as_ref().unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`pt_first_derivatives_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`pt_first_derivatives`]: the plain call.
///
/// # References
///
/// Same method and sources as `pt_first_derivatives` (a u form).
pub fn pt_first_derivatives_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
) -> Result<[Result<Uncertain<T>, UncertainError>; 2], UncertainError> {
    let plain = pt_first_derivatives(sa.value(), ct.value())?;
    let mut idx = 0_usize;
    Ok(plain.map(|pv| {
        let k = idx;
        idx = idx.wrapping_add(1);
        u_call(
            pv,
            [sa.value(), ct.value()],
            [sa.std_dev(), ct.std_dev()],
            [true, false],
            ["sa", "ct"],
            |v, need| pt_first_gradient(v, need, k),
        )
    }))
}

/// Gives [`pt_first_derivatives`] with the gradient of each output, for arrays of value and `std_dev` and an
/// optional correlation matrix. The gradient holds the partial derivative of every input, also
/// of an exact input. An output with no finite slope is `Err(Unavailable)`; the first output is
/// unavailable at `sa = 0`.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradients.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and the plain error as
/// [`UncertainError::Plain`], each for the whole call.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::conservative::pt_first_derivatives_propagate;
/// let r = pt_first_derivatives_propagate([35.0_f64, 10.0], [0.01, 0.0], None).unwrap();
/// assert!(r[1].as_ref().unwrap().output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`pt_first_derivatives_u`]: one measured number for each input.
/// - [`pt_first_derivatives`]: the plain call.
///
/// # References
///
/// Same method and sources as `pt_first_derivatives` (a propagate form).
pub fn pt_first_derivatives_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<[Result<Propagated<T, 2>, UncertainError>; 2], UncertainError> {
    let [sa, ct] = value;
    let plain = pt_first_derivatives(sa, ct)?;
    check_std_devs(&std_dev, &["sa", "ct"])?;
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let mut idx = 0_usize;
    Ok(plain.map(|pv| {
        let k = idx;
        idx = idx.wrapping_add(1);
        propagate_call(
            pv,
            value,
            std_dev,
            correlation,
            [true, false],
            ["sa", "ct"],
            |v, need| pt_first_gradient(v, need, k),
        )
    }))
}
