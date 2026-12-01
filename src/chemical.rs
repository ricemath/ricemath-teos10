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

/// The chemical potential of water in seawater, in J/g.
///
/// `sa` is the Absolute Salinity (g/kg), `t` the in-situ temperature (degrees C, ITS-90)
/// and `p` the sea pressure (dbar). The value is `(g - sa * g_s) / 1000`, where `g` is the
/// specific Gibbs energy (J/kg) and `g_s` its derivative with respect to `sa`. The factor
/// `1/1000` converts J/kg to J/g. At `sa = 0` the saline derivative is not used and the
/// result is `g / 1000`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"sa"`, `"t"` or `"p"` when an input is not finite or is outside
/// its domain (`sa` and `p` at least 0). [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_teos10::chemical::chem_potential_water_t;
/// // Standard ocean salinity, 0 degrees C, p = 0 (J/g).
/// let mu = chem_potential_water_t(35.16504_f64, 0.0, 0.0).unwrap();
/// assert!((mu - (-2.250_471_366_189_685_4)).abs() < 1e-12);
/// ```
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

/// The relative chemical potential of seawater, in J/g.
///
/// The value is `g_s`, the derivative of the specific Gibbs energy with respect to the
/// Absolute Salinity `sa` (g/kg). That derivative is already in J/g. `t` is the in-situ
/// temperature (degrees C, ITS-90) and `p` the sea pressure (dbar). `sa` must be greater
/// than 0, because the derivative of the saline basis term `x^2 ln x` is not finite at 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"sa"`, `"t"` or `"p"` when an input is not finite or is outside
/// its domain (`sa` greater than 0, `p` at least 0). [`Error::NoValue`] when the result is
/// not finite.
///
/// # Example
///
/// ```
/// use ricemath_teos10::chemical::chem_potential_relative_t;
/// // Standard ocean salinity, 0 degrees C, p = 0 (J/g).
/// let mu = chem_potential_relative_t(35.16504_f64, 0.0, 0.0).unwrap();
/// assert!((mu - 63.997_406_731_229_9).abs() < 1e-12);
/// ```
pub fn chem_potential_relative_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    check_positive("sa", sa)?;
    value(gibbs_unchecked(1, 0, 0, sa, t, p))
}

/// The dilution coefficient of seawater, in J/g.
///
/// The value is `sa * g_ss`, where `g_ss` is the second derivative of the specific Gibbs
/// energy with respect to the Absolute Salinity `sa` (g/kg). `t` is the in-situ temperature
/// (degrees C, ITS-90) and `p` the sea pressure (dbar). `sa` must be greater than 0, because
/// `g_ss` is not finite at 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"sa"`, `"t"` or `"p"` when an input is not finite or is outside
/// its domain (`sa` greater than 0, `p` at least 0). [`Error::NoValue`] when the result is
/// not finite.
///
/// # Example
///
/// ```
/// use ricemath_teos10::chemical::dilution_coefficient_t;
/// // Standard ocean salinity, 0 degrees C, p = 0 (J/g).
/// let d = dilution_coefficient_t(35.16504_f64, 0.0, 0.0).unwrap();
/// assert!((d - 69.942_951_361_534_75).abs() < 1e-12);
/// ```
pub fn dilution_coefficient_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    check_positive("sa", sa)?;
    value(sa * gibbs_unchecked(2, 0, 0, sa, t, p))
}
