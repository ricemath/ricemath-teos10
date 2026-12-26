// Copyright (c) 2026 Kevin J. Rice
//! The public functions of the ctypes package `pyrmathteos10`, in f64 and f32 forms.
//!
//! Each function has the name, the parameter names and the order of its ctypes twin. The core
//! math runs with the GIL released (`Python::detach`); it calls no Python code. Slice inputs are
//! read through the buffer protocol when the item type matches, else item by item, as ctypes does.

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyInt, PyTuple};

use crate::{MODULE, to_pyerr};

/// The C argument names of the profile functions; a profile shorter than two bottles names one.
const PROFILE_INPUTS: [&str; 7] = ["sa", "ct", "p", "n", "grav", "n2", "p_mid"];

/// Returns a derivative order as the ctypes layer checks it: an `int` (not `bool`) in `u32`.
fn order(name: &str, value: &Bound<'_, PyAny>) -> PyResult<u32> {
    let is_int = value.is_instance_of::<PyInt>() && !value.is_instance_of::<PyBool>();
    match is_int.then(|| value.extract::<u32>().ok()).flatten() {
        Some(n) => Ok(n),
        None => Err(PyValueError::new_err(format!(
            "{name} must be an int from 0 to {}, got {}",
            u32::MAX,
            value.repr()?
        ))),
    }
}

/// The core functions by bare name: the crate root, plus functions that live only in a module.
mod api {
    pub(super) use ricemath_teos10::conservative::{
        ct_from_enthalpy, ct_from_entropy, entropy_from_ct, entropy_from_pt, pt_from_entropy,
    };
    pub(super) use ricemath_teos10::ct_props::{sigma1, sigma2, sigma3, sigma4};
    pub(super) use ricemath_teos10::ice::{
        adiabatic_lapse_rate_ice, alpha_wrt_t_ice, chem_potential_water_ice, cp_ice, enthalpy_ice,
        entropy_ice, helmholtz_energy_ice, internal_energy_ice, kappa_ice, kappa_t_ice,
        pressure_coefficient_ice, pt_from_t_ice, pt0_from_t_ice, sound_speed_ice, specvol_ice,
        t_from_pt0_ice,
    };
    pub(super) use ricemath_teos10::*;
}

/// Defines one Python function for each form, f64 and f32, of a scalar core function.
macro_rules! scalar {
    ($doc:literal, $name:ident, $name_f32:ident, [$($o:ident),*], [$($a:ident),+]) => {
        scalar!(@one $doc, $name, $name, f64, [$($o),*], [$($a),+]);
        scalar!(@one $doc, $name, $name_f32, f32, [$($o),*], [$($a),+]);
    };
    (@one $doc:literal, $core:ident, $name:ident, $ty:ty, [$($o:ident),*], [$($a:ident),+]) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(signature = ($($o,)* $($a),+))]
        fn $name($($o: &Bound<'_, PyAny>,)* $($a: $ty),+) -> PyResult<$ty> {
            Python::attach(|py| {
                $(let $o = order(stringify!($o), $o)?;)*
                py.detach(|| api::$core::<$ty>($($o,)* $($a),+))
                    .map_err(|e| to_pyerr(py, &e, &[$(stringify!($o),)* $(stringify!($a)),+]))
            })
        }
    };
}

/// Defines every scalar function and `register_scalars`, which adds them to the module.
macro_rules! scalars {
    ($($doc:literal $name:ident $name_f32:ident [$($o:ident),*] [$($a:ident),+];)+) => {
        $(scalar!($doc, $name, $name_f32, [$($o),*], [$($a),+]);)+

        /// Adds the scalar functions, f64 and f32 forms, to the module.
        fn register_scalars(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                m.add_function(wrap_pyfunction!($name, m)?)?;
                m.add_function(wrap_pyfunction!($name_f32, m)?)?;
            )+
            Ok(())
        }
    };
}

scalars! {
    // salinity
    "Reference Salinity in g/kg from Practical Salinity." sr_from_sp sr_from_sp_f32 [] [sp];
    "Practical Salinity (dimensionless) from Reference Salinity." sp_from_sr sp_from_sr_f32 [] [sr];
    "Absolute Salinity in g/kg with a caller-given anomaly." sa_from_sp sa_from_sp_f32 [] [sp, delta_sa];
    "Practical Salinity (dimensionless) with a caller-given anomaly." sp_from_sa sp_from_sa_f32 [] [sa, delta_sa];
    // potential
    "Potential temperature in degrees C at a reference pressure in dbar." pt_from_t pt_from_t_f32 [] [sa, t, p, p_ref];
    "Potential temperature in degrees C at zero sea pressure." pt0_from_t pt0_from_t_f32 [] [sa, t, p];
    // density
    "In-situ density in kg/m^3." rho_t rho_t_f32 [] [sa, t, p];
    "Specific volume in m^3/kg." specvol_t specvol_t_f32 [] [sa, t, p];
    "Thermal expansion coefficient in 1/K." alpha_wrt_t alpha_wrt_t_f32 [] [sa, t, p];
    "Haline contraction coefficient in kg/g." beta_const_t beta_const_t_f32 [] [sa, t, p];
    "Isentropic compressibility in 1/Pa." kappa_t kappa_t_f32 [] [sa, t, p];
    "Isothermal compressibility in 1/Pa." kappa_const_t kappa_const_t_f32 [] [sa, t, p];
    "Sound speed in m/s." sound_speed_t sound_speed_t_f32 [] [sa, t, p];
    // gibbs
    "Gibbs energy in J/kg, derivatives per g/kg, K and Pa." gibbs gibbs_f32 [ns, nt, np] [sa, t, p];
    // conservative
    "Potential enthalpy in J/kg from potential temperature." pot_enthalpy_from_pt pot_enthalpy_from_pt_f32 [] [sa, pt];
    "Conservative Temperature in degrees C from potential temperature." ct_from_pt ct_from_pt_f32 [] [sa, pt];
    "Potential temperature in degrees C from Conservative Temperature." pt_from_ct pt_from_ct_f32 [] [sa, ct];
    "Conservative Temperature in degrees C from in-situ temperature." ct_from_t ct_from_t_f32 [] [sa, t, p];
    "In-situ temperature in degrees C from Conservative Temperature." t_from_ct t_from_ct_f32 [] [sa, ct, p];
    // ct_props
    "Density from Conservative Temperature in kg/m^3." rho rho_f32 [] [sa, ct, p];
    "Specific volume from Conservative Temperature in m^3/kg." specvol specvol_f32 [] [sa, ct, p];
    "Thermal expansion with respect to Conservative Temperature in 1/K." alpha alpha_f32 [] [sa, ct, p];
    "Haline contraction at fixed Conservative Temperature in kg/g." beta beta_f32 [] [sa, ct, p];
    "Sound speed from Conservative Temperature in m/s." sound_speed sound_speed_f32 [] [sa, ct, p];
    "Potential density anomaly at zero sea pressure in kg/m^3." sigma0 sigma0_f32 [] [sa, ct];
    // energy
    "Specific entropy in J/(kg K)." entropy_t entropy_t_f32 [] [sa, t, p];
    "Specific enthalpy in J/kg." enthalpy_t enthalpy_t_f32 [] [sa, t, p];
    "Specific internal energy in J/kg." internal_energy_t internal_energy_t_f32 [] [sa, t, p];
    "Isobaric heat capacity in J/(kg K)." cp_t cp_t_f32 [] [sa, t, p];
    // chemical
    "Chemical potential of water in J/g." chem_potential_water_t chem_potential_water_t_f32 [] [sa, t, p];
    "Relative chemical potential in J/g." chem_potential_relative_t chem_potential_relative_t_f32 [] [sa, t, p];
    "Dilution coefficient in J/g." dilution_coefficient_t dilution_coefficient_t_f32 [] [sa, t, p];
    // freezing
    "In-situ freezing temperature with air saturation, degrees C; linear approximation." t_freezing_air t_freezing_air_f32 [] [sa, p, saturation_fraction];
    "Conservative freezing temperature with air saturation, degrees C; linear approximation." ct_freezing_air ct_freezing_air_f32 [] [sa, p, saturation_fraction];
    "Air-free freezing temperature in degrees C." t_freezing t_freezing_f32 [] [sa, p];
    "Conservative Temperature at air-free freezing in degrees C." ct_freezing ct_freezing_f32 [] [sa, p];
    // ice
    "Ice density in kg/m^3." rho_ice rho_ice_f32 [] [t, p];
    "Ice Gibbs energy in J/kg, derivatives per K and Pa." gibbs_ice gibbs_ice_f32 [nt, np] [t, p];
    // added: ice, sigma, entropy
    "Ice specific enthalpy in J/kg." enthalpy_ice enthalpy_ice_f32 [] [t, p];
    "Ice specific entropy in J/(kg K)." entropy_ice entropy_ice_f32 [] [t, p];
    "Ice specific internal energy in J/kg." internal_energy_ice internal_energy_ice_f32 [] [t, p];
    "Ice isobaric heat capacity in J/(kg K)." cp_ice cp_ice_f32 [] [t, p];
    "Ice specific volume in m^3/kg." specvol_ice specvol_ice_f32 [] [t, p];
    "Ice thermal expansion coefficient in 1/K." alpha_wrt_t_ice alpha_wrt_t_ice_f32 [] [t, p];
    "Ice isothermal compressibility in 1/Pa." kappa_t_ice kappa_t_ice_f32 [] [t, p];
    "Potential temperature of ice at zero sea pressure in degrees C." pt0_from_t_ice pt0_from_t_ice_f32 [] [t, p];
    "Ice isentropic compressibility in 1/Pa." kappa_ice kappa_ice_f32 [] [t, p];
    "Sound speed in ice in m/s." sound_speed_ice sound_speed_ice_f32 [] [t, p];
    "Adiabatic lapse rate of ice in K/Pa." adiabatic_lapse_rate_ice adiabatic_lapse_rate_ice_f32 [] [t, p];
    "Pressure coefficient of ice in Pa/K." pressure_coefficient_ice pressure_coefficient_ice_f32 [] [t, p];
    "Ice Helmholtz energy in J/kg." helmholtz_energy_ice helmholtz_energy_ice_f32 [] [t, p];
    "Chemical potential of water in ice in J/kg." chem_potential_water_ice chem_potential_water_ice_f32 [] [t, p];
    "Potential temperature of ice in degrees C at a reference pressure in dbar." pt_from_t_ice pt_from_t_ice_f32 [] [t, p, p_ref];
    "In-situ temperature of ice in degrees C from potential temperature at zero sea pressure." t_from_pt0_ice t_from_pt0_ice_f32 [] [pt0, p];
    "Potential density anomaly at 1000 dbar in kg/m^3." sigma1 sigma1_f32 [] [sa, ct];
    "Potential density anomaly at 2000 dbar in kg/m^3." sigma2 sigma2_f32 [] [sa, ct];
    "Potential density anomaly at 3000 dbar in kg/m^3." sigma3 sigma3_f32 [] [sa, ct];
    "Potential density anomaly at 4000 dbar in kg/m^3." sigma4 sigma4_f32 [] [sa, ct];
    "Specific entropy in J/(kg K) from potential temperature." entropy_from_pt entropy_from_pt_f32 [] [sa, pt];
    "Specific entropy in J/(kg K) from Conservative Temperature." entropy_from_ct entropy_from_ct_f32 [] [sa, ct];
    "Potential temperature in degrees C from specific entropy." pt_from_entropy pt_from_entropy_f32 [] [sa, entropy];
    "Conservative Temperature in degrees C from specific entropy." ct_from_entropy ct_from_entropy_f32 [] [sa, entropy];
    "Conservative Temperature in degrees C from specific enthalpy in J/kg and pressure in dbar." ct_from_enthalpy ct_from_enthalpy_f32 [] [sa, h, p];
    // stability
    "Buoyancy frequency squared of two bottles in 1/s^2." n_squared n_squared_f32 [] [sa1, ct1, p1, sa2, ct2, p2, grav];
}

/// Returns the values of a slice input: through the buffer protocol when its item type is `T`,
/// else item by item (as the ctypes layer converts a sequence).
pub(crate) fn read<T: Element>(
    values: &Bound<'_, PyAny>,
    item: fn(&Bound<'_, PyAny>) -> PyResult<T>,
) -> PyResult<Vec<T>> {
    if let Ok(buffer) = PyBuffer::<T>::get(values) {
        return buffer.to_vec(values.py());
    }
    values.try_iter()?.map(|v| item(&v?)).collect()
}

/// Defines one form of the profile function `n_squared_profile`.
macro_rules! profile {
    ($doc:literal, $name:ident, $ty:ty) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(signature = (sa, ct, p, grav))]
        fn $name<'py>(
            sa: &Bound<'py, PyAny>,
            ct: &Bound<'py, PyAny>,
            p: &Bound<'py, PyAny>,
            grav: $ty,
        ) -> PyResult<Bound<'py, PyAny>> {
            let py = sa.py();
            let item = |v: &Bound<'_, PyAny>| v.extract::<$ty>();
            let (sa, ct, p) = (read(sa, item)?, read(ct, item)?, read(p, item)?);
            let n = sa.len();
            if ct.len() != n || p.len() != n {
                return Err(PyValueError::new_err(
                    "sa, ct and p must have equal lengths",
                ));
            }
            let mut n2: Vec<$ty> = vec![0.0; n.saturating_sub(1)];
            let mut p_mid: Vec<$ty> = vec![0.0; n.saturating_sub(1)];
            py.detach(|| {
                ricemath_teos10::n_squared_profile(&sa, &ct, &p, grav, &mut n2, &mut p_mid)
            })
            .map_err(|e| to_pyerr(py, &e, if n < 2 { &PROFILE_INPUTS } else { &[] }))?;
            let class = py.import(MODULE)?.getattr("Profile")?;
            class.call1((PyTuple::new(py, n2)?, PyTuple::new(py, p_mid)?))
        }
    };
}

profile!(
    "Return adjacent-bottle N^2 (1/s^2) and midpoint pressures (dbar) in f64.",
    n_squared_profile,
    f64
);
profile!(
    "Return adjacent-bottle N^2 (1/s^2) and midpoint pressures (dbar) in f32.",
    n_squared_profile_f32,
    f32
);

/// Adds every public function of the ctypes package to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    register_scalars(m)?;
    crate::geo_frazil::register(m)?;
    m.add_function(wrap_pyfunction!(n_squared_profile, m)?)?;
    m.add_function(wrap_pyfunction!(n_squared_profile_f32, m)?)
}
