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
/// let (_, dsa_dp, _) = frazil_ratios_adiabatic(35.0_f64, 500.0, 0.01).unwrap();
/// assert!(dsa_dp < 0.0);
/// ```
///
/// # See also
///
/// [`frazil_properties`].
///
/// # Specification
/// Spec `spec/frazil.yaml`. Citations: `McDougall` et al. (2014) (read: none; locator: "missing").
///
/// # References
///
/// Method: `docs/methods/frazil.md#frazil_ratios_adiabatic` (kind: algorithm).
///
/// - formula: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
/// Status: the sources are not complete yet (no read source; an iteration or composition whose method was not derived from a read source).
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
///
/// # References
///
/// Method: `docs/methods/frazil.md#frazil_properties` (kind: algorithm).
///
/// - formula: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
/// Status: the sources are not complete yet (no read source; an iteration or composition whose method was not derived from a read source).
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
///
/// # References
///
/// Method: `docs/methods/frazil.md#frazil_properties_potential` (kind: algorithm).
///
/// - formula: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
/// Status: the sources are not complete yet (no read source; an iteration or composition whose method was not derived from a read source).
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

// ---- Uncertain forms (part 6): exact derivatives of the frazil functions. ----

use crate::constants::DBAR_TO_PA;
use crate::ct_props::{D, enthalpy_d, enthalpy_gradient};
use crate::freezing::{ct_of_state, freeze_state, fterms, gi, pot_enthalpy_ice_freezing_gradient};
use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, check_correlation, check_std_devs, corner_p,
    corner_u, propagate_call, std_from_gradient, u_call, upper_near,
};

type Rows = [[f64; 3]; 3];

/// The enthalpy of the liquid at the freezing point with its `[sa, p]` derivatives.
fn freezing_enthalpy(sa: f64, p: f64, pot: bool) -> Result<(f64, [f64; 2]), UncertainError> {
    let s = freeze_state(sa, p, true)?;
    if pot {
        let g = ct_of_state(&s);
        Ok((CP0 * ct_freezing::<f64>(sa, p)?, [CP0 * g[0], CP0 * g[2]]))
    } else {
        let h = enthalpy_d(&s);
        Ok((h.v, [h.d[0], h.d[2]]))
    }
}

/// The margin `h - h_freezing` with the standard deviation of the margin.
fn seam_margin(
    v: [f64; 3],
    u: [f64; 3],
    r: Option<&[[f64; 3]; 3]>,
    pot: bool,
) -> Result<(f64, f64), UncertainError> {
    let (hf, g) = freezing_enthalpy(v[0], v[2], pot)?;
    let sd = std_from_gradient(&[-g[0], 1.0, -g[1]], &u, r);
    Ok((v[1] - hf, sd))
}

fn frazil_gradient(
    v: [f64; 3],
    k: usize,
    u: [f64; 3],
    r: Option<&[[f64; 3]; 3]>,
    pot: bool,
) -> Result<[f64; 3], UncertainError> {
    let (margin, sd) = seam_margin(v, u, r, pot)?;
    // the rows `sa`, `ct`, `w` of the derivatives with respect to `[sa_bulk, h_bulk, p]` of the
    // result with no ice (the liquid side of the regime change) and with ice (the implicit
    // derivative of the enthalpy balance at `(sa, w)`)
    let liquid_rows = |v: [f64; 3]| -> Result<Rows, UncertainError> {
        let [sab, h, p] = v;
        let ct_row = if pot {
            [0.0, 1.0 / CP0, 0.0]
        } else {
            let ct = ct_from_enthalpy::<f64>(sab, h, p)?;
            let g = enthalpy_gradient([sab, ct, p], [true; 3])?;
            [-g[0] / g[1], 1.0 / g[1], -g[2] / g[1]]
        };
        Ok([[1.0, 0.0, 0.0], ct_row, [0.0; 3]])
    };
    let ice_rows = |v: [f64; 3], sa: f64, w: f64| -> Result<Rows, UncertainError> {
        let p = v[2];
        let s = freeze_state(sa, p, true)?;
        let (h_liq, hs, hp) = {
            let (h, g) = freezing_enthalpy(sa, p, pot)?;
            (h, g[0], g[1])
        };
        let (h_ice, his, hip) = if pot {
            let g = pot_enthalpy_ice_freezing_gradient([sa, p], [true; 2], [0.0; 2], None)?;
            (pot_enthalpy_ice_freezing::<f64>(sa, p)?, g[0], g[1])
        } else {
            let t = s.t.v;
            let h = gibbs_ice_unchecked(0, 0, t, p) - (T0 + t) * gibbs_ice_unchecked(1, 0, t, p);
            let ht = -(T0 + t) * gibbs_ice_unchecked(2, 0, t, p);
            let hpp = DBAR_TO_PA
                * (gibbs_ice_unchecked(0, 1, t, p) - (T0 + t) * gibbs_ice_unchecked(1, 1, t, p));
            (h, ht * s.t.d[0], ht * s.t.d[2] + hpp)
        };
        let keep = 1.0 - w;
        let phi_w = -h_liq + h_ice + (keep * hs + w * his) * sa / keep;
        let phi_s = (keep * hs + w * his) / keep;
        let phi_p = keep * hp + w * hip;
        let dw = [-phi_s / phi_w, 1.0 / phi_w, -phi_p / phi_w];
        let mut sa_row = [0.0_f64; 3];
        for (o, d) in sa_row.iter_mut().zip(dw) {
            *o = sa / keep * d;
        }
        sa_row[0] += 1.0 / keep;
        let cg = ct_of_state(&s);
        let mut ct_row = [0.0_f64; 3];
        for (o, d) in ct_row.iter_mut().zip(sa_row) {
            *o = cg[0] * d;
        }
        ct_row[2] += cg[2];
        Ok([sa_row, ct_row, dw])
    };
    let ice = |v: [f64; 3]| -> Result<Rows, UncertainError> {
        let (sa, w) = if margin >= 0.0 {
            (v[0], 0.0)
        } else if pot {
            let o = frazil_properties_potential::<f64>(v[0], v[1], v[2])?;
            (o.0, o.2)
        } else {
            let o = frazil_properties::<f64>(v[0], v[1], v[2])?;
            (o.0, o.2)
        };
        ice_rows(v, sa, w)
    };
    let row = |rows: Rows| rows.get(k).copied().unwrap_or([0.0; 3]);
    if margin.abs() > 2.0 * sd {
        return Ok(if margin >= 0.0 {
            row(liquid_rows(v)?)
        } else {
            row(ice(v)?)
        });
    }
    let (a, b) = (row(liquid_rows(v)?), row(ice(v)?));
    Ok(
        if std_from_gradient(&a, &u, r) >= std_from_gradient(&b, &u, r) {
            a
        } else {
            b
        },
    )
}

/// The gradient `[sa, p, w_ih]` of output `k` of `frazil_ratios_adiabatic`.
fn ratios_gradient(
    v: [f64; 3],
    _need: [bool; 3],
    k: usize,
    _u: [f64; 3],
    _r: Option<&[[f64; 3]; 3]>,
) -> Result<[f64; 3], UncertainError> {
    let [sa, p, w] = v;
    let s = freeze_state(sa, p, true)?;
    let sa_d = D {
        v: sa,
        d: [1.0, 0.0, 0.0],
    };
    let (d, dp) = fterms(&s);
    let ts = sa_d * s.g(2, 0, 0) / d;
    let tp = -dp / d;
    let a = s.big_pt();
    let thermal = s.g(0, 2, 0);
    let saline = s.g_surface_s() - a * s.g(1, 1, 0);
    let ct_s = (saline - a * thermal * ts) / D::k(CP0);
    let ct_p = -a * (s.g(0, 1, 1) + thermal * tp) / D::k(CP0);
    let eta = -s.g(0, 1, 0);
    let (eta_s, eta_t, eta_p) = (-s.g(1, 1, 0), -s.g(0, 2, 0), -s.g(0, 1, 1));
    let (ice, ice_t, ice_p) = (-gi(&s, 1, 0), -gi(&s, 2, 0), -gi(&s, 1, 1));
    let (keep, wd) = (D::k(1.0 - w), D::k(w));
    let per_sa = (ice - eta) * keep / sa_d + keep * (eta_s + eta_t * ts) + wd * ice_t * ts;
    let per_p = keep * (eta_p + eta_t * tp) + wd * (ice_p + ice_t * tp);
    let dsa_dp = -per_p / per_sa;
    let dct_dp = ct_s * dsa_dp + ct_p;
    let ratio = dsa_dp / dct_dp;
    let dper_sa_w = -(ice - eta).v / sa - (eta_s + eta_t * ts).v + (ice_t * ts).v;
    let dper_p_w = -(eta_p + eta_t * tp).v + (ice_p + ice_t * tp).v;
    let ddsa_w = -(dper_p_w * per_sa.v - per_p.v * dper_sa_w) / (per_sa.v * per_sa.v);
    let dct_w = ct_s.v * ddsa_w;
    let dratio_w = (ddsa_w * dct_dp.v - dsa_dp.v * dct_w) / (dct_dp.v * dct_dp.v);
    Ok(match k {
        0 => [ratio.d[0], ratio.d[2], dratio_w],
        1 => [dsa_dp.d[0], dsa_dp.d[2], ddsa_w],
        _ => [dct_dp.d[0], dct_dp.d[2], dct_w],
    })
}

/// Gives [`frazil_ratios_adiabatic`] with a standard deviation for each of its 3 outputs (`ratio`, `dsa_dp`, `dct_dp`), from one [`Measured`] for each of `sa`, `p`, `w_ih`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input whose nominal value +/- 2 `std_dev`
/// leaves its range or reaches a corner. The warning also names `w_ih` when `w_ih` + 2 `std_dev` reaches 1.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`frazil_ratios_adiabatic`]. The result is in kg/kg per Pa, g/kg per Pa and K per Pa.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`frazil_ratios_adiabatic`]; [`UncertainError::Unavailable`] when
/// the slope is infinite, has no single value, or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::frazil::{frazil_ratios_adiabatic, frazil_ratios_adiabatic_u};
/// use ricemath_teos10::uncertain::Measured;
/// let all = frazil_ratios_adiabatic_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(500.0), Measured::new(0.1, 0.01).unwrap()).unwrap();
/// let plain = frazil_ratios_adiabatic(35.0_f64, 500.0, 0.1).unwrap();
/// assert_eq!(all[0].unwrap().value.to_bits(), plain.0.to_bits());
/// assert!(all[1].unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`frazil_ratios_adiabatic_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`frazil_ratios_adiabatic`]: the plain call.
///
/// # References
///
/// Same method and sources as `frazil_ratios_adiabatic` (a u form).
/// Status: the sources are not complete yet (same as frazil_ratios_adiabatic, which is incomplete).
pub fn frazil_ratios_adiabatic_u<T: Float>(
    sa: Measured<T>,
    p: Measured<T>,
    w_ih: Measured<T>,
) -> Result<[Result<Uncertain<T>, UncertainError>; 3], UncertainError> {
    let plain = frazil_ratios_adiabatic(sa.value(), p.value(), w_ih.value())?;
    let vf = [sa.value(), p.value(), w_ih.value()].map(Float::to_f64);
    let uf = [sa.std_dev(), p.std_dev(), w_ih.std_dev()].map(Float::to_f64);
    let rfr: Option<&[[f64; 3]; 3]> = None;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        (
            upper_near(&vf, &uf, [None, None, Some(1.0)], ["sa", "p", "w_ih"]),
            0.0,
        )
    };
    let mut idx = 0_usize;
    Ok([plain.0, plain.1, plain.2].map(|pv| {
        let k = idx;
        idx = idx.wrapping_add(1);
        u_call(
            pv,
            [sa.value(), p.value(), w_ih.value()],
            [sa.std_dev(), p.std_dev(), w_ih.std_dev()],
            [true, true, true],
            ["sa", "p", "w_ih"],
            |v, need| ratios_gradient(v, need, k, uf, rfr),
        )
        .map(|r| corner_u(r, near, step))
    }))
}

/// Gives [`frazil_ratios_adiabatic`] with its gradient for each of its 3 outputs for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite or has no single value gives
/// [`UncertainError::Unavailable`]. The warning also names `w_ih` when `w_ih` + 2 `std_dev` reaches 1.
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
/// use ricemath_teos10::frazil::frazil_ratios_adiabatic_propagate;
/// let r = frazil_ratios_adiabatic_propagate([35.0_f64, 500.0, 0.1], [0.01, 0.0, 0.01], None).unwrap();
/// assert!(r[1].unwrap().output.std_dev > 0.0);
/// assert!(r[1].unwrap().gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`frazil_ratios_adiabatic_u`]: one measured number for each input.
/// - [`frazil_ratios_adiabatic`]: the plain call.
///
/// # References
///
/// Same method and sources as `frazil_ratios_adiabatic` (a propagate form).
/// Status: the sources are not complete yet (same as frazil_ratios_adiabatic, which is incomplete).
pub fn frazil_ratios_adiabatic_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<[Result<Propagated<T, 3>, UncertainError>; 3], UncertainError> {
    let [sa, p, w_ih] = value;
    let plain = frazil_ratios_adiabatic(sa, p, w_ih)?;
    check_std_devs(&std_dev, &["sa", "p", "w_ih"])?;
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let vf = value.map(Float::to_f64);
    let uf = std_dev.map(Float::to_f64);
    let rf = correlation.map(|r| r.map(|row| row.map(Float::to_f64)));
    let rfr = rf.as_ref();
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        (
            upper_near(&vf, &uf, [None, None, Some(1.0)], ["sa", "p", "w_ih"]),
            0.0,
        )
    };
    let mut idx = 0_usize;
    Ok([plain.0, plain.1, plain.2].map(|pv| {
        let k = idx;
        idx = idx.wrapping_add(1);
        propagate_call(
            pv,
            value,
            std_dev,
            correlation,
            [true, true, true],
            ["sa", "p", "w_ih"],
            |v, need| ratios_gradient(v, need, k, uf, rfr),
        )
        .map(|r| corner_p(r, near, step))
    }))
}

/// Gives [`frazil_properties`] with a standard deviation for each of its 3 outputs (`sa`, `ct`, `w_ih`), from one [`Measured`] for each of `sa_bulk`, `h_bulk`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input whose nominal value +/- 2 `std_dev`
/// leaves its range or reaches a corner. At `h_bulk` equal to the freezing enthalpy the regime changes (a corner): all steps are 0 and the warning names `h_bulk`; the larger `std_dev` of the two sides is used.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`frazil_properties`]. The result is in g/kg, degrees C and kg/kg.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`frazil_properties`]; [`UncertainError::Unavailable`] when
/// the slope is infinite, has no single value, or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::frazil::{frazil_properties, frazil_properties_u};
/// use ricemath_teos10::uncertain::Measured;
/// let all = frazil_properties_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::new(-30000.0, 100.0).unwrap(), Measured::exact(0.0)).unwrap();
/// let plain = frazil_properties(35.0_f64, -30000.0, 0.0).unwrap();
/// assert_eq!(all[0].unwrap().value.to_bits(), plain.0.to_bits());
/// assert!(all[1].unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`frazil_properties_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`frazil_properties`]: the plain call.
///
/// # References
///
/// Same method and sources as `frazil_properties` (a u form).
/// Status: the sources are not complete yet (same as frazil_properties, which is incomplete).
pub fn frazil_properties_u<T: Float>(
    sa_bulk: Measured<T>,
    h_bulk: Measured<T>,
    p: Measured<T>,
) -> Result<[Result<Uncertain<T>, UncertainError>; 3], UncertainError> {
    let plain = frazil_properties(sa_bulk.value(), h_bulk.value(), p.value())?;
    let vf = [sa_bulk.value(), h_bulk.value(), p.value()].map(Float::to_f64);
    let uf = [sa_bulk.std_dev(), h_bulk.std_dev(), p.std_dev()].map(Float::to_f64);
    let rfr: Option<&[[f64; 3]; 3]> = None;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        match seam_margin(vf, uf, rfr, false) {
            Ok((m, sd)) if m.abs() <= 2.0 * sd => (Some("h_bulk"), 0.0),
            _ => (None, 0.0),
        }
    };
    let mut idx = 0_usize;
    Ok([plain.0, plain.1, plain.2].map(|pv| {
        let k = idx;
        idx = idx.wrapping_add(1);
        u_call(
            pv,
            [sa_bulk.value(), h_bulk.value(), p.value()],
            [sa_bulk.std_dev(), h_bulk.std_dev(), p.std_dev()],
            [true, false, true],
            ["sa_bulk", "h_bulk", "p"],
            |v, _| frazil_gradient(v, k, uf, rfr, false),
        )
        .map(|r| corner_u(r, near, step))
    }))
}

/// Gives [`frazil_properties`] with its gradient for each of its 3 outputs for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite or has no single value gives
/// [`UncertainError::Unavailable`]. At `h_bulk` equal to the freezing enthalpy the regime changes (a corner): all steps are 0 and the warning names `h_bulk`; the larger `std_dev` of the two sides is used.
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
/// use ricemath_teos10::frazil::frazil_properties_propagate;
/// let r = frazil_properties_propagate([35.0_f64, -30000.0, 0.0], [0.01, 100.0, 0.0], None).unwrap();
/// assert!(r[1].unwrap().output.std_dev > 0.0);
/// assert!(r[1].unwrap().gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`frazil_properties_u`]: one measured number for each input.
/// - [`frazil_properties`]: the plain call.
///
/// # References
///
/// Same method and sources as `frazil_properties` (a propagate form).
/// Status: the sources are not complete yet (same as frazil_properties, which is incomplete).
pub fn frazil_properties_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<[Result<Propagated<T, 3>, UncertainError>; 3], UncertainError> {
    let [sa_bulk, h_bulk, p] = value;
    let plain = frazil_properties(sa_bulk, h_bulk, p)?;
    check_std_devs(&std_dev, &["sa_bulk", "h_bulk", "p"])?;
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let vf = value.map(Float::to_f64);
    let uf = std_dev.map(Float::to_f64);
    let rf = correlation.map(|r| r.map(|row| row.map(Float::to_f64)));
    let rfr = rf.as_ref();
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        match seam_margin(vf, uf, rfr, false) {
            Ok((m, sd)) if m.abs() <= 2.0 * sd => (Some("h_bulk"), 0.0),
            _ => (None, 0.0),
        }
    };
    let mut idx = 0_usize;
    Ok([plain.0, plain.1, plain.2].map(|pv| {
        let k = idx;
        idx = idx.wrapping_add(1);
        propagate_call(
            pv,
            value,
            std_dev,
            correlation,
            [true, false, true],
            ["sa_bulk", "h_bulk", "p"],
            |v, _| frazil_gradient(v, k, uf, rfr, false),
        )
        .map(|r| corner_p(r, near, step))
    }))
}

/// Gives [`frazil_properties_potential`] with a standard deviation for each of its 3 outputs (`sa`, `ct`, `w_ih`), from one [`Measured`] for each of `sa_bulk`, `h_pot_bulk`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input whose nominal value +/- 2 `std_dev`
/// leaves its range or reaches a corner. At `h_pot_bulk` equal to the freezing potential enthalpy the regime changes (a corner): all steps are 0 and the warning names `h_pot_bulk`; the larger `std_dev` of the two sides is used.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`frazil_properties_potential`]. The result is in g/kg, degrees C and kg/kg.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`frazil_properties_potential`]; [`UncertainError::Unavailable`] when
/// the slope is infinite, has no single value, or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::frazil::{frazil_properties_potential, frazil_properties_potential_u};
/// use ricemath_teos10::uncertain::Measured;
/// let all = frazil_properties_potential_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::new(-30000.0, 100.0).unwrap(), Measured::exact(0.0)).unwrap();
/// let plain = frazil_properties_potential(35.0_f64, -30000.0, 0.0).unwrap();
/// assert_eq!(all[0].unwrap().value.to_bits(), plain.0.to_bits());
/// assert!(all[1].unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`frazil_properties_potential_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`frazil_properties_potential`]: the plain call.
///
/// # References
///
/// Same method and sources as `frazil_properties_potential` (a u form).
/// Status: the sources are not complete yet (same as frazil_properties_potential, which is incomplete).
pub fn frazil_properties_potential_u<T: Float>(
    sa_bulk: Measured<T>,
    h_pot_bulk: Measured<T>,
    p: Measured<T>,
) -> Result<[Result<Uncertain<T>, UncertainError>; 3], UncertainError> {
    let plain = frazil_properties_potential(sa_bulk.value(), h_pot_bulk.value(), p.value())?;
    let vf = [sa_bulk.value(), h_pot_bulk.value(), p.value()].map(Float::to_f64);
    let uf = [sa_bulk.std_dev(), h_pot_bulk.std_dev(), p.std_dev()].map(Float::to_f64);
    let rfr: Option<&[[f64; 3]; 3]> = None;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        match seam_margin(vf, uf, rfr, true) {
            Ok((m, sd)) if m.abs() <= 2.0 * sd => (Some("h_pot_bulk"), 0.0),
            _ => (None, 0.0),
        }
    };
    let mut idx = 0_usize;
    Ok([plain.0, plain.1, plain.2].map(|pv| {
        let k = idx;
        idx = idx.wrapping_add(1);
        u_call(
            pv,
            [sa_bulk.value(), h_pot_bulk.value(), p.value()],
            [sa_bulk.std_dev(), h_pot_bulk.std_dev(), p.std_dev()],
            [true, false, true],
            ["sa_bulk", "h_pot_bulk", "p"],
            |v, _| frazil_gradient(v, k, uf, rfr, true),
        )
        .map(|r| corner_u(r, near, step))
    }))
}

/// Gives [`frazil_properties_potential`] with its gradient for each of its 3 outputs for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite or has no single value gives
/// [`UncertainError::Unavailable`]. At `h_pot_bulk` equal to the freezing potential enthalpy the regime changes (a corner): all steps are 0 and the warning names `h_pot_bulk`; the larger `std_dev` of the two sides is used.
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
/// use ricemath_teos10::frazil::frazil_properties_potential_propagate;
/// let r = frazil_properties_potential_propagate([35.0_f64, -30000.0, 0.0], [0.01, 100.0, 0.0], None).unwrap();
/// assert!(r[1].unwrap().output.std_dev > 0.0);
/// assert!(r[1].unwrap().gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`frazil_properties_potential_u`]: one measured number for each input.
/// - [`frazil_properties_potential`]: the plain call.
///
/// # References
///
/// Same method and sources as `frazil_properties_potential` (a propagate form).
/// Status: the sources are not complete yet (same as frazil_properties_potential, which is incomplete).
pub fn frazil_properties_potential_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<[Result<Propagated<T, 3>, UncertainError>; 3], UncertainError> {
    let [sa_bulk, h_pot_bulk, p] = value;
    let plain = frazil_properties_potential(sa_bulk, h_pot_bulk, p)?;
    check_std_devs(&std_dev, &["sa_bulk", "h_pot_bulk", "p"])?;
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let vf = value.map(Float::to_f64);
    let uf = std_dev.map(Float::to_f64);
    let rf = correlation.map(|r| r.map(|row| row.map(Float::to_f64)));
    let rfr = rf.as_ref();
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        match seam_margin(vf, uf, rfr, true) {
            Ok((m, sd)) if m.abs() <= 2.0 * sd => (Some("h_pot_bulk"), 0.0),
            _ => (None, 0.0),
        }
    };
    let mut idx = 0_usize;
    Ok([plain.0, plain.1, plain.2].map(|pv| {
        let k = idx;
        idx = idx.wrapping_add(1);
        propagate_call(
            pv,
            value,
            std_dev,
            correlation,
            [true, false, true],
            ["sa_bulk", "h_pot_bulk", "p"],
            |v, _| frazil_gradient(v, k, uf, rfr, true),
        )
        .map(|r| corner_p(r, near, step))
    }))
}
