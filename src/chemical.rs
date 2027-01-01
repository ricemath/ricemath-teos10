//! Chemical potentials and the dilution coefficient of seawater from the in-situ temperature.
//!
//! Row: CHEMICAL-POTENTIALS. Spec: `spec/chemical.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), functions [`chem_potential_water_t`],
//! [`chem_potential_relative_t`] and [`dilution_coefficient_t`].
//!
//! With `g`, `g_s` and `g_ss` from `crate::gibbs::gibbs_unchecked` (the derivatives with
//! respect to Absolute Salinity are per g/kg, and they need `sa > 0`), the forms are these
//! (units J/g, as in TEOS-10). Each result goes through `crate::error::value`:
//!
//! ```text
//! chem_potential_water_t    = (g - sa * g_s) / 1000    (sa = 0: g / 1000, g_s is not used)
//! chem_potential_relative_t = g_s
//! dilution_coefficient_t    = sa * g_ss
//! ```
//!
//! Inputs of every function: `crate::error::check_state` (`sa` finite and at least 0, `t`
//! finite, `p` finite and at least 0). [`chem_potential_relative_t`] and
//! [`dilution_coefficient_t`] then also `crate::error::check_positive` on `sa`. Fixture
//! rows use `k = 16`.

use crate::ct_props::{
    chem_potential_relative_t_gradient, chem_potential_water_t_gradient,
    dilution_coefficient_t_gradient,
};
use crate::error::{Error, check_positive, check_state, value};
use crate::float::Float;
use crate::gibbs::gibbs_unchecked;
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, propagate_call, u_call};

/// Gives the chemical potential of the water in seawater, in J/g, from the in-situ temperature.
///
/// # Usage
///
/// Use for the water component's chemical potential; use
/// [`chem_potential_relative_t`] for the relative chemical potential instead.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). Pure water (`sa = 0`) is supported.
/// Do not supply Practical Salinity or absolute pressure; the result is J/g, not J/kg.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`.
/// The first invalid input is named in argument order.
/// [`Error::NoValue`] if Gibbs evaluation or arithmetic produces a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{chem_potential_water_t, gibbs};
/// // Pure water at 10 degrees C and sea pressure zero: J/g.
/// let mu = chem_potential_water_t(0.0_f64, 10.0, 0.0).unwrap();
/// assert_eq!(mu, gibbs(0, 0, 0, 0.0_f64, 10.0, 0.0).unwrap() / 1000.0);
/// ```
///
/// # How it fits
///
/// [`chem_potential_relative_t`] gives the chemical potential of
/// the salt relative to the water. [`t_freezing`](crate::t_freezing) sets this value equal to that
/// of ice. Background: [Chemical potential](https://en.wikipedia.org/wiki/Chemical_potential).
///
/// # See also
///
/// - [`chem_potential_relative_t`]: relative chemical potential.
/// - [`dilution_coefficient_t`]: salinity-scaled derivative of the relative potential.
///
/// # Specification
/// Spec `spec/chemical.yaml` range note (the function group): sa finite and >= 0, t finite, p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42 g/kg (and 120, 50 at p = 0), t -5 to 40 degrees C (70 at p = 0), p 0 to 10^4 dbar; `chem_potential_relative_t` and `dilution_coefficient_t`: sa > 0
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: J/g.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
///
/// # References
/// Method: `docs/methods/chemical.md#chem_potential_water_t` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (2.9.4), printed page 19"; read directly.
pub fn chem_potential_water_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    let g = gibbs_unchecked(0, 0, 0, sa, t, p);
    let mu_j_per_kg = if sa == T::ZERO {
        g
    } else {
        g - sa * gibbs_unchecked(1, 0, 0, sa, t, p)
    };
    value(mu_j_per_kg / T::from_f64(1000.0))
}

/// Gives the relative chemical potential of seawater, in J/g: the chemical potential of the salt
/// relative to the water.
///
/// # Usage
///
/// Use for the Gibbs energy derivative with respect to Absolute Salinity;
/// use [`chem_potential_water_t`] for the water component's potential instead.
/// `sa` is Absolute Salinity in g/kg (finite, greater than 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). Zero salinity is excluded because the derivative is singular.
/// Do not supply Practical Salinity or absolute pressure; the result is J/g.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, nonpositive `sa`, or negative `p`.
/// Checks finite/nonnegative `sa`, finite `t`, and finite/nonnegative `p`, in that
/// order, then rejects zero `sa`.
/// [`Error::NoValue`] if Gibbs evaluation or arithmetic produces a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{chem_potential_relative_t, gibbs};
/// let mu = chem_potential_relative_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert_eq!(mu, gibbs(1, 0, 0, 35.0_f64, 10.0, 1000.0).unwrap());
/// ```
///
/// # How it fits
///
/// [`chem_potential_water_t`] gives the potential of the water
/// itself. [`dilution_coefficient_t`] multiplies the next salinity
/// derivative by `sa`. Background: [Chemical
/// potential](https://en.wikipedia.org/wiki/Chemical_potential).
///
/// # See also
///
/// - [`chem_potential_water_t`]: water component potential, including pure water.
/// - [`dilution_coefficient_t`]: salinity-scaled derivative of this potential.
///
/// # Specification
/// Spec `spec/chemical.yaml` range note (the function group): sa finite and >= 0, t finite, p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42 g/kg (and 120, 50 at p = 0), t -5 to 40 degrees C (70 at p = 0), p 0 to 10^4 dbar; `chem_potential_relative_t` and `dilution_coefficient_t`: sa > 0
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: J/g.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
///
/// # References
/// Method: `docs/methods/chemical.md#chem_potential_relative_t` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (2.9.6), printed page 19"; read directly.
pub fn chem_potential_relative_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    check_positive("sa", sa)?;
    value(gibbs_unchecked(1, 0, 0, sa, t, p))
}

/// Gives the dilution coefficient of seawater in J/g: `sa * g_ss`, the change of the relative
/// chemical potential with salinity, times `sa`.
///
/// # Usage
///
/// Use for `sa * g_ss`, the salinity-scaled derivative of the relative chemical
/// potential; use [`chem_potential_relative_t`] for that potential itself.
/// `sa` is Absolute Salinity in g/kg (finite, greater than 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). Zero salinity is excluded because `g_ss` is singular.
/// Do not supply Practical Salinity or absolute pressure; the result is J/g.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, nonpositive `sa`, or negative `p`.
/// Checks finite/nonnegative `sa`, finite `t`, and finite/nonnegative `p`, in that
/// order, then rejects zero `sa`.
/// [`Error::NoValue`] if Gibbs evaluation or arithmetic produces a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{dilution_coefficient_t, gibbs};
/// let d = dilution_coefficient_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert_eq!(d, 35.0 * gibbs(2, 0, 0, 35.0_f64, 10.0, 1000.0).unwrap());
/// ```
///
/// # How it fits
///
/// [`chem_potential_relative_t`] gives the potential that this
/// value differentiates. [`chem_potential_water_t`] gives the
/// potential of the water itself. Background: [Chemical
/// potential](https://en.wikipedia.org/wiki/Chemical_potential).
///
/// # See also
///
/// - [`chem_potential_relative_t`]: relative potential before differentiation.
/// - [`chem_potential_water_t`]: water component potential.
///
/// # Specification
/// Spec `spec/chemical.yaml` range note (the function group): sa finite and >= 0, t finite, p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42 g/kg (and 120, 50 at p = 0), t -5 to 40 degrees C (70 at p = 0), p 0 to 10^4 dbar; `chem_potential_relative_t` and `dilution_coefficient_t`: sa > 0
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: J/g.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
///
/// # References
/// Method: `docs/methods/chemical.md#dilution_coefficient_t` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn dilution_coefficient_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    check_positive("sa", sa)?;
    value(sa * gibbs_unchecked(2, 0, 0, sa, t, p))
}

/// Gives [`chem_potential_water_t`] with a standard deviation, from one [`Measured`] for each of
/// `sa`, `t`, `p`. The value has the same bits as the plain result. The `std_dev` is in J/g,
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// the first of `sa`, `p` whose value minus 2 `std_dev` is below 0. When `sa` has a `std_dev`
/// above 0 and `sa` is 0, the slope is infinite and the result is an error.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`chem_potential_water_t`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`chem_potential_water_t`];
/// [`UncertainError::Unavailable`] when the slope is infinite or the `std_dev` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::chemical::{chem_potential_water_t, chem_potential_water_t_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = chem_potential_water_t_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), chem_potential_water_t(35.0_f64, 10.0, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`chem_potential_water_t_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`chem_potential_water_t`]: the plain call.
///
/// # References
/// Same method and sources as `chem_potential_water_t`.
pub fn chem_potential_water_t_u<T: Float>(
    sa: Measured<T>,
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = chem_potential_water_t(sa.value(), t.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), t.value(), p.value()],
        [sa.std_dev(), t.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "t", "p"],
        chem_potential_water_t_gradient,
    )
}

/// Gives [`chem_potential_water_t`] with its gradient for arrays of value and `std_dev` and an
/// optional correlation matrix. The gradient holds the partial derivative of every input; at
/// `sa = 0` the slope with respect to `sa` is infinite and gives an error.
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
/// use ricemath_teos10::chemical::chem_potential_water_t_propagate;
/// let r = chem_potential_water_t_propagate([35.0_f64, 10.0, 1000.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`chem_potential_water_t_u`]: one measured number for each input.
/// - [`chem_potential_water_t`]: the plain call.
///
/// # References
/// Same method and sources as `chem_potential_water_t`.
pub fn chem_potential_water_t_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, t, p] = value;
    let plain = chem_potential_water_t(sa, t, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "t", "p"],
        chem_potential_water_t_gradient,
    )
}

/// Gives [`chem_potential_relative_t`] with a standard deviation, from one [`Measured`] for each
/// of `sa`, `t`, `p`. The value has the same bits as the plain result. The `std_dev` is in J/g,
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// the first of `sa`, `p` whose value minus 2 `std_dev` is below 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`chem_potential_relative_t`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`chem_potential_relative_t`] (also `sa = 0`);
/// [`UncertainError::Unavailable`] when the `std_dev` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::chemical::{chem_potential_relative_t, chem_potential_relative_t_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = chem_potential_relative_t_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), chem_potential_relative_t(35.0_f64, 10.0, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`chem_potential_relative_t_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`chem_potential_relative_t`]: the plain call.
///
/// # References
/// Same method and sources as `chem_potential_relative_t`.
pub fn chem_potential_relative_t_u<T: Float>(
    sa: Measured<T>,
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = chem_potential_relative_t(sa.value(), t.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), t.value(), p.value()],
        [sa.std_dev(), t.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "t", "p"],
        chem_potential_relative_t_gradient,
    )
}

/// Gives [`chem_potential_relative_t`] with its gradient for arrays of value and `std_dev` and an
/// optional correlation matrix. The gradient holds the partial derivative of every input.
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
/// use ricemath_teos10::chemical::chem_potential_relative_t_propagate;
/// let r = chem_potential_relative_t_propagate([35.0_f64, 10.0, 1000.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`chem_potential_relative_t_u`]: one measured number for each input.
/// - [`chem_potential_relative_t`]: the plain call.
///
/// # References
/// Same method and sources as `chem_potential_relative_t`.
pub fn chem_potential_relative_t_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, t, p] = value;
    let plain = chem_potential_relative_t(sa, t, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "t", "p"],
        chem_potential_relative_t_gradient,
    )
}

/// Gives [`dilution_coefficient_t`] with a standard deviation, from one [`Measured`] for each of
/// `sa`, `t`, `p`. The value has the same bits as the plain result. The `std_dev` is in J/g,
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// the first of `sa`, `p` whose value minus 2 `std_dev` is below 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`dilution_coefficient_t`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`dilution_coefficient_t`] (also `sa = 0`);
/// [`UncertainError::Unavailable`] when the `std_dev` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::chemical::{dilution_coefficient_t, dilution_coefficient_t_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = dilution_coefficient_t_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), dilution_coefficient_t(35.0_f64, 10.0, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`dilution_coefficient_t_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`dilution_coefficient_t`]: the plain call.
///
/// # References
/// Same method and sources as `dilution_coefficient_t`.
pub fn dilution_coefficient_t_u<T: Float>(
    sa: Measured<T>,
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = dilution_coefficient_t(sa.value(), t.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), t.value(), p.value()],
        [sa.std_dev(), t.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "t", "p"],
        dilution_coefficient_t_gradient,
    )
}

/// Gives [`dilution_coefficient_t`] with its gradient for arrays of value and `std_dev` and an
/// optional correlation matrix. The gradient holds the partial derivative of every input.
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
/// use ricemath_teos10::chemical::dilution_coefficient_t_propagate;
/// let r = dilution_coefficient_t_propagate([35.0_f64, 10.0, 1000.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`dilution_coefficient_t_u`]: one measured number for each input.
/// - [`dilution_coefficient_t`]: the plain call.
///
/// # References
/// Same method and sources as `dilution_coefficient_t`.
pub fn dilution_coefficient_t_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, t, p] = value;
    let plain = dilution_coefficient_t(sa, t, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "t", "p"],
        dilution_coefficient_t_gradient,
    )
}

#[rustfmt::skip]
#[path = "generated/chemical.rs"]
mod forms;
pub use forms::*;
