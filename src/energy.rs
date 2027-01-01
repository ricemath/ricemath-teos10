//! Specific entropy, enthalpy, internal energy and isobaric heat capacity of seawater
//! from the in-situ temperature.
//!
//! Row: `ENERGY-T`. Spec: `spec/energy.yaml`. Fixture rows: `tests/fixtures/values.tsv`
//! (and the `_f32` twin), functions `entropy_t`, `enthalpy_t`, `internal_energy_t` and
//! `cp_t` (arguments `sa`, `t`, `p`).
//!
//! Each function checks the state with `crate::error::check_state`, then evaluates the
//! Gibbs derivatives with `crate::gibbs::gibbs_unchecked`.
//! With `g`, `g_t`, `g_tt` and `g_p` those derivatives, `big_t = T0 + t` and
//! `pa = P0 + DBAR_TO_PA * p` (constants of [`crate::constants`], converted by
//! [`Float::from_f64`]), the forms are:
//!
//! ```text
//! entropy_t          = -g_t                              J/(kg K)
//! enthalpy_t         = g - big_t * g_t                   J/kg
//! internal_energy_t  = g - big_t * g_t - pa * g_p        J/kg
//! cp_t               = -big_t * g_tt                     J/(kg K)
//! ```
//!
//! The entropy and the enthalpy are near 0 at SA = SSO, t = 0, p = 0 (the reference state
//! of TEOS-10). The residual there is far below a typical value of either quantity. The
//! scale of those fixture rows holds the term sums of the Gibbs function, so an absolute
//! error of a few `EPSILON` times the term sums passes.

use crate::constants::{DBAR_TO_PA, P0, T0};
use crate::ct_props::{
    cp_t_gradient, enthalpy_t_gradient, entropy_t_gradient, internal_energy_t_gradient,
};
use crate::error::{Error, check_state, value};
use crate::float::Float;
use crate::gibbs::gibbs_unchecked;
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, propagate_call, u_call};

/// Gives the specific entropy of seawater in J/(kg K), from the in-situ temperature.
///
/// # Usage
///
/// Use for specific entropy; use [`cp_t`] for its temperature response.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). Do not pass Practical Salinity or absolute pressure.
/// Fixtures cover SA 0 to 42, t -5 to 40, p 0 to 10000; surface extensions
/// include (SA, t) = (120, 25) and (50, 70). These are coverage, not input limits.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`,
/// checked in argument order (`sa`, `t`, `p`).
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::entropy_t;
/// let entropy = entropy_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!(entropy > entropy_t(35.0_f64, 0.0, 1000.0).unwrap());
/// ```
///
/// # How it fits
///
/// [`pt_from_t`](crate::pt_from_t) keeps this value fixed. [`cp_t`] tells how fast the
/// entropy changes with temperature. Background: [Entropy](https://en.wikipedia.org/wiki/Entropy).
///
/// # See also
///
/// - [`cp_t`]: isobaric heat capacity.
/// - [`crate::pt_from_t`]: temperature at another pressure with the same entropy.
///
/// # Specification
/// Spec `spec/energy.yaml` range note (the function group): sa finite and >= 0, t finite, p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42 g/kg (and 120, 50 at p = 0), t -5 to 40 degrees C (70 at p = 0), p 0 to 10^4 dbar
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: J/(kg K).
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
///
/// # References
/// Method: `docs/methods/energy.md#entropy_t` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (2.10.1), printed page 20"; read directly.
pub fn entropy_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    value(-gibbs_unchecked(0, 1, 0, sa, t, p))
}

/// Gives the specific enthalpy of seawater in J/kg, from the in-situ temperature: the heat content
/// of the water at its pressure.
///
/// # Usage
///
/// Use for in-situ enthalpy; [`crate::pot_enthalpy_from_pt`] uses surface potential t.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). Do not pass Practical Salinity or absolute pressure.
/// Fixtures cover SA 0 to 42, t -5 to 40, p 0 to 10000; surface extensions
/// include (SA, t) = (120, 25) and (50, 70). These are coverage, not input limits.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`,
/// checked in argument order (`sa`, `t`, `p`).
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{enthalpy_t, pot_enthalpy_from_pt};
/// let enthalpy = enthalpy_t(35.0_f64, 10.0, 0.0).unwrap();
/// assert_eq!(enthalpy, pot_enthalpy_from_pt(35.0_f64, 10.0).unwrap());
/// // f32 uses the same f64 calculation at exactly represented f32 inputs.
/// let narrow = enthalpy_t(35.0_f32, 10.0, 1000.0).unwrap();
/// let wide = enthalpy_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert_eq!(narrow.to_bits(), <f32 as ricemath_teos10::Float>::from_f64(wide).to_bits());
/// ```
///
/// # How it fits
///
/// [`internal_energy_t`] subtracts the pressure work.
/// [`pot_enthalpy_from_pt`](crate::pot_enthalpy_from_pt) is the value at sea pressure 0 that leads
/// to Conservative Temperature. Background: [Enthalpy](https://en.wikipedia.org/wiki/Enthalpy).
///
/// # See also
///
/// - [`internal_energy_t`]: enthalpy minus absolute pressure times specific volume.
/// - [`crate::pot_enthalpy_from_pt`]: potential enthalpy at sea pressure zero.
///
/// # Specification
/// Spec `spec/energy.yaml` range note (the function group): sa finite and >= 0, t finite, p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42 g/kg (and 120, 50 at p = 0), t -5 to 40 degrees C (70 at p = 0), p 0 to 10^4 dbar
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: J/kg.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: f32 inputs are converted exactly to f64; f64 accumulation followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/energy.md#enthalpy_t` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (2.12.1), printed page 21"; read directly.
pub fn enthalpy_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    // Sum in f64 and round once (rule D45).
    let (sa, t, p) = (sa.to_f64(), t.to_f64(), p.to_f64());
    let big_t = T0 + t;
    value(T::from_f64(
        gibbs_unchecked(0, 0, 0, sa, t, p) - big_t * gibbs_unchecked(0, 1, 0, sa, t, p),
    ))
}

/// Gives the specific internal energy of seawater in J/kg, from the in-situ temperature: the energy
/// stored in the water, without the pressure work.
///
/// # Usage
///
/// Use for energy excluding pressure-volume work; [`enthalpy_t`] includes that work.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). Do not pass Practical Salinity or absolute pressure.
/// Fixtures cover SA 0 to 42, t -5 to 40, p 0 to 10000; surface extensions
/// include (SA, t) = (120, 25) and (50, 70). These are coverage, not input limits.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`,
/// checked in argument order (`sa`, `t`, `p`).
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{internal_energy_t, enthalpy_t};
/// let energy = internal_energy_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!(energy < enthalpy_t(35.0_f64, 10.0, 1000.0).unwrap());
/// // f32 uses the same f64 calculation at exactly represented f32 inputs.
/// let narrow = internal_energy_t(35.0_f32, 10.0, 1000.0).unwrap();
/// let wide = internal_energy_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert_eq!(narrow.to_bits(), <f32 as ricemath_teos10::Float>::from_f64(wide).to_bits());
/// ```
///
/// # How it fits
///
/// [`enthalpy_t`] includes the pressure work. [`specvol_t`](crate::specvol_t)
/// gives the volume that the pressure term uses. Background: [Internal
/// energy](https://en.wikipedia.org/wiki/Internal_energy).
///
/// # See also
///
/// - [`enthalpy_t`]: includes pressure-volume work.
/// - [`crate::specvol_t`]: volume per mass used in that work.
///
/// # Specification
/// Spec `spec/energy.yaml` range note (the function group): sa finite and >= 0, t finite, p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42 g/kg (and 120, 50 at p = 0), t -5 to 40 degrees C (70 at p = 0), p 0 to 10^4 dbar
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: J/kg.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: f32 inputs are converted exactly to f64; f64 accumulation followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/energy.md#internal_energy_t` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (2.11.1), printed page 20"; read directly.
pub fn internal_energy_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    // Sum in f64 and round once (rule D45): the terms cancel strongly in f32.
    let (sa, t, p) = (sa.to_f64(), t.to_f64(), p.to_f64());
    let big_t = T0 + t;
    let pa = P0 + DBAR_TO_PA * p;
    value(T::from_f64(
        gibbs_unchecked(0, 0, 0, sa, t, p)
            - big_t * gibbs_unchecked(0, 1, 0, sa, t, p)
            - pa * gibbs_unchecked(0, 0, 1, sa, t, p),
    ))
}

/// Gives the isobaric specific heat capacity of seawater in J/(kg K): the heat that 1 kg of water
/// takes in to warm by 1 K at constant pressure.
///
/// # Usage
///
/// Use for heat capacity at fixed pressure; [`enthalpy_t`] gives the enthalpy itself.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). Do not pass Practical Salinity or absolute pressure.
/// Fixtures cover SA 0 to 42, t -5 to 40, p 0 to 10000; surface extensions
/// include (SA, t) = (120, 25) and (50, 70). These are coverage, not input limits.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`,
/// checked in argument order (`sa`, `t`, `p`).
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::cp_t;
/// let heat_capacity = cp_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!(heat_capacity > 0.0);
/// ```
///
/// # How it fits
///
/// [`enthalpy_t`] changes with temperature at this rate.
/// [`entropy_t`] is the entropy whose temperature derivative leads to it.
/// Background: [Heat capacity](https://en.wikipedia.org/wiki/Heat_capacity).
///
/// # See also
///
/// - [`enthalpy_t`]: enthalpy whose temperature derivative is heat capacity.
/// - [`entropy_t`]: specific entropy.
///
/// # Specification
/// Spec `spec/energy.yaml` range note (the function group): sa finite and >= 0, t finite, p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42 g/kg (and 120, 50 at p = 0), t -5 to 40 degrees C (70 at p = 0), p 0 to 10^4 dbar
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: J/(kg K).
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
///
/// # References
/// Method: `docs/methods/energy.md#cp_t` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (2.20.1), printed page 24"; read directly.
pub fn cp_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    let big_t = T::from_f64(T0) + t;
    value(-big_t * gibbs_unchecked(0, 2, 0, sa, t, p))
}

/// Gives [`entropy_t`] with a standard deviation, from one [`Measured`] for each of `sa`, `t`,
/// `p`. The value has the same bits as the plain result. The `std_dev` is in J/(kg K),
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// the first of `sa`, `p` whose value minus 2 `std_dev` is below 0. At `sa = 0` the slope with
/// respect to `sa` is infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`entropy_t`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`entropy_t`]; [`UncertainError::Unavailable`]
/// when the slope is infinite or the `std_dev` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::energy::{entropy_t, entropy_t_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = entropy_t_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), entropy_t(35.0_f64, 10.0, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`entropy_t_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`entropy_t`]: the plain call.
///
/// # References
/// Same method and sources as `entropy_t`.
pub fn entropy_t_u<T: Float>(
    sa: Measured<T>,
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = entropy_t(sa.value(), t.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), t.value(), p.value()],
        [sa.std_dev(), t.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "t", "p"],
        entropy_t_gradient,
    )
}

/// Gives [`entropy_t`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input; at `sa = 0`
/// the slope with respect to `sa` is infinite and gives an error.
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
/// use ricemath_teos10::energy::entropy_t_propagate;
/// let r = entropy_t_propagate([35.0_f64, 10.0, 1000.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`entropy_t_u`]: one measured number for each input.
/// - [`entropy_t`]: the plain call.
///
/// # References
/// Same method and sources as `entropy_t`.
pub fn entropy_t_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, t, p] = value;
    let plain = entropy_t(sa, t, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "t", "p"],
        entropy_t_gradient,
    )
}

/// Gives [`enthalpy_t`] with a standard deviation, from one [`Measured`] for each of `sa`, `t`,
/// `p`. The value has the same bits as the plain result. The `std_dev` is in J/kg, calculated
/// in `f64` with exact derivatives and rounded once. The warning `near_limit` names the first
/// of `sa`, `p` whose value minus 2 `std_dev` is below 0. At `sa = 0` the slope with respect to
/// `sa` is infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`enthalpy_t`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`enthalpy_t`]; [`UncertainError::Unavailable`]
/// when the slope is infinite or the `std_dev` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::energy::{enthalpy_t, enthalpy_t_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = enthalpy_t_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), enthalpy_t(35.0_f64, 10.0, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`enthalpy_t_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`enthalpy_t`]: the plain call.
///
/// # References
/// Same method and sources as `enthalpy_t`.
pub fn enthalpy_t_u<T: Float>(
    sa: Measured<T>,
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = enthalpy_t(sa.value(), t.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), t.value(), p.value()],
        [sa.std_dev(), t.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "t", "p"],
        enthalpy_t_gradient,
    )
}

/// Gives [`enthalpy_t`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input; at `sa = 0`
/// the slope with respect to `sa` is infinite and gives an error.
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
/// use ricemath_teos10::energy::enthalpy_t_propagate;
/// let r = enthalpy_t_propagate([35.0_f64, 10.0, 1000.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`enthalpy_t_u`]: one measured number for each input.
/// - [`enthalpy_t`]: the plain call.
///
/// # References
/// Same method and sources as `enthalpy_t`.
pub fn enthalpy_t_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, t, p] = value;
    let plain = enthalpy_t(sa, t, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "t", "p"],
        enthalpy_t_gradient,
    )
}

/// Gives [`internal_energy_t`] with a standard deviation, from one [`Measured`] for each of
/// `sa`, `t`, `p`. The value has the same bits as the plain result. The `std_dev` is in J/kg,
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// the first of `sa`, `p` whose value minus 2 `std_dev` is below 0. At `sa = 0` the slope with
/// respect to `sa` is infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`internal_energy_t`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`internal_energy_t`];
/// [`UncertainError::Unavailable`] when the slope is infinite or the `std_dev` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::energy::{internal_energy_t, internal_energy_t_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = internal_energy_t_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), internal_energy_t(35.0_f64, 10.0, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`internal_energy_t_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`internal_energy_t`]: the plain call.
///
/// # References
/// Same method and sources as `internal_energy_t`.
pub fn internal_energy_t_u<T: Float>(
    sa: Measured<T>,
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = internal_energy_t(sa.value(), t.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), t.value(), p.value()],
        [sa.std_dev(), t.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "t", "p"],
        internal_energy_t_gradient,
    )
}

/// Gives [`internal_energy_t`] with its gradient for arrays of value and `std_dev` and an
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
/// use ricemath_teos10::energy::internal_energy_t_propagate;
/// let r = internal_energy_t_propagate([35.0_f64, 10.0, 1000.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`internal_energy_t_u`]: one measured number for each input.
/// - [`internal_energy_t`]: the plain call.
///
/// # References
/// Same method and sources as `internal_energy_t`.
pub fn internal_energy_t_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, t, p] = value;
    let plain = internal_energy_t(sa, t, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "t", "p"],
        internal_energy_t_gradient,
    )
}

/// Gives [`cp_t`] with a standard deviation, from one [`Measured`] for each of `sa`, `t`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is in J/(kg K), calculated in
/// `f64` with exact derivatives and rounded once. The warning `near_limit` names the first of
/// `sa`, `p` whose value minus 2 `std_dev` is below 0. At `sa = 0` the slope with respect to
/// `sa` is infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`cp_t`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`cp_t`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the `std_dev` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::energy::{cp_t, cp_t_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = cp_t_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), cp_t(35.0_f64, 10.0, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`cp_t_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`cp_t`]: the plain call.
///
/// # References
/// Same method and sources as `cp_t`.
pub fn cp_t_u<T: Float>(
    sa: Measured<T>,
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = cp_t(sa.value(), t.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), t.value(), p.value()],
        [sa.std_dev(), t.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "t", "p"],
        cp_t_gradient,
    )
}

/// Gives [`cp_t`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input; at `sa = 0`
/// the slope with respect to `sa` is infinite and gives an error.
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
/// use ricemath_teos10::energy::cp_t_propagate;
/// let r = cp_t_propagate([35.0_f64, 10.0, 1000.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`cp_t_u`]: one measured number for each input.
/// - [`cp_t`]: the plain call.
///
/// # References
/// Same method and sources as `cp_t`.
pub fn cp_t_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, t, p] = value;
    let plain = cp_t(sa, t, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "t", "p"],
        cp_t_gradient,
    )
}

#[rustfmt::skip]
#[path = "generated/energy.rs"]
mod forms;
pub use forms::*;
