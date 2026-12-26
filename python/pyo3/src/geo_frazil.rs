// Copyright (c) 2026 Kevin J. Rice
//! Geostrophic and frazil functions, f64 and f32; shapes as in the ctypes `_geo_frazil.py`.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use ricemath_teos10::geostrophy;
use ricemath_teos10::{conservative, ct_props, frazil, freezing, stability};

use crate::functions::read;
use crate::to_pyerr;

type Number<T> = T;
type Triple<T> = (T, T, T);
type Pair<T> = (T, T);

/// Returns the two freezing derivatives as a pair, the shape of the ctypes layer.
fn pair_derivatives<T: ricemath_teos10::Float>(
    sa: T,
    p: T,
) -> Result<(T, T), ricemath_teos10::Error> {
    freezing::ct_freezing_first_derivatives(sa, p).map(|[a, b]| (a, b))
}

/// Defines both forms of a function of numbers; `$out` is the result shape.
macro_rules! scalar {
    ($doc:literal, $path:path, $out:ident, $name:ident, $name_f32:ident, [$($a:ident),+]) => {
        scalar!(@one $doc, $path, $out, $name, f64, [$($a),+]);
        scalar!(@one $doc, $path, $out, $name_f32, f32, [$($a),+]);
    };
    (@one $doc:literal, $path:path, $out:ident, $name:ident, $ty:ty, [$($a:ident),+]) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(signature = ($($a),+))]
        fn $name($($a: $ty),+) -> PyResult<$out<$ty>> {
            Python::attach(|py| {
                py.detach(|| $path($($a),+))
                    .map_err(|e| to_pyerr(py, &e, &[$(stringify!($a)),+]))
            })
        }
    };
}

/// Defines both forms of a streamfunction profile function.
macro_rules! strf {
    ($doc:literal, $path:path, $name:ident, $name_f32:ident) => {
        strf!(@one $doc, $path, $name, f64);
        strf!(@one $doc, $path, $name_f32, f32);
    };
    (@one $doc:literal, $path:path, $name:ident, $ty:ty) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(signature = (sa, ct, p, p_ref))]
        fn $name(
            sa: &Bound<'_, PyAny>,
            ct: &Bound<'_, PyAny>,
            p: &Bound<'_, PyAny>,
            p_ref: $ty,
        ) -> PyResult<Vec<$ty>> {
            let py = sa.py();
            let item = |v: &Bound<'_, PyAny>| v.extract::<$ty>();
            let (sa, ct, p) = (read(sa, item)?, read(ct, item)?, read(p, item)?);
            let n = sa.len();
            if ct.len() != n || p.len() != n {
                return Err(PyValueError::new_err("sa, ct and p must have equal lengths"));
            }
            let mut out: Vec<$ty> = vec![0.0; n];
            py.detach(|| $path(&sa, &ct, &p, p_ref, &mut out))
                .map_err(|e| to_pyerr(py, &e, &["sa", "ct", "p", "n", "p_ref", "out"]))?;
            Ok(out)
        }
    };
}

#[rustfmt::skip]
scalar!("Coriolis parameter in 1/s from latitude in degrees.", geostrophy::coriolis, Number, coriolis, coriolis_f32, [lat]);
#[rustfmt::skip]
scalar!("Geostrophic velocity in m/s from two streamfunction values (m^2/s^2), distance in m and latitude.", geostrophy::geostrophic_velocity, Number, geostrophic_velocity, geostrophic_velocity_f32, [strf_a, strf_b, distance, lat]);
#[rustfmt::skip]
strf!("Dynamic height anomaly of each level in m^2/s^2, trapezoidal rule.", geostrophy::geo_strf_dyn_height_trapz, geo_strf_dyn_height_trapz, geo_strf_dyn_height_trapz_f32);
#[rustfmt::skip]
strf!("Montgomery streamfunction of each level in m^2/s^2, trapezoidal rule.", geostrophy::geo_strf_montgomery_trapz, geo_strf_montgomery_trapz, geo_strf_montgomery_trapz_f32);
#[rustfmt::skip]
scalar!("Frazil ratios (dSA/dCT, dSA/dP, dCT/dP); P in Pa.", frazil::frazil_ratios_adiabatic, Triple, frazil_ratios_adiabatic, frazil_ratios_adiabatic_f32, [sa, p, w_ih]);
#[rustfmt::skip]
scalar!("Frazil properties (SA, CT, `w_ih`) from bulk SA and bulk enthalpy.", frazil::frazil_properties, Triple, frazil_properties, frazil_properties_f32, [sa_bulk, h_bulk, p]);
#[rustfmt::skip]
scalar!("Frazil properties (SA, CT, `w_ih`) from bulk SA and bulk potential enthalpy.", frazil::frazil_properties_potential, Triple, frazil_properties_potential, frazil_properties_potential_f32, [sa_bulk, h_pot_bulk, p]);

#[rustfmt::skip]
scalar!("Ratio alpha/beta in g kg^-1 K^-1.", ct_props::alpha_on_beta, Number, alpha_on_beta, alpha_on_beta_f32, [sa, ct, p]);
#[rustfmt::skip]
scalar!("Specific volume anomaly against the standard ocean in m^3/kg.", ct_props::specvol_anom_standard, Number, specvol_anom_standard, specvol_anom_standard_f32, [sa, ct, p]);
#[rustfmt::skip]
scalar!("Dynamic enthalpy in J/kg.", ct_props::dynamic_enthalpy, Number, dynamic_enthalpy, dynamic_enthalpy_f32, [sa, ct, p]);
#[rustfmt::skip]
scalar!("Absolute Salinity in g/kg from density.", ct_props::sa_from_rho, Number, sa_from_rho, sa_from_rho_f32, [rho, ct, p]);
#[rustfmt::skip]
scalar!("Conservative Temperature of maximum density in degrees C.", ct_props::ct_maxdensity, Number, ct_maxdensity, ct_maxdensity_f32, [sa, p]);
#[rustfmt::skip]
scalar!("Derivative of the freezing temperature with Absolute Salinity.", freezing::t_freezing_dsa, Number, t_freezing_dsa, t_freezing_dsa_f32, [sa, p]);
#[rustfmt::skip]
scalar!("Derivative of the freezing temperature with pressure, per Pa.", freezing::t_freezing_dp, Number, t_freezing_dp, t_freezing_dp_f32, [sa, p]);
#[rustfmt::skip]
scalar!("Latent heat of melting in J/kg.", freezing::latentheat_melting, Number, latentheat_melting, latentheat_melting_f32, [sa, p]);
#[rustfmt::skip]
scalar!("Melting ratio of SA to CT in g/kg per K.", freezing::melting_ice_sa_ct_ratio, Number, melting_ice_sa_ct_ratio, melting_ice_sa_ct_ratio_f32, [sa, ct, p, t_ih]);
#[rustfmt::skip]
scalar!("Melting ratio of SA to CT at equilibrium in g/kg per K.", freezing::melting_ice_equilibrium_sa_ct_ratio, Number, melting_ice_equilibrium_sa_ct_ratio, melting_ice_equilibrium_sa_ct_ratio_f32, [sa, p]);
#[rustfmt::skip]
scalar!("Potential enthalpy of ice at the freezing point in J/kg.", freezing::pot_enthalpy_ice_freezing, Number, pot_enthalpy_ice_freezing, pot_enthalpy_ice_freezing_f32, [sa, p]);
#[rustfmt::skip]
scalar!("Turner angle in degrees.", stability::turner_angle, Number, turner_angle, turner_angle_f32, [sa1, ct1, p1, sa2, ct2, p2]);
#[rustfmt::skip]
scalar!("Stability ratio (dimensionless).", stability::stability_ratio, Number, stability_ratio, stability_ratio_f32, [sa1, ct1, p1, sa2, ct2, p2]);
#[rustfmt::skip]
scalar!("Absolute Salinity and Conservative Temperature after ice melts into seawater.", freezing::melting_ice_into_seawater, Pair, melting_ice_into_seawater, melting_ice_into_seawater_f32, [sa, ct, p, w_ih, t_ih]);
#[rustfmt::skip]
scalar!("Derivatives of the freezing Conservative Temperature with SA and p.", pair_derivatives, Pair, ct_freezing_first_derivatives, ct_freezing_first_derivatives_f32, [sa, p]);

/// Returns the two derivatives of Conservative Temperature with SA and potential temperature.
fn ct_derivatives_pt<T: ricemath_teos10::Float>(
    sa: T,
    pt: T,
) -> Result<Pair<T>, ricemath_teos10::Error> {
    conservative::ct_first_derivatives(sa, pt).map(|[a, b]| (a, b))
}

/// Returns the two derivatives of potential temperature with SA and Conservative Temperature.
fn pt_derivatives<T: ricemath_teos10::Float>(
    sa: T,
    ct: T,
) -> Result<Pair<T>, ricemath_teos10::Error> {
    conservative::pt_first_derivatives(sa, ct).map(|[a, b]| (a, b))
}

/// Returns the three derivatives of Conservative Temperature with SA, t and p.
fn ct_derivatives_t<T: ricemath_teos10::Float>(
    sa: T,
    t: T,
    p: T,
) -> Result<Triple<T>, ricemath_teos10::Error> {
    conservative::ct_first_derivatives_wrt_t(sa, t, p).map(|[a, b, c]| (a, b, c))
}

#[rustfmt::skip]
scalar!("Derivatives of Conservative Temperature with SA (K kg/g) and potential temperature.", ct_derivatives_pt, Pair, ct_first_derivatives, ct_first_derivatives_f32, [sa, pt]);
#[rustfmt::skip]
scalar!("Derivatives of potential temperature with SA (K kg/g) and Conservative Temperature.", pt_derivatives, Pair, pt_first_derivatives, pt_first_derivatives_f32, [sa, ct]);
#[rustfmt::skip]
scalar!("Derivatives of Conservative Temperature with SA, in-situ temperature and pressure.", ct_derivatives_t, Triple, ct_first_derivatives_wrt_t, ct_first_derivatives_wrt_t_f32, [sa, t, p]);

/// Adds the functions of this part to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! add {
        ($($f:ident),+) => { $(m.add_function(wrap_pyfunction!($f, m)?)?;)+ };
    }
    add!(
        coriolis,
        coriolis_f32,
        geostrophic_velocity,
        geostrophic_velocity_f32
    );
    add!(geo_strf_dyn_height_trapz, geo_strf_dyn_height_trapz_f32);
    add!(geo_strf_montgomery_trapz, geo_strf_montgomery_trapz_f32);
    add!(frazil_ratios_adiabatic, frazil_ratios_adiabatic_f32);
    add!(frazil_properties, frazil_properties_f32);
    add!(frazil_properties_potential, frazil_properties_potential_f32);
    add!(alpha_on_beta, alpha_on_beta_f32);
    add!(specvol_anom_standard, specvol_anom_standard_f32);
    add!(dynamic_enthalpy, dynamic_enthalpy_f32);
    add!(sa_from_rho, sa_from_rho_f32);
    add!(ct_maxdensity, ct_maxdensity_f32);
    add!(t_freezing_dsa, t_freezing_dsa_f32);
    add!(t_freezing_dp, t_freezing_dp_f32);
    add!(latentheat_melting, latentheat_melting_f32);
    add!(melting_ice_sa_ct_ratio, melting_ice_sa_ct_ratio_f32);
    add!(
        melting_ice_equilibrium_sa_ct_ratio,
        melting_ice_equilibrium_sa_ct_ratio_f32
    );
    add!(pot_enthalpy_ice_freezing, pot_enthalpy_ice_freezing_f32);
    add!(turner_angle, turner_angle_f32);
    add!(stability_ratio, stability_ratio_f32);
    add!(melting_ice_into_seawater, melting_ice_into_seawater_f32);
    add!(ct_first_derivatives, ct_first_derivatives_f32);
    add!(pt_first_derivatives, pt_first_derivatives_f32);
    add!(ct_first_derivatives_wrt_t, ct_first_derivatives_wrt_t_f32);
    add!(
        ct_freezing_first_derivatives,
        ct_freezing_first_derivatives_f32
    );
    Ok(())
}
