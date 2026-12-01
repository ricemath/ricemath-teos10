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

/// The potential temperature of seawater at the reference sea pressure `p_ref`, degrees C.
///
/// `sa` is the Absolute Salinity (g/kg, finite, at least 0), `t` the in-situ temperature
/// (degrees C, ITS-90, finite), `p` the sea pressure (dbar, finite, at least 0) and `p_ref`
/// the reference sea pressure (dbar, finite, at least 0). The result is the temperature at
/// `p_ref` that has the entropy of the state `(sa, t, p)` (module doc).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"sa"`, `"t"`, `"p"` or `"p_ref"` for an input outside its domain;
/// [`Error::NoConvergence`] when the Newton iteration does not stop (not seen in the TEOS-10
/// range); [`Error::NoValue`] for a result that is not finite.
///
/// # Example
///
/// ```
/// use ricemath_teos10::potential::pt_from_t;
/// // 10 degrees C at 1000 dbar is 9.8794 degrees C at the surface.
/// let pt = pt_from_t(35.0_f64, 10.0, 1000.0, 0.0).unwrap();
/// assert!((pt - 9.879_380_072_781_62).abs() < 1e-12);
/// ```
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

/// The potential temperature of seawater at the reference sea pressure 0, degrees C.
///
/// The same as [`pt_from_t`] with `p_ref = 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"sa"`, `"t"` or `"p"` for an input outside its domain; the other
/// errors of [`pt_from_t`].
///
/// # Example
///
/// ```
/// use ricemath_teos10::potential::{pt0_from_t, pt_from_t};
/// let a = pt0_from_t(35.0_f64, 2.0, 4000.0).unwrap();
/// assert_eq!(a.to_bits(), pt_from_t(35.0_f64, 2.0, 4000.0, 0.0).unwrap().to_bits());
/// assert!(a < 2.0);
/// ```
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
