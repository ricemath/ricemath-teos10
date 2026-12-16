//! Frazil ice: seawater and ice Ih at the freezing equilibrium.
//!
//! Air-free seawater. Specification: `spec/frazil.yaml`.

use crate::Float;
use crate::conservative::ct_from_enthalpy;
use crate::constants::{CP0, T0};
use crate::ct_props::enthalpy;
use crate::error::{Error, check_finite, check_non_negative, check_positive, invalid, value};
use crate::freezing::{
    ct_freezing, ct_freezing_first_derivatives, pot_enthalpy_ice_freezing, t_freezing,
    t_freezing_dp, t_freezing_dsa,
};
use crate::gibbs::gibbs_unchecked;
use crate::ice::{enthalpy_ice, gibbs_ice_unchecked, pt0_from_t_ice};
use crate::solve::newton;

/// Rates of an adiabatic change of pressure of seawater with frazil ice.
///
/// Returns `(dSA/dCT, dSA/dP, dCT/dP)` in (g/kg)/K, (g/kg)/Pa and K/Pa. `sa` is the Absolute
/// Salinity of the liquid (g/kg, above 0), `p` the sea pressure (dbar, at least 0) and `w_ih`
/// the ice mass fraction in `[0, 1)`. The liquid stays at freezing, the entropy of the mixture
/// is constant and `(1 - w_ih) sa` is constant.
///
/// # Usage
///
/// Use for the change of state of a parcel with frazil ice that moves vertically.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"`, `"p"` or `"w_ih"`; errors of the freezing
/// functions; [`Error::NoValue`] when a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::frazil::frazil_ratios_adiabatic;
/// let (_, dsa_dp, dct_dp) = frazil_ratios_adiabatic(35.0_f64, 500.0, 0.01).unwrap();
/// assert!(dsa_dp > 0.0 && dct_dp < 0.0);
/// ```
///
/// # See also
///
/// [`frazil_properties`].
///
/// # Specification
/// Spec `spec/frazil.yaml`. Citations: `McDougall` et al. (2014) (read: none; locator: "missing").
pub fn frazil_ratios_adiabatic<T: Float>(sa: T, p: T, w_ih: T) -> Result<(T, T, T), Error> {
    check_positive("sa", sa)?;
    check_non_negative("p", p)?;
    if !(w_ih >= T::ZERO && w_ih < T::ONE) {
        return Err(invalid("w_ih", "must be at least 0 and below 1"));
    }
    let t = t_freezing(sa, p)?;
    let t_s = t_freezing_dsa(sa, p)?;
    let t_p = t_freezing_dp(sa, p)?;
    let keep = T::ONE - w_ih;
    let eta = -gibbs_unchecked(0, 1, 0, sa, t, p);
    let eta_s = -gibbs_unchecked(1, 1, 0, sa, t, p);
    let eta_t = -gibbs_unchecked(0, 2, 0, sa, t, p);
    let eta_p = -gibbs_unchecked(0, 1, 1, sa, t, p);
    let ice = -gibbs_ice_unchecked(1, 0, t, p);
    let ice_t = -gibbs_ice_unchecked(2, 0, t, p);
    let ice_p = -gibbs_ice_unchecked(1, 1, t, p);
    let per_sa = (ice - eta) * keep / sa + keep * (eta_s + eta_t * t_s) + w_ih * ice_t * t_s;
    let per_p = keep * (eta_p + eta_t * t_p) + w_ih * (ice_p + ice_t * t_p);
    let dsa_dp = -per_p / per_sa;
    let [ct_s, ct_p] = ct_freezing_first_derivatives(sa, p)?;
    let dct_dp = ct_s * dsa_dp + ct_p;
    Ok((value(dsa_dp / dct_dp)?, value(dsa_dp)?, value(dct_dp)?))
}

/// Finds the ice mass fraction from the enthalpy `target` of the mixture.
///
/// `parts(sa)` returns `(h_sw, h_ih, dh_sw/dsa, dh_ih/dsa)` at freezing.
fn solve_ice<T: Float>(
    sa_bulk: T,
    target: T,
    parts: impl Fn(T) -> Result<(T, T, T, T), Error>,
    w0: T,
) -> Result<(T, T), Error> {
    let w = newton(
        |w| {
            let keep = T::ONE - w;
            let sa = sa_bulk / keep;
            let (h, h_ih, h_s, ih_s) = parts(sa)?;
            let slope = h_ih - h + sa * h_s + w * sa / keep * ih_s;
            Ok((keep * h + w * h_ih - target, slope))
        },
        w0,
    )?;
    if !(w >= T::ZERO && w < T::ONE) {
        return Err(Error::NoValue {
            reason: "no ice mass fraction in [0, 1) has this enthalpy",
        });
    }
    Ok((value(sa_bulk / (T::ONE - w))?, w))
}

/// First guess of the ice mass fraction from the enthalpy deficit.
fn guess<T: Float>(deficit: T) -> T {
    (deficit / T::from_f64(3.34e5))
        .min(T::from_f64(0.9))
        .max(T::ZERO)
}

/// Final `(SA, CT, w_ih)` of a mixture of given bulk salinity and enthalpy.
///
/// `sa_bulk` is the salt mass per mass of seawater plus ice (g/kg, above 0), `h_bulk` the
/// enthalpy per mass of the mixture at `p` (J/kg, finite) and `p` the sea pressure (dbar, at
/// least 0). Returns the Absolute Salinity of the liquid (g/kg), its Conservative Temperature
/// (degrees C) and the ice mass fraction. When the seawater alone is not below freezing there
/// is no ice: the result is `(sa_bulk, ct_from_enthalpy(sa_bulk, h_bulk, p), 0)`.
///
/// # Usage
///
/// Use to remove supercooling at constant pressure.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa_bulk"`, `"h_bulk"` or `"p"`;
/// [`Error::NoConvergence`]; [`Error::NoValue`] when no state exists.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::frazil::frazil_properties;
/// let (sa, ct, w) = frazil_properties(35.0_f64, -20_000.0, 0.0).unwrap();
/// assert!(sa > 35.0 && ct < -1.8 && w > 0.0);
/// ```
///
/// # See also
///
/// [`frazil_properties_potential`].
///
/// # Specification
/// Spec `spec/frazil.yaml`. Citations: `McDougall` et al. (2014) (read: none; locator: "missing").
pub fn frazil_properties<T: Float>(sa_bulk: T, h_bulk: T, p: T) -> Result<(T, T, T), Error> {
    check_positive("sa_bulk", sa_bulk)?;
    check_finite("h_bulk", h_bulk)?;
    check_non_negative("p", p)?;
    let h_freezing = enthalpy(sa_bulk, ct_freezing(sa_bulk, p)?, p)?;
    if h_bulk >= h_freezing {
        return Ok((sa_bulk, ct_from_enthalpy(sa_bulk, h_bulk, p)?, T::ZERO));
    }
    let parts = |sa: T| {
        let t = t_freezing(sa, p)?;
        let t_s = t_freezing_dsa(sa, p)?;
        let t_abs = T::from_f64(T0) + t;
        let h = enthalpy(sa, ct_freezing(sa, p)?, p)?;
        let h_s = gibbs_unchecked(1, 0, 0, sa, t, p)
            - t_abs
                * (gibbs_unchecked(1, 1, 0, sa, t, p) + gibbs_unchecked(0, 2, 0, sa, t, p) * t_s);
        let ih_s = -t_abs * gibbs_ice_unchecked(2, 0, t, p) * t_s;
        Ok((h, enthalpy_ice(t, p)?, h_s, ih_s))
    };
    let (sa, w) = solve_ice(sa_bulk, h_bulk, parts, guess(h_freezing - h_bulk))?;
    Ok((sa, ct_freezing(sa, p)?, w))
}

/// Final `(SA, CT, w_ih)` of a mixture of given bulk salinity and potential enthalpy.
///
/// Like [`frazil_properties`], but `h_pot_bulk` (J/kg, finite) is the potential enthalpy per
/// mass of the mixture, referred to 0 dbar: `(1 - w_ih) CP0 CT + w_ih h_pot_ice`. Without ice
/// the result is `(sa_bulk, h_pot_bulk / CP0, 0)`.
///
/// # Usage
///
/// Use after an adiabatic change of pressure, which conserves the potential enthalpy
/// approximately.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa_bulk"`, `"h_pot_bulk"` or `"p"`;
/// [`Error::NoConvergence`]; [`Error::NoValue`] when no state exists.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::frazil::frazil_properties_potential;
/// let (sa, _, w) = frazil_properties_potential(35.0_f64, -20_000.0, 500.0).unwrap();
/// assert!(sa > 35.0 && w > 0.0);
/// ```
///
/// # See also
///
/// [`frazil_properties`].
///
/// # Specification
/// Spec `spec/frazil.yaml`. Citations: `McDougall` et al. (2014) (read: none; locator: "missing").
pub fn frazil_properties_potential<T: Float>(
    sa_bulk: T,
    h_pot_bulk: T,
    p: T,
) -> Result<(T, T, T), Error> {
    check_positive("sa_bulk", sa_bulk)?;
    check_finite("h_pot_bulk", h_pot_bulk)?;
    check_non_negative("p", p)?;
    let cp0 = T::from_f64(CP0);
    let h_freezing = cp0 * ct_freezing(sa_bulk, p)?;
    if h_pot_bulk >= h_freezing {
        return Ok((sa_bulk, value(h_pot_bulk / cp0)?, T::ZERO));
    }
    let parts = |sa: T| {
        let t = t_freezing(sa, p)?;
        let t_s = t_freezing_dsa(sa, p)?;
        let pt0 = pt0_from_t_ice(t, p)?;
        let [ct_s, _] = ct_freezing_first_derivatives(sa, p)?;
        let ih_s = -(T::from_f64(T0) + pt0) * gibbs_ice_unchecked(2, 0, t, p) * t_s;
        Ok((
            cp0 * ct_freezing(sa, p)?,
            pot_enthalpy_ice_freezing(sa, p)?,
            cp0 * ct_s,
            ih_s,
        ))
    };
    let (sa, w) = solve_ice(sa_bulk, h_pot_bulk, parts, guess(h_freezing - h_pot_bulk))?;
    Ok((sa, ct_freezing(sa, p)?, w))
}
