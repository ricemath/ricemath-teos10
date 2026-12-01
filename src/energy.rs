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
use crate::error::{Error, check_state, value};
use crate::float::Float;
use crate::gibbs::gibbs_unchecked;

/// The specific entropy of seawater, J/(kg K).
///
/// `eta = -g_t`, with `g_t` the derivative of the specific Gibbs energy with respect to
/// the in-situ temperature (per K). `sa` is the Absolute Salinity (g/kg, finite, at least
/// 0), `t` the in-situ temperature (degrees C, ITS-90, finite) and `p` the sea pressure
/// (dbar, finite, at least 0).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"sa"`, `"t"` or `"p"` for an input outside its domain;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_teos10::energy::entropy_t;
/// // Standard seawater at 15 degrees C and the surface.
/// let eta = entropy_t(35.165_04_f64, 15.0, 0.0).unwrap();
/// assert!((eta - 213.253_279_314_917_34).abs() < 1e-9);
/// ```
pub fn entropy_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    value(-gibbs_unchecked(0, 1, 0, sa, t, p))
}

/// The specific enthalpy of seawater, J/kg.
///
/// `h = g - (T0 + t) g_t`, with `g` the specific Gibbs energy (J/kg), `g_t` its
/// temperature derivative (J/(kg K)) and `T0 + t` the absolute temperature (K). `sa` is
/// the Absolute Salinity (g/kg, finite, at least 0), `t` the in-situ temperature
/// (degrees C, ITS-90, finite) and `p` the sea pressure (dbar, finite, at least 0).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"sa"`, `"t"` or `"p"` for an input outside its domain;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_teos10::energy::enthalpy_t;
/// // Standard seawater at 15 degrees C and the surface.
/// let h = enthalpy_t(35.165_04_f64, 15.0, 0.0).unwrap();
/// assert!((h - 59_835.749_134_682_854).abs() < 1e-6);
/// ```
pub fn enthalpy_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    let big_t = T::from_f64(T0) + t;
    value(gibbs_unchecked(0, 0, 0, sa, t, p) - big_t * gibbs_unchecked(0, 1, 0, sa, t, p))
}

/// The specific internal energy of seawater, J/kg.
///
/// `u = g - (T0 + t) g_t - pa g_p`, the enthalpy minus `pa / rho`. `pa = P0 + DBAR_TO_PA * p`
/// is the absolute pressure (Pa) and `g_p` is the specific volume (m^3/kg). `sa` is the
/// Absolute Salinity (g/kg, finite, at least 0), `t` the in-situ temperature (degrees C,
/// ITS-90, finite) and `p` the sea pressure (dbar, finite, at least 0).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"sa"`, `"t"` or `"p"` for an input outside its domain;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_teos10::energy::internal_energy_t;
/// // Standard seawater at 15 degrees C and the surface.
/// let u = internal_energy_t(35.165_04_f64, 15.0, 0.0).unwrap();
/// assert!((u - 59_736.989_517_409_02).abs() < 1e-6);
/// ```
pub fn internal_energy_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    let big_t = T::from_f64(T0) + t;
    let pa = T::from_f64(P0) + T::from_f64(DBAR_TO_PA) * p;
    value(
        gibbs_unchecked(0, 0, 0, sa, t, p)
            - big_t * gibbs_unchecked(0, 1, 0, sa, t, p)
            - pa * gibbs_unchecked(0, 0, 1, sa, t, p),
    )
}

/// The isobaric specific heat capacity of seawater, J/(kg K).
///
/// `cp = -(T0 + t) g_tt`, with `g_tt` the second temperature derivative of the specific
/// Gibbs energy and `T0 + t` the absolute temperature (K). `sa` is the Absolute Salinity
/// (g/kg, finite, at least 0), `t` the in-situ temperature (degrees C, ITS-90, finite)
/// and `p` the sea pressure (dbar, finite, at least 0).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"sa"`, `"t"` or `"p"` for an input outside its domain;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_teos10::energy::cp_t;
/// // Standard seawater at 15 degrees C and the surface.
/// let cp = cp_t(35.165_04_f64, 15.0, 0.0).unwrap();
/// assert!((cp - 3_993.078_408_481_015_2).abs() < 1e-9);
/// ```
pub fn cp_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    let big_t = T::from_f64(T0) + t;
    value(-big_t * gibbs_unchecked(0, 2, 0, sa, t, p))
}
