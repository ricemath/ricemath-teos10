//! Coverage of the Excel XLL uncertain forms (part 1): each of the 60 functions below has a `_U` row
//! in `excel-xll/src/udf_list_u.h`, and a `_u` form in the C header. The harness
//! `excel-xll/tests/harness.c` replays each row against the C call (bits) and checks invalid input.
//! Other functions with a `_u` form in the header are the work of the next row of this series.

use std::fs;

/// The 60 C names (without `rm_teos10_`) of part 1. The XLL has no exception: no one of them takes a callback.
const PART_1: &[&str] = &[
    "alpha",
    "alpha_on_beta",
    "alpha_wrt_t",
    "beta",
    "beta_const_t",
    "chem_potential_relative_t",
    "chem_potential_water_t",
    "cp_t",
    "ct_freezing",
    "ct_freezing_air",
    "ct_freezing_first_derivatives",
    "ct_from_pt",
    "ct_from_t",
    "ct_maxdensity",
    "dilution_coefficient_t",
    "dynamic_enthalpy",
    "enthalpy",
    "enthalpy_ice",
    "enthalpy_t",
    "entropy_t",
    "frazil_properties",
    "frazil_properties_potential",
    "frazil_ratios_adiabatic",
    "gibbs",
    "gibbs_ice",
    "grav",
    "internal_energy",
    "internal_energy_t",
    "kappa",
    "kappa_const_t",
    "kappa_t",
    "latentheat_melting",
    "melting_ice_equilibrium_sa_ct_ratio",
    "melting_ice_into_seawater",
    "melting_ice_sa_ct_ratio",
    "n_squared",
    "pot_enthalpy_from_pt",
    "pot_enthalpy_ice_freezing",
    "pressure_freezing_ct",
    "pt0_from_t",
    "pt_from_ct",
    "pt_from_t",
    "rho",
    "rho_ice",
    "rho_t",
    "sa_freezing_from_ct",
    "sa_freezing_from_t",
    "sa_from_rho",
    "sa_from_sp",
    "sigma0",
    "sigma1",
    "sound_speed",
    "sound_speed_t",
    "sp_from_sa",
    "sp_from_sr",
    "specvol",
    "specvol_anom_standard",
    "specvol_t",
    "sr_from_sp",
    "stability_ratio",
];

/// Names of `PART_1` that have no `UDFU(name, NAME_U, ...)` row in `list`.
fn missing_rows(list: &str) -> Vec<String> {
    PART_1
        .iter()
        .filter(|n| {
            let row = format!("UDFU({n}, {}_U, ", n.to_uppercase());
            !list.lines().any(|l| l.starts_with(&row))
        })
        .map(|n| (*n).to_string())
        .collect()
}

#[test]
fn part_1_has_60_names() {
    assert_eq!(PART_1.len(), 60);
}

#[test]
fn every_part_1_function_has_an_xll_row() {
    let list = fs::read_to_string("excel-xll/src/udf_list_u.h").expect("udf_list_u.h");
    assert_eq!(missing_rows(&list), Vec::<String>::new());
}

#[test]
fn every_part_1_function_has_a_c_form() {
    let header = fs::read_to_string("capi/include/ricemath_teos10_measured.h").expect("header");
    for n in PART_1 {
        assert!(
            header.contains(&format!("rm_teos10_{n}_u(")),
            "no C form for {n}"
        );
    }
}

#[test]
fn a_copy_without_a_function_fails_and_names_it() {
    let list = fs::read_to_string("excel-xll/src/udf_list_u.h").expect("udf_list_u.h");
    let copy: Vec<&str> = list
        .lines()
        .filter(|l| !l.starts_with("UDFU(rho_t, "))
        .collect();
    let copy = copy.join("\n");
    assert_eq!(missing_rows(&copy), vec!["rho_t".to_string()]);
}

#[test]
fn the_harness_registers_each_row_and_counts_them() {
    let harness = fs::read_to_string("excel-xll/tests/harness.c").expect("harness.c");
    assert!(
        harness.contains("179 registered UDFs"),
        "harness count of registrations"
    );
    assert!(
        harness.contains("test_uncertain(module)"),
        "harness runs the _U tests"
    );
}
