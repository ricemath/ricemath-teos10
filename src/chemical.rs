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

use crate::error::{Error, check_positive, check_state, value};
use crate::float::Float;
use crate::gibbs::gibbs_unchecked;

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
pub fn dilution_coefficient_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    check_positive("sa", sa)?;
    value(sa * gibbs_unchecked(2, 0, 0, sa, t, p))
}
