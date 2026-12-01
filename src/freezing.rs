//! The freezing temperature of seawater (air-free) and its Conservative Temperature.
//!
//! Row `FREEZING`. Spec: `spec/freezing.yaml`; replay and property tests: `tests/freezing.rs`.
//!
//! Public functions (the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn t_freezing<T: Float>(sa: T, p: T) -> Result<T, Error>
//! pub fn ct_freezing<T: Float>(sa: T, p: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (arguments `a1 = sa`, `a2 = p`).
//!
//! Inputs: `sa` by `crate::error::check_non_negative("sa", sa)`, then `p` by
//! `check_non_negative("p", p)`. Each result goes through `crate::error::value`.
//!
//! Method: at the freezing temperature the chemical potential of water in seawater equals the
//! Gibbs energy of ice Ih. With `g`, `g_s`, `g_t`, `g_st` from `crate::gibbs::gibbs_unchecked`
//! and `gi`, `gi_t` from `crate::ice::gibbs_ice_unchecked`:
//!
//! ```text
//! t_freezing:  root of r(x) = g(sa, x, p) - sa * g_s(sa, x, p) - gi(x, p),
//!              r'(x) = g_t(sa, x, p) - sa * g_st(sa, x, p) - gi_t(x, p),
//!              by crate::solve::newton from x0 = 0; at sa = 0 the terms with g_s and g_st
//!              are left out (their product with sa is 0, and g_s is not finite at sa = 0)
//! ct_freezing = crate::conservative::ct_from_t(sa, t_freezing(sa, p), p)
//! ```
//!
//! The water is air-free: the air saturation term of other TEOS-10 tools is not in 0.1
//! (`PLAN.md`). Fixture rows: `k = 32`.

use crate::conservative::ct_from_t;
use crate::error::{Error, check_non_negative, value};
use crate::float::Float;
use crate::gibbs::gibbs_unchecked;
use crate::ice::gibbs_ice_unchecked;
use crate::solve::newton;

/// In-situ freezing temperature of air-free seawater, degrees C (ITS-90).
///
/// Solves `g(sa, t, p) - sa * g_s(sa, t, p) = g_ice(t, p)` by Newton steps
/// starting at zero, using the temperature derivative of each term. At zero salinity
/// the salinity derivative term is omitted. Both Gibbs energies are in J/kg.
/// `sa` is Absolute Salinity (g/kg); `p` is sea pressure (dbar). Both must be finite
/// and at least zero, and are checked in argument order.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"` or `"p"` for an invalid input;
/// [`Error::NoConvergence`] if Newton iteration does not stop;
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_teos10::freezing::t_freezing;
/// let t = t_freezing(0.0_f64, 0.0).unwrap();
/// // Pure water at sea pressure zero freezes between 0.002 and 0.003 degrees C.
/// assert!(t > 0.002 && t < 0.003);
/// ```
pub fn t_freezing<T: Float>(sa: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_non_negative("p", p)?;
    let root = newton(
        |x| {
            let mut water = gibbs_unchecked(0, 0, 0, sa, x, p);
            let mut slope = gibbs_unchecked(0, 1, 0, sa, x, p);
            if sa != T::ZERO {
                water = water - sa * gibbs_unchecked(1, 0, 0, sa, x, p);
                slope = slope - sa * gibbs_unchecked(1, 1, 0, sa, x, p);
            }
            Ok((
                water - gibbs_ice_unchecked(0, 0, x, p),
                slope - gibbs_ice_unchecked(1, 0, x, p),
            ))
        },
        T::ZERO,
    )?;
    value(root)
}

/// Conservative Temperature at freezing of air-free seawater, degrees C.
///
/// Evaluates `ct_from_t(sa, t_freezing(sa, p), p)`, converting the chemical-potential
/// equilibrium temperature to Conservative Temperature. `sa` is Absolute Salinity
/// (g/kg); `p` is sea pressure (dbar). Both must be finite and at least zero,
/// and are checked in argument order.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"` or `"p"` for an invalid input;
/// errors from [`t_freezing`] and [`ct_from_t`] pass through, including
/// [`Error::NoConvergence`]; [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_teos10::freezing::ct_freezing;
/// let ct = ct_freezing(35.0_f64, 0.0).unwrap();
/// // At this salinity and pressure the result is between -2 and -1 degrees C.
/// assert!(ct > -2.0 && ct < -1.0);
/// ```
pub fn ct_freezing<T: Float>(sa: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_non_negative("p", p)?;
    let t = t_freezing(sa, p)?;
    value(ct_from_t(sa, t, p)?)
}
