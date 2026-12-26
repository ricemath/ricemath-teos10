//! Tests of the bulk table and `call_batch` (Given / When / Then, in Rust).
//!
//! Scenario names: each test name starts with `given_`, then `when_` and `then_`.

use std::fs;
use std::path::Path;

use ricemath_teos10::Error;
use ricemath_teos10::bulk::{
    BulkError, call_batch, call_batch_f32, function_count, function_id, function_info, status_code,
};

fn plain_f64_0(name: &str, x: &[f64]) -> Option<Result<f64, Error>> {
    Some(match name {
        "chem_potential_water_t" => {
            ricemath_teos10::chemical::chem_potential_water_t::<f64>(x[0], x[1], x[2])
        }
        "chem_potential_relative_t" => {
            ricemath_teos10::chemical::chem_potential_relative_t::<f64>(x[0], x[1], x[2])
        }
        "dilution_coefficient_t" => {
            ricemath_teos10::chemical::dilution_coefficient_t::<f64>(x[0], x[1], x[2])
        }
        "entropy_from_pt" => ricemath_teos10::conservative::entropy_from_pt::<f64>(x[0], x[1]),
        "pt_from_entropy" => ricemath_teos10::conservative::pt_from_entropy::<f64>(x[0], x[1]),
        "entropy_from_ct" => ricemath_teos10::conservative::entropy_from_ct::<f64>(x[0], x[1]),
        "ct_from_entropy" => ricemath_teos10::conservative::ct_from_entropy::<f64>(x[0], x[1]),
        "pot_enthalpy_from_pt" => {
            ricemath_teos10::conservative::pot_enthalpy_from_pt::<f64>(x[0], x[1])
        }
        "ct_from_pt" => ricemath_teos10::conservative::ct_from_pt::<f64>(x[0], x[1]),
        "pt_from_ct" => ricemath_teos10::conservative::pt_from_ct::<f64>(x[0], x[1]),
        "ct_from_t" => ricemath_teos10::conservative::ct_from_t::<f64>(x[0], x[1], x[2]),
        "t_from_ct" => ricemath_teos10::conservative::t_from_ct::<f64>(x[0], x[1], x[2]),
        "ct_from_enthalpy" => {
            ricemath_teos10::conservative::ct_from_enthalpy::<f64>(x[0], x[1], x[2])
        }
        "rho" => ricemath_teos10::ct_props::rho::<f64>(x[0], x[1], x[2]),
        "specvol" => ricemath_teos10::ct_props::specvol::<f64>(x[0], x[1], x[2]),
        "alpha" => ricemath_teos10::ct_props::alpha::<f64>(x[0], x[1], x[2]),
        "beta" => ricemath_teos10::ct_props::beta::<f64>(x[0], x[1], x[2]),
        "sound_speed" => ricemath_teos10::ct_props::sound_speed::<f64>(x[0], x[1], x[2]),
        "sigma0" => ricemath_teos10::ct_props::sigma0::<f64>(x[0], x[1]),
        "sigma1" => ricemath_teos10::ct_props::sigma1::<f64>(x[0], x[1]),
        _ => return None,
    })
}

fn plain_f64_1(name: &str, x: &[f64]) -> Option<Result<f64, Error>> {
    Some(match name {
        "sigma2" => ricemath_teos10::ct_props::sigma2::<f64>(x[0], x[1]),
        "sigma3" => ricemath_teos10::ct_props::sigma3::<f64>(x[0], x[1]),
        "sigma4" => ricemath_teos10::ct_props::sigma4::<f64>(x[0], x[1]),
        "enthalpy" => ricemath_teos10::ct_props::enthalpy::<f64>(x[0], x[1], x[2]),
        "internal_energy" => ricemath_teos10::ct_props::internal_energy::<f64>(x[0], x[1], x[2]),
        "kappa" => ricemath_teos10::ct_props::kappa::<f64>(x[0], x[1], x[2]),
        "alpha_on_beta" => ricemath_teos10::ct_props::alpha_on_beta::<f64>(x[0], x[1], x[2]),
        "specvol_anom_standard" => {
            ricemath_teos10::ct_props::specvol_anom_standard::<f64>(x[0], x[1], x[2])
        }
        "dynamic_enthalpy" => ricemath_teos10::ct_props::dynamic_enthalpy::<f64>(x[0], x[1], x[2]),
        "sa_from_rho" => ricemath_teos10::ct_props::sa_from_rho::<f64>(x[0], x[1], x[2]),
        "ct_maxdensity" => ricemath_teos10::ct_props::ct_maxdensity::<f64>(x[0], x[1]),
        "rho_t" => ricemath_teos10::density::rho_t::<f64>(x[0], x[1], x[2]),
        "specvol_t" => ricemath_teos10::density::specvol_t::<f64>(x[0], x[1], x[2]),
        "alpha_wrt_t" => ricemath_teos10::density::alpha_wrt_t::<f64>(x[0], x[1], x[2]),
        "beta_const_t" => ricemath_teos10::density::beta_const_t::<f64>(x[0], x[1], x[2]),
        "kappa_t" => ricemath_teos10::density::kappa_t::<f64>(x[0], x[1], x[2]),
        "kappa_const_t" => ricemath_teos10::density::kappa_const_t::<f64>(x[0], x[1], x[2]),
        "sound_speed_t" => ricemath_teos10::density::sound_speed_t::<f64>(x[0], x[1], x[2]),
        "entropy_t" => ricemath_teos10::energy::entropy_t::<f64>(x[0], x[1], x[2]),
        "enthalpy_t" => ricemath_teos10::energy::enthalpy_t::<f64>(x[0], x[1], x[2]),
        _ => return None,
    })
}

fn plain_f64_2(name: &str, x: &[f64]) -> Option<Result<f64, Error>> {
    Some(match name {
        "internal_energy_t" => ricemath_teos10::energy::internal_energy_t::<f64>(x[0], x[1], x[2]),
        "cp_t" => ricemath_teos10::energy::cp_t::<f64>(x[0], x[1], x[2]),
        "t_freezing" => ricemath_teos10::freezing::t_freezing::<f64>(x[0], x[1]),
        "ct_freezing" => ricemath_teos10::freezing::ct_freezing::<f64>(x[0], x[1]),
        "t_freezing_dsa" => ricemath_teos10::freezing::t_freezing_dsa::<f64>(x[0], x[1]),
        "t_freezing_dp" => ricemath_teos10::freezing::t_freezing_dp::<f64>(x[0], x[1]),
        "latentheat_melting" => ricemath_teos10::freezing::latentheat_melting::<f64>(x[0], x[1]),
        "sa_freezing_from_t" => ricemath_teos10::freezing::sa_freezing_from_t::<f64>(x[0], x[1]),
        "melting_ice_sa_ct_ratio" => {
            ricemath_teos10::freezing::melting_ice_sa_ct_ratio::<f64>(x[0], x[1], x[2], x[3])
        }
        "melting_ice_equilibrium_sa_ct_ratio" => {
            ricemath_teos10::freezing::melting_ice_equilibrium_sa_ct_ratio::<f64>(x[0], x[1])
        }
        "sa_freezing_from_ct" => ricemath_teos10::freezing::sa_freezing_from_ct::<f64>(x[0], x[1]),
        "pressure_freezing_ct" => {
            ricemath_teos10::freezing::pressure_freezing_ct::<f64>(x[0], x[1])
        }
        "pot_enthalpy_ice_freezing" => {
            ricemath_teos10::freezing::pot_enthalpy_ice_freezing::<f64>(x[0], x[1])
        }
        "t_freezing_air" => ricemath_teos10::freezing_air::t_freezing_air::<f64>(x[0], x[1], x[2]),
        "ct_freezing_air" => {
            ricemath_teos10::freezing_air::ct_freezing_air::<f64>(x[0], x[1], x[2])
        }
        "coriolis" => ricemath_teos10::geostrophy::coriolis::<f64>(x[0]),
        "geostrophic_velocity" => {
            ricemath_teos10::geostrophy::geostrophic_velocity::<f64>(x[0], x[1], x[2], x[3])
        }
        "rho_ice" => ricemath_teos10::ice::rho_ice::<f64>(x[0], x[1]),
        "entropy_ice" => ricemath_teos10::ice::entropy_ice::<f64>(x[0], x[1]),
        "enthalpy_ice" => ricemath_teos10::ice::enthalpy_ice::<f64>(x[0], x[1]),
        _ => return None,
    })
}

fn plain_f64_3(name: &str, x: &[f64]) -> Option<Result<f64, Error>> {
    Some(match name {
        "internal_energy_ice" => ricemath_teos10::ice::internal_energy_ice::<f64>(x[0], x[1]),
        "cp_ice" => ricemath_teos10::ice::cp_ice::<f64>(x[0], x[1]),
        "specvol_ice" => ricemath_teos10::ice::specvol_ice::<f64>(x[0], x[1]),
        "alpha_wrt_t_ice" => ricemath_teos10::ice::alpha_wrt_t_ice::<f64>(x[0], x[1]),
        "kappa_t_ice" => ricemath_teos10::ice::kappa_t_ice::<f64>(x[0], x[1]),
        "pt0_from_t_ice" => ricemath_teos10::ice::pt0_from_t_ice::<f64>(x[0], x[1]),
        "kappa_ice" => ricemath_teos10::ice::kappa_ice::<f64>(x[0], x[1]),
        "sound_speed_ice" => ricemath_teos10::ice::sound_speed_ice::<f64>(x[0], x[1]),
        "adiabatic_lapse_rate_ice" => {
            ricemath_teos10::ice::adiabatic_lapse_rate_ice::<f64>(x[0], x[1])
        }
        "pressure_coefficient_ice" => {
            ricemath_teos10::ice::pressure_coefficient_ice::<f64>(x[0], x[1])
        }
        "helmholtz_energy_ice" => ricemath_teos10::ice::helmholtz_energy_ice::<f64>(x[0], x[1]),
        "chem_potential_water_ice" => {
            ricemath_teos10::ice::chem_potential_water_ice::<f64>(x[0], x[1])
        }
        "pt_from_t_ice" => ricemath_teos10::ice::pt_from_t_ice::<f64>(x[0], x[1], x[2]),
        "t_from_pt0_ice" => ricemath_teos10::ice::t_from_pt0_ice::<f64>(x[0], x[1]),
        "pt_from_t" => ricemath_teos10::potential::pt_from_t::<f64>(x[0], x[1], x[2], x[3]),
        "pt0_from_t" => ricemath_teos10::potential::pt0_from_t::<f64>(x[0], x[1], x[2]),
        "sr_from_sp" => ricemath_teos10::salinity::sr_from_sp::<f64>(x[0]),
        "sp_from_sr" => ricemath_teos10::salinity::sp_from_sr::<f64>(x[0]),
        "sa_from_sp" => ricemath_teos10::salinity::sa_from_sp::<f64>(x[0], x[1]),
        "sp_from_sa" => ricemath_teos10::salinity::sp_from_sa::<f64>(x[0], x[1]),
        _ => return None,
    })
}

fn plain_f64_4(name: &str, x: &[f64]) -> Option<Result<f64, Error>> {
    Some(match name {
        "n_squared" => {
            ricemath_teos10::stability::n_squared::<f64>(x[0], x[1], x[2], x[3], x[4], x[5], x[6])
        }
        "turner_angle" => {
            ricemath_teos10::stability::turner_angle::<f64>(x[0], x[1], x[2], x[3], x[4], x[5])
        }
        "stability_ratio" => {
            ricemath_teos10::stability::stability_ratio::<f64>(x[0], x[1], x[2], x[3], x[4], x[5])
        }
        "grav" => ricemath_teos10::stability::grav::<f64>(x[0], x[1]),
        _ => return None,
    })
}

fn plain_f64(name: &str, x: &[f64]) -> Result<f64, Error> {
    None.or_else(|| plain_f64_0(name, x))
        .or_else(|| plain_f64_1(name, x))
        .or_else(|| plain_f64_2(name, x))
        .or_else(|| plain_f64_3(name, x))
        .or_else(|| plain_f64_4(name, x))
        .unwrap_or_else(|| panic!("function {name} is not in the test"))
}
fn plain_f32_0(name: &str, x: &[f32]) -> Option<Result<f32, Error>> {
    Some(match name {
        "chem_potential_water_t" => {
            ricemath_teos10::chemical::chem_potential_water_t::<f32>(x[0], x[1], x[2])
        }
        "chem_potential_relative_t" => {
            ricemath_teos10::chemical::chem_potential_relative_t::<f32>(x[0], x[1], x[2])
        }
        "dilution_coefficient_t" => {
            ricemath_teos10::chemical::dilution_coefficient_t::<f32>(x[0], x[1], x[2])
        }
        "entropy_from_pt" => ricemath_teos10::conservative::entropy_from_pt::<f32>(x[0], x[1]),
        "pt_from_entropy" => ricemath_teos10::conservative::pt_from_entropy::<f32>(x[0], x[1]),
        "entropy_from_ct" => ricemath_teos10::conservative::entropy_from_ct::<f32>(x[0], x[1]),
        "ct_from_entropy" => ricemath_teos10::conservative::ct_from_entropy::<f32>(x[0], x[1]),
        "pot_enthalpy_from_pt" => {
            ricemath_teos10::conservative::pot_enthalpy_from_pt::<f32>(x[0], x[1])
        }
        "ct_from_pt" => ricemath_teos10::conservative::ct_from_pt::<f32>(x[0], x[1]),
        "pt_from_ct" => ricemath_teos10::conservative::pt_from_ct::<f32>(x[0], x[1]),
        "ct_from_t" => ricemath_teos10::conservative::ct_from_t::<f32>(x[0], x[1], x[2]),
        "t_from_ct" => ricemath_teos10::conservative::t_from_ct::<f32>(x[0], x[1], x[2]),
        "ct_from_enthalpy" => {
            ricemath_teos10::conservative::ct_from_enthalpy::<f32>(x[0], x[1], x[2])
        }
        "rho" => ricemath_teos10::ct_props::rho::<f32>(x[0], x[1], x[2]),
        "specvol" => ricemath_teos10::ct_props::specvol::<f32>(x[0], x[1], x[2]),
        "alpha" => ricemath_teos10::ct_props::alpha::<f32>(x[0], x[1], x[2]),
        "beta" => ricemath_teos10::ct_props::beta::<f32>(x[0], x[1], x[2]),
        "sound_speed" => ricemath_teos10::ct_props::sound_speed::<f32>(x[0], x[1], x[2]),
        "sigma0" => ricemath_teos10::ct_props::sigma0::<f32>(x[0], x[1]),
        "sigma1" => ricemath_teos10::ct_props::sigma1::<f32>(x[0], x[1]),
        _ => return None,
    })
}

fn plain_f32_1(name: &str, x: &[f32]) -> Option<Result<f32, Error>> {
    Some(match name {
        "sigma2" => ricemath_teos10::ct_props::sigma2::<f32>(x[0], x[1]),
        "sigma3" => ricemath_teos10::ct_props::sigma3::<f32>(x[0], x[1]),
        "sigma4" => ricemath_teos10::ct_props::sigma4::<f32>(x[0], x[1]),
        "enthalpy" => ricemath_teos10::ct_props::enthalpy::<f32>(x[0], x[1], x[2]),
        "internal_energy" => ricemath_teos10::ct_props::internal_energy::<f32>(x[0], x[1], x[2]),
        "kappa" => ricemath_teos10::ct_props::kappa::<f32>(x[0], x[1], x[2]),
        "alpha_on_beta" => ricemath_teos10::ct_props::alpha_on_beta::<f32>(x[0], x[1], x[2]),
        "specvol_anom_standard" => {
            ricemath_teos10::ct_props::specvol_anom_standard::<f32>(x[0], x[1], x[2])
        }
        "dynamic_enthalpy" => ricemath_teos10::ct_props::dynamic_enthalpy::<f32>(x[0], x[1], x[2]),
        "sa_from_rho" => ricemath_teos10::ct_props::sa_from_rho::<f32>(x[0], x[1], x[2]),
        "ct_maxdensity" => ricemath_teos10::ct_props::ct_maxdensity::<f32>(x[0], x[1]),
        "rho_t" => ricemath_teos10::density::rho_t::<f32>(x[0], x[1], x[2]),
        "specvol_t" => ricemath_teos10::density::specvol_t::<f32>(x[0], x[1], x[2]),
        "alpha_wrt_t" => ricemath_teos10::density::alpha_wrt_t::<f32>(x[0], x[1], x[2]),
        "beta_const_t" => ricemath_teos10::density::beta_const_t::<f32>(x[0], x[1], x[2]),
        "kappa_t" => ricemath_teos10::density::kappa_t::<f32>(x[0], x[1], x[2]),
        "kappa_const_t" => ricemath_teos10::density::kappa_const_t::<f32>(x[0], x[1], x[2]),
        "sound_speed_t" => ricemath_teos10::density::sound_speed_t::<f32>(x[0], x[1], x[2]),
        "entropy_t" => ricemath_teos10::energy::entropy_t::<f32>(x[0], x[1], x[2]),
        "enthalpy_t" => ricemath_teos10::energy::enthalpy_t::<f32>(x[0], x[1], x[2]),
        _ => return None,
    })
}

fn plain_f32_2(name: &str, x: &[f32]) -> Option<Result<f32, Error>> {
    Some(match name {
        "internal_energy_t" => ricemath_teos10::energy::internal_energy_t::<f32>(x[0], x[1], x[2]),
        "cp_t" => ricemath_teos10::energy::cp_t::<f32>(x[0], x[1], x[2]),
        "t_freezing" => ricemath_teos10::freezing::t_freezing::<f32>(x[0], x[1]),
        "ct_freezing" => ricemath_teos10::freezing::ct_freezing::<f32>(x[0], x[1]),
        "t_freezing_dsa" => ricemath_teos10::freezing::t_freezing_dsa::<f32>(x[0], x[1]),
        "t_freezing_dp" => ricemath_teos10::freezing::t_freezing_dp::<f32>(x[0], x[1]),
        "latentheat_melting" => ricemath_teos10::freezing::latentheat_melting::<f32>(x[0], x[1]),
        "sa_freezing_from_t" => ricemath_teos10::freezing::sa_freezing_from_t::<f32>(x[0], x[1]),
        "melting_ice_sa_ct_ratio" => {
            ricemath_teos10::freezing::melting_ice_sa_ct_ratio::<f32>(x[0], x[1], x[2], x[3])
        }
        "melting_ice_equilibrium_sa_ct_ratio" => {
            ricemath_teos10::freezing::melting_ice_equilibrium_sa_ct_ratio::<f32>(x[0], x[1])
        }
        "sa_freezing_from_ct" => ricemath_teos10::freezing::sa_freezing_from_ct::<f32>(x[0], x[1]),
        "pressure_freezing_ct" => {
            ricemath_teos10::freezing::pressure_freezing_ct::<f32>(x[0], x[1])
        }
        "pot_enthalpy_ice_freezing" => {
            ricemath_teos10::freezing::pot_enthalpy_ice_freezing::<f32>(x[0], x[1])
        }
        "t_freezing_air" => ricemath_teos10::freezing_air::t_freezing_air::<f32>(x[0], x[1], x[2]),
        "ct_freezing_air" => {
            ricemath_teos10::freezing_air::ct_freezing_air::<f32>(x[0], x[1], x[2])
        }
        "coriolis" => ricemath_teos10::geostrophy::coriolis::<f32>(x[0]),
        "geostrophic_velocity" => {
            ricemath_teos10::geostrophy::geostrophic_velocity::<f32>(x[0], x[1], x[2], x[3])
        }
        "rho_ice" => ricemath_teos10::ice::rho_ice::<f32>(x[0], x[1]),
        "entropy_ice" => ricemath_teos10::ice::entropy_ice::<f32>(x[0], x[1]),
        "enthalpy_ice" => ricemath_teos10::ice::enthalpy_ice::<f32>(x[0], x[1]),
        _ => return None,
    })
}

fn plain_f32_3(name: &str, x: &[f32]) -> Option<Result<f32, Error>> {
    Some(match name {
        "internal_energy_ice" => ricemath_teos10::ice::internal_energy_ice::<f32>(x[0], x[1]),
        "cp_ice" => ricemath_teos10::ice::cp_ice::<f32>(x[0], x[1]),
        "specvol_ice" => ricemath_teos10::ice::specvol_ice::<f32>(x[0], x[1]),
        "alpha_wrt_t_ice" => ricemath_teos10::ice::alpha_wrt_t_ice::<f32>(x[0], x[1]),
        "kappa_t_ice" => ricemath_teos10::ice::kappa_t_ice::<f32>(x[0], x[1]),
        "pt0_from_t_ice" => ricemath_teos10::ice::pt0_from_t_ice::<f32>(x[0], x[1]),
        "kappa_ice" => ricemath_teos10::ice::kappa_ice::<f32>(x[0], x[1]),
        "sound_speed_ice" => ricemath_teos10::ice::sound_speed_ice::<f32>(x[0], x[1]),
        "adiabatic_lapse_rate_ice" => {
            ricemath_teos10::ice::adiabatic_lapse_rate_ice::<f32>(x[0], x[1])
        }
        "pressure_coefficient_ice" => {
            ricemath_teos10::ice::pressure_coefficient_ice::<f32>(x[0], x[1])
        }
        "helmholtz_energy_ice" => ricemath_teos10::ice::helmholtz_energy_ice::<f32>(x[0], x[1]),
        "chem_potential_water_ice" => {
            ricemath_teos10::ice::chem_potential_water_ice::<f32>(x[0], x[1])
        }
        "pt_from_t_ice" => ricemath_teos10::ice::pt_from_t_ice::<f32>(x[0], x[1], x[2]),
        "t_from_pt0_ice" => ricemath_teos10::ice::t_from_pt0_ice::<f32>(x[0], x[1]),
        "pt_from_t" => ricemath_teos10::potential::pt_from_t::<f32>(x[0], x[1], x[2], x[3]),
        "pt0_from_t" => ricemath_teos10::potential::pt0_from_t::<f32>(x[0], x[1], x[2]),
        "sr_from_sp" => ricemath_teos10::salinity::sr_from_sp::<f32>(x[0]),
        "sp_from_sr" => ricemath_teos10::salinity::sp_from_sr::<f32>(x[0]),
        "sa_from_sp" => ricemath_teos10::salinity::sa_from_sp::<f32>(x[0], x[1]),
        "sp_from_sa" => ricemath_teos10::salinity::sp_from_sa::<f32>(x[0], x[1]),
        _ => return None,
    })
}

fn plain_f32_4(name: &str, x: &[f32]) -> Option<Result<f32, Error>> {
    Some(match name {
        "n_squared" => {
            ricemath_teos10::stability::n_squared::<f32>(x[0], x[1], x[2], x[3], x[4], x[5], x[6])
        }
        "turner_angle" => {
            ricemath_teos10::stability::turner_angle::<f32>(x[0], x[1], x[2], x[3], x[4], x[5])
        }
        "stability_ratio" => {
            ricemath_teos10::stability::stability_ratio::<f32>(x[0], x[1], x[2], x[3], x[4], x[5])
        }
        "grav" => ricemath_teos10::stability::grav::<f32>(x[0], x[1]),
        _ => return None,
    })
}

fn plain_f32(name: &str, x: &[f32]) -> Result<f32, Error> {
    None.or_else(|| plain_f32_0(name, x))
        .or_else(|| plain_f32_1(name, x))
        .or_else(|| plain_f32_2(name, x))
        .or_else(|| plain_f32_3(name, x))
        .or_else(|| plain_f32_4(name, x))
        .unwrap_or_else(|| panic!("function {name} is not in the test"))
}

const POOL: [f64; 10] = [
    35.0, 34.0, 0.0, 30.5, 10.0, 2.0, 1000.0, -1.0, 1025.0, 4000.0,
];
const POOL32: [f32; 10] = [
    35.0, 34.0, 0.0, 30.5, 10.0, 2.0, 1000.0, -1.0, 1025.0, 4000.0,
];
const ROWS: usize = 23;

fn column(k: usize) -> Vec<f64> {
    (0..ROWS)
        .map(|i| POOL[(i * (k + 1) + 3 * k) % POOL.len()])
        .collect()
}

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

#[test]
fn given_every_function_when_bulk_f64_then_bits_equal_plain_call() {
    let mut ok_rows = 0;
    for id in 0..function_count() {
        let info = function_info(id).unwrap();
        let cols: Vec<Vec<f64>> = (0..info.inputs.len()).map(column).collect();
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut out = vec![1.0; ROWS];
        let mut st = vec![-1; ROWS];
        call_batch(id, &refs, &mut [&mut out], &mut st).unwrap();
        for i in 0..ROWS {
            let x: Vec<f64> = cols.iter().map(|c| c[i]).collect();
            match plain_f64(info.name, &x) {
                Ok(v) => {
                    assert_eq!(out[i].to_bits(), v.to_bits(), "{} row {i}", info.name);
                    assert_eq!(st[i], 0, "{} row {i}", info.name);
                    ok_rows += 1;
                }
                Err(e) => {
                    assert!(out[i].is_nan(), "{} row {i}", info.name);
                    assert_eq!(st[i], status_code(&e));
                    assert_ne!(st[i], 0);
                }
            }
        }
    }
    assert!(ok_rows > 100, "too few good rows: {ok_rows}");
}

#[test]
fn given_every_function_when_bulk_f32_then_bits_equal_plain_call() {
    for id in 0..function_count() {
        let info = function_info(id).unwrap();
        let cols: Vec<Vec<f32>> = (0..info.inputs.len())
            .map(|k| {
                (0..ROWS)
                    .map(|i| POOL32[(i * (k + 1) + 3 * k) % POOL32.len()])
                    .collect()
            })
            .collect();
        let refs: Vec<&[f32]> = cols.iter().map(Vec::as_slice).collect();
        let mut out = vec![1.0_f32; ROWS];
        let mut st = vec![-1; ROWS];
        call_batch_f32(id, &refs, &mut [&mut out], &mut st).unwrap();
        for i in 0..ROWS {
            let x: Vec<f32> = cols.iter().map(|c| c[i]).collect();
            match plain_f32(info.name, &x) {
                Ok(v) => {
                    assert_eq!(out[i].to_bits(), v.to_bits(), "{} row {i}", info.name);
                    assert_eq!(st[i], 0);
                }
                Err(e) => {
                    assert!(out[i].is_nan());
                    assert_eq!(st[i], status_code(&e));
                }
            }
        }
    }
}

#[test]
fn given_a_column_with_one_bad_row_when_bulk_runs_then_only_that_row_fails() {
    let id = function_id("rho").unwrap();
    let sa = [35.0, -1.0, 34.0];
    let (ct, p) = ([10.0], [100.0]);
    let mut out = [0.0; 3];
    let mut st = [9; 3];
    call_batch(id, &[&sa, &ct, &p], &mut [&mut out], &mut st).unwrap();
    assert!(out[1].is_nan());
    assert_eq!(st[1], 1);
    for i in [0, 2] {
        let v = ricemath_teos10::rho(sa[i], 10.0, 100.0).unwrap();
        assert_eq!(out[i].to_bits(), v.to_bits());
        assert_eq!(st[i], 0);
    }
}

#[test]
fn given_an_input_of_length_1_when_bulk_runs_then_it_is_used_for_every_row() {
    let id = function_id("rho").unwrap();
    let sa = [35.0, 34.0, 33.0, 32.0];
    let mut a = [0.0; 4];
    let mut b = [0.0; 4];
    let (mut sa_s, mut st) = ([0; 4], [0; 4]);
    call_batch(id, &[&sa, &[10.0], &[0.0]], &mut [&mut a], &mut sa_s).unwrap();
    call_batch(id, &[&sa, &[10.0; 4], &[0.0; 4]], &mut [&mut b], &mut st).unwrap();
    assert_eq!(a.map(f64::to_bits), b.map(f64::to_bits));
}

#[test]
fn given_a_bad_call_when_bulk_runs_then_error_and_nothing_is_written() {
    let id = function_id("rho").unwrap();
    let one = [35.0];
    let three = [1.0; 3];
    let mut out = [7.0; 3];
    let mut out2 = [7.0; 3];
    let mut st = [99; 3];
    assert_eq!(
        call_batch(function_count(), &[&one], &mut [&mut out], &mut st),
        Err(BulkError::UnknownFunction)
    );
    assert!(matches!(
        call_batch(id, &[&one, &one], &mut [&mut out], &mut st),
        Err(BulkError::InputCount { .. })
    ));
    assert!(matches!(
        call_batch(id, &[&one, &one, &one], &mut [&mut out, &mut out2], &mut st),
        Err(BulkError::OutputCount { .. })
    ));
    let two = [1.0; 2];
    assert!(matches!(
        call_batch(id, &[&two, &one, &three], &mut [&mut out], &mut st),
        Err(BulkError::LengthMismatch { .. })
    ));
    let mut short = [7.0; 2];
    assert!(matches!(
        call_batch(id, &[&three, &one, &one], &mut [&mut short], &mut st),
        Err(BulkError::LengthMismatch { .. })
    ));
    assert_eq!(out, [7.0; 3]);
    assert_eq!(short, [7.0; 2]);
    assert_eq!(st, [99; 3]);
}

/// The names of the public functions in `src` that fit the table: every argument is `T` and the
/// result is `Result<T, Error>`. Wrappers (`_u`, `_propagate`, `_batch`) are not meant.
fn fitting_functions(src: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = src;
    while let Some(pos) = rest.find("\npub fn ") {
        rest = &rest[pos + "\npub fn ".len()..];
        let Some(lt) = rest.find("<T: Float>(") else {
            continue;
        };
        let name = &rest[..lt];
        if name.contains(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            continue;
        }
        let args_start = lt + "<T: Float>(".len();
        let Some(close) = rest[args_start..].find(')') else {
            continue;
        };
        let args = &rest[args_start..args_start + close];
        let after = &rest[args_start + close..];
        let all_t = !args.trim().is_empty()
            && args
                .split(',')
                .map(str::trim)
                .filter(|a| !a.is_empty())
                .all(|a| a.ends_with(": T"));
        let wrapper = ["_u", "_propagate", "_batch"]
            .iter()
            .any(|s| name.ends_with(s));
        if all_t && !wrapper && after.starts_with(") -> Result<T, Error> {") {
            found.push(name.to_string());
        }
    }
    found
}

/// The functions of `found` that are not in the table.
fn not_in_table(found: &[String]) -> Vec<String> {
    found
        .iter()
        .filter(|n| function_id(n).is_none())
        .cloned()
        .collect()
}

#[test]
fn given_a_new_fitting_function_not_in_the_table_when_the_check_runs_then_it_is_named() {
    let src = "\npub fn brand_new<T: Float>(sa: T, p: T) -> Result<T, Error> {\n}\n\
               pub fn rho<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {\n}\n";
    assert_eq!(
        not_in_table(&fitting_functions(src)),
        vec!["brand_new".to_string()]
    );
}

#[test]
fn given_the_sources_when_the_table_check_runs_then_every_fitting_function_is_in_it() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut missing = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "rs") && !path.ends_with("bulk.rs") {
            let text = format!("\n{}", fs::read_to_string(&path).unwrap());
            missing.extend(not_in_table(&fitting_functions(&text)));
        }
    }
    assert!(
        missing.is_empty(),
        "public functions that fit the bulk table but are not in it: {missing:?}"
    );
}

/// A spec text: its function names and its (locator, read) pairs.
fn parse_spec(text: &str) -> (Vec<String>, Vec<(String, String)>) {
    let mut names = Vec::new();
    let mut pairs = Vec::new();
    let mut locator = String::new();
    for line in text.lines() {
        let t = line.trim();
        if let Some(v) = t.strip_prefix("functions:") {
            names = v
                .trim()
                .trim_matches(|c| c == '[' || c == ']')
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        } else if let Some(v) = t.strip_prefix("locator:") {
            locator = v.trim().trim_matches('"').to_string();
        } else if let Some(v) = t.strip_prefix("read:") {
            pairs.push((locator.clone(), v.trim().to_string()));
        }
    }
    (names, pairs)
}

/// The problems of the citations of `functions`, given the specs and the list of gaps.
fn citation_problems(functions: &[String], specs: &[String], gaps: &[String]) -> Vec<String> {
    let parsed: Vec<_> = specs.iter().map(|s| parse_spec(s)).collect();
    let mut problems = Vec::new();
    for pair in parsed.iter().flat_map(|p| p.1.iter()) {
        if pair.0 == "missing" && pair.1 != "none" {
            problems.push(format!(
                "locator missing needs read: none, found {}",
                pair.1
            ));
        }
    }
    for f in functions {
        let cited = parsed.iter().any(|(names, pairs)| {
            names.contains(f)
                && pairs
                    .iter()
                    .any(|(l, r)| l != "missing" && (r == "direct" || r == "via"))
        });
        let listed = gaps.contains(f);
        if !cited && !listed {
            problems.push(format!(
                "{f}: no citation in its spec and not in docs/bulk-citation-gaps.txt"
            ));
        }
        if cited && listed {
            problems.push(format!(
                "{f}: has a citation but is in docs/bulk-citation-gaps.txt"
            ));
        }
    }
    problems
}

fn table_names() -> Vec<String> {
    (0..function_count())
        .map(|i| function_info(i).unwrap().name.to_string())
        .collect()
}

#[test]
fn given_a_function_with_no_citation_when_the_check_runs_then_it_fails_and_names_it() {
    let spec = "functions: [rho]\n  - source: \"x\"\n    locator: \"missing\"\n    read: none\n";
    let p = citation_problems(&["rho".to_string()], &[spec.to_string()], &[]);
    assert_eq!(p.len(), 1);
    assert!(p[0].starts_with("rho:"));
    let p = citation_problems(&["alpha".to_string()], &[], &[]);
    assert!(p[0].starts_with("alpha:"));
}

#[test]
fn given_a_missing_locator_when_the_check_reads_it_then_read_is_none_and_the_list_is_needed() {
    let spec = "functions: [rho]\n    locator: \"missing\"\n    read: none\n";
    let f = ["rho".to_string()];
    assert_ne!(citation_problems(&f, &[spec.to_string()], &[]).len(), 0);
    assert_eq!(citation_problems(&f, &[spec.to_string()], &f).len(), 0);
    let bad = "functions: [rho]\n    locator: \"missing\"\n    read: direct\n";
    assert_ne!(citation_problems(&f, &[bad.to_string()], &f).len(), 0);
}

#[test]
fn given_the_repository_when_the_citation_check_runs_then_every_table_function_is_cited_or_listed()
{
    let mut specs = Vec::new();
    for entry in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("spec")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "yaml") {
            specs.push(fs::read_to_string(path).unwrap());
        }
    }
    specs.push(read("spec/bulk/bulk.yaml"));
    let gaps: Vec<String> = read("docs/bulk-citation-gaps.txt")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(String::from)
        .collect();
    let names = table_names();
    for g in &gaps {
        assert!(names.contains(g), "{g} is on the list but not in the table");
    }
    let problems = citation_problems(&names, &specs, &gaps);
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn given_a_public_bulk_function_when_rustdoc_is_read_then_it_has_a_references_part() {
    let src = read("src/bulk.rs");
    let lines: Vec<&str> = src.lines().collect();
    let mut count = 0;
    for (i, line) in lines.iter().enumerate() {
        if !line.starts_with("pub fn ") {
            continue;
        }
        let mut doc = String::new();
        let mut j = i;
        while j > 0 && (lines[j - 1].starts_with("///") || lines[j - 1].starts_with("#[")) {
            j -= 1;
            doc.push_str(lines[j]);
            doc.push('\n');
        }
        assert!(doc.contains("# References"), "{line}");
        assert!(
            doc.contains("[`crate::"),
            "{line}: no link to a plain function"
        );
        count += 1;
    }
    assert!(count >= 6);
}
