// Copyright (c) 2026 Kevin J. Rice
//! The geostrophic, dynamic height and frazil functions, f64 and f32 forms.
//!
//! Names, parameter names and result shapes are those of the ctypes twin `_geo_frazil.py`.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use ricemath_teos10::frazil;
use ricemath_teos10::geostrophy;

use crate::functions::read;
use crate::to_pyerr;

/// Defines both forms of a function that returns one number.
macro_rules! scalar {
    ($doc:literal, $path:path, $name:ident, $name_f32:ident, [$($a:ident),+]) => {
        scalar!(@one $doc, $path, $name, f64, [$($a),+]);
        scalar!(@one $doc, $path, $name_f32, f32, [$($a),+]);
    };
    (@one $doc:literal, $path:path, $name:ident, $ty:ty, [$($a:ident),+]) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(signature = ($($a),+))]
        fn $name($($a: $ty),+) -> PyResult<$ty> {
            Python::attach(|py| {
                py.detach(|| $path($($a),+))
                    .map_err(|e| to_pyerr(py, &e, &[$(stringify!($a)),+]))
            })
        }
    };
}

/// Defines both forms of a function that returns a triple.
macro_rules! triple {
    ($doc:literal, $path:path, $name:ident, $name_f32:ident, [$($a:ident),+]) => {
        triple!(@one $doc, $path, $name, f64, [$($a),+]);
        triple!(@one $doc, $path, $name_f32, f32, [$($a),+]);
    };
    (@one $doc:literal, $path:path, $name:ident, $ty:ty, [$($a:ident),+]) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(signature = ($($a),+))]
        fn $name($($a: $ty),+) -> PyResult<($ty, $ty, $ty)> {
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
scalar!("Coriolis parameter in 1/s from latitude in degrees.", geostrophy::coriolis, coriolis, coriolis_f32, [lat]);
#[rustfmt::skip]
scalar!("Geostrophic velocity in m/s from two streamfunction values (m^2/s^2), distance in m and latitude.", geostrophy::geostrophic_velocity, geostrophic_velocity, geostrophic_velocity_f32, [strf_a, strf_b, distance, lat]);
#[rustfmt::skip]
strf!("Dynamic height anomaly of each level in m^2/s^2, trapezoidal rule.", geostrophy::geo_strf_dyn_height_trapz, geo_strf_dyn_height_trapz, geo_strf_dyn_height_trapz_f32);
#[rustfmt::skip]
strf!("Montgomery streamfunction of each level in m^2/s^2, trapezoidal rule.", geostrophy::geo_strf_montgomery_trapz, geo_strf_montgomery_trapz, geo_strf_montgomery_trapz_f32);
#[rustfmt::skip]
triple!("Frazil ratios (dSA/dCT, dSA/dP, dCT/dP); P in Pa.", frazil::frazil_ratios_adiabatic, frazil_ratios_adiabatic, frazil_ratios_adiabatic_f32, [sa, p, w_ih]);
#[rustfmt::skip]
triple!("Frazil properties (SA, CT, `w_ih`) from bulk SA and bulk enthalpy.", frazil::frazil_properties, frazil_properties, frazil_properties_f32, [sa_bulk, h_bulk, p]);
#[rustfmt::skip]
triple!("Frazil properties (SA, CT, `w_ih`) from bulk SA and bulk potential enthalpy.", frazil::frazil_properties_potential, frazil_properties_potential, frazil_properties_potential_f32, [sa_bulk, h_pot_bulk, p]);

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
    Ok(())
}
