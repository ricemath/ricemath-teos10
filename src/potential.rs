//! The potential temperature: the temperature that a water parcel has after an adiabatic and
//! isohaline move to a reference pressure.
//!
//! Row: seed. Spec: `spec/potential.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `pt_from_t` and `pt0_from_t`.
//!
//! The potential temperature `pt` is the root of the entropy equation (the entropy is
//! `-g_T`, design point C7 of `PLAN.md`):
//!
//! ```text
//! r(x) = g_T(SA, x, p_ref) - g_T(SA, t, p) = 0,     r'(x) = g_TT(SA, x, p_ref)
//! ```
//!
//! Method: the private Newton iteration `crate::solve::newton` from the start `x0 = t`, with
//! the residual and the slope from `crate::gibbs::gibbs_unchecked`. `g_TT` is negative for
//! every state of the TEOS-10 range, so the entropy rises with the temperature and the root
//! is unique. Near the root the steps are of the size of the rounding of `r`, and the stop
//! rule of the solver ends the iteration there.

use crate::error::{Error, check_non_negative, check_state, value};
use crate::float::Float;
use crate::gibbs::gibbs_unchecked;
use crate::solve::newton;

/// Gives the potential temperature: the temperature that a water parcel gets when you move it to
/// the reference sea pressure `p_ref` without heat exchange, in degrees C. Use it to compare water
/// from different depths.
///
/// # Usage
///
/// Use for an entropy-preserving move to `p_ref`; [`pt0_from_t`] uses the surface.
/// `p_ref` is reference sea pressure in dbar (finite, at least 0).
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). Do not pass Practical Salinity or absolute pressure.
/// Fixtures cover SA 0 to 42, t -5 to 40, p 0 to 10000; surface extensions
/// include (SA, t) = (120, 25) and (50, 70). These are coverage, not input limits.
/// Do not confuse potential temperature with Conservative Temperature.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, negative `p`, or negative `p_ref`,
/// checked in argument order (`sa`, `t`, `p`, `p_ref`).
/// [`Error::NoValue`] if the computed result is not finite.
/// [`Error::NoConvergence`] if a Newton step has zero slope or is nonfinite,
/// or if the iteration fails to stop within 50 steps.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{pt_from_t, pt0_from_t};
/// let potential = pt_from_t(35.0_f64, 10.0, 1000.0, 0.0).unwrap();
/// assert_eq!(potential, pt0_from_t(35.0_f64, 10.0, 1000.0).unwrap());
/// ```
///
/// # How it fits
///
/// [`pt0_from_t`] is this function with `p_ref` = 0.
/// [`ct_from_t`](crate::ct_from_t) goes one step further to Conservative Temperature. Background:
/// [Potential temperature](https://en.wikipedia.org/wiki/Potential_temperature).
///
/// # See also
///
/// - [`pt0_from_t`]: surface reference pressure.
/// - [`crate::ct_from_t`]: Conservative Temperature from in-situ temperature.
///
/// # Specification
/// Spec `spec/potential.yaml` range note (the function group): sa finite and >= 0, t finite, p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42 g/kg (and 120, 50 at p = 0), t -5 to 40 degrees C (70 at p = 0), p 0 to 10^4 dbar; `p_ref` finite and >= 0
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar; `p_ref` sea dbar. Result units: degrees C (ITS-90).
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn pt_from_t<T: Float>(sa: T, t: T, p: T, p_ref: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    check_non_negative("p_ref", p_ref)?;
    let target = gibbs_unchecked(0, 1, 0, sa, t, p);
    let root = newton(
        |x| {
            let r = gibbs_unchecked(0, 1, 0, sa, x, p_ref) - target;
            Ok((r, gibbs_unchecked(0, 2, 0, sa, x, p_ref)))
        },
        t,
    )?;
    value(root)
}

/// Gives the potential temperature at the sea surface (sea pressure 0), in degrees C. Use it to
/// compare water from different depths.
///
/// # Usage
///
/// Use for surface potential temperature; [`pt_from_t`] accepts any reference pressure.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). Do not pass Practical Salinity or absolute pressure.
/// Fixtures cover SA 0 to 42, t -5 to 40, p 0 to 10000; surface extensions
/// include (SA, t) = (120, 25) and (50, 70). These are coverage, not input limits.
/// For Conservative Temperature (CT), use [`crate::pt_from_ct`] instead.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`,
/// checked in argument order (`sa`, `t`, `p`).
/// [`Error::NoValue`] if the computed result is not finite.
/// [`Error::NoConvergence`] if a Newton step has zero slope or is nonfinite,
/// or if the iteration fails to stop within 50 steps.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{pt0_from_t, pt_from_t};
/// let potential = pt0_from_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert_eq!(potential, pt_from_t(35.0_f64, 10.0, 1000.0, 0.0).unwrap());
/// ```
///
/// # How it fits
///
/// It is the first step of [`ct_from_t`](crate::ct_from_t). Use [`pt_from_t`]
/// when the reference pressure is not 0. Background: [Potential
/// temperature](https://en.wikipedia.org/wiki/Potential_temperature).
///
/// # See also
///
/// - [`pt_from_t`]: arbitrary reference pressure.
/// - [`crate::pt_from_ct`]: surface potential temperature from CT.
///
/// # Specification
/// Spec `spec/potential.yaml` range note (the function group): sa finite and >= 0, t finite, p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42 g/kg (and 120, 50 at p = 0), t -5 to 40 degrees C (70 at p = 0), p 0 to 10^4 dbar; `p_ref` finite and >= 0
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: degrees C (ITS-90).
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn pt0_from_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    pt_from_t(sa, t, p, T::ZERO)
}

#[cfg(test)]
mod tests {
    use super::{pt_from_t, pt0_from_t};
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn same_pressure_gives_the_same_temperature() {
        for t in [-1.5_f64, 0.0, 12.5, 35.0] {
            let pt = pt_from_t(35.0, t, 2000.0, 2000.0).unwrap();
            assert!(Float::abs(pt - t) <= 4.0 * f64::EPSILON * Float::max(Float::abs(t), 1.0));
        }
    }

    #[test]
    fn round_trip_and_errors() {
        let pt = pt0_from_t(35.0_f64, 3.0, 5000.0).unwrap();
        let back = pt_from_t(35.0_f64, pt, 0.0, 5000.0).unwrap();
        assert!(Float::abs(back - 3.0) <= 1e-13, "{back}");
        assert!(matches!(
            pt_from_t(35.0_f64, 1.0, 1.0, -1.0),
            Err(Error::InvalidInput { name: "p_ref", .. })
        ));
        assert!(matches!(
            pt0_from_t(-1.0_f32, 1.0, 1.0),
            Err(Error::InvalidInput { name: "sa", .. })
        ));
    }
}
