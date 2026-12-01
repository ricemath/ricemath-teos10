//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! tolerance factors and scales have their floor, error rows have no value, and the hard cases
//! of `PLAN.md` have rows. This file reads the files itself (it does not use `tests/common/`).

use std::fs;
use std::path::PathBuf;

const PLAN: [&str; 37] = [
    "alpha",
    "alpha_wrt_t",
    "beta",
    "beta_const_t",
    "chem_potential_relative_t",
    "chem_potential_water_t",
    "cp_t",
    "ct_freezing",
    "ct_from_pt",
    "ct_from_t",
    "dilution_coefficient_t",
    "enthalpy_t",
    "entropy_t",
    "gibbs",
    "gibbs_ice",
    "internal_energy_t",
    "kappa_const_t",
    "kappa_t",
    "n_squared",
    "pot_enthalpy_from_pt",
    "pt0_from_t",
    "pt_from_ct",
    "pt_from_t",
    "rho",
    "rho_ice",
    "rho_t",
    "sa_from_sp",
    "sigma0",
    "sound_speed",
    "sound_speed_t",
    "sp_from_sa",
    "sp_from_sr",
    "specvol",
    "specvol_t",
    "sr_from_sp",
    "t_freezing",
    "t_from_ct",
];

/// The data rows of a fixture file as fields, and the index of each column.
fn read(name: &str) -> (Vec<Vec<String>>, impl Fn(&str) -> usize) {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path).unwrap();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<String> = lines
        .next()
        .unwrap()
        .split('\t')
        .map(str::to_string)
        .collect();
    let rows = lines
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect();
    let col = move |c: &str| columns.iter().position(|x| x == c).unwrap();
    (rows, col)
}

fn num(field: &str) -> f64 {
    field.parse().unwrap()
}

#[test]
fn both_files_hold_the_plan() {
    for name in ["values.tsv", "values_f32.tsv"] {
        let (rows, col) = read(name);
        let f = col("function");
        let mut names: Vec<&str> = rows.iter().map(|r| r[f].as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names, PLAN, "{name}");
    }
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for name in ["values.tsv", "values_f32.tsv"] {
        let (rows, col) = read(name);
        let (e, o, s, k) = (col("error"), col("o"), col("scale"), col("k"));
        for r in &rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 16.0, "{name}: {r:?}");
                assert!(num(&r[s]) >= num(&r[o]).abs(), "{name}: {r:?}");
            } else {
                assert!(r[o] == "-" && r[k] == "-" && r[s] == "-", "{name}: {r:?}");
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{name}: {r:?}"
                );
            }
        }
    }
}

/// The hard cases of `PLAN.md` have value rows in both files: the reference state (where `g`,
/// the entropy and the enthalpy are near 0 and cancel), a very small salinity with the SA
/// derivatives of `x^2 ln x`, the deepest pressure, a cold and a warm extended state, and a
/// potential temperature from the deepest pressure, and the freezing of pure water at the
/// deepest pressure.
#[test]
fn the_hard_cases_have_rows() {
    for name in ["values.tsv", "values_f32.tsv"] {
        let (rows, col) = read(name);
        let (f, v, a1, a2, a3, o) = (
            col("function"),
            col("variant"),
            col("a1"),
            col("a2"),
            col("a3"),
            col("o"),
        );
        let near = |field: &str, want: f64| {
            field != "-" && (num(field) - want).abs() <= 1e-6 * want.abs().max(1e-9)
        };
        let has = |function: &str, variant: &str, x: [f64; 3]| {
            rows.iter().any(|r| {
                r[f] == function
                    && r[v] == variant
                    && r[o] != "-"
                    && near(&r[a1], x[0])
                    && near(&r[a2], x[1])
                    && near(&r[a3], x[2])
            })
        };
        assert!(has("gibbs", "0,0,0", [35.165_04, 0.0, 0.0]), "{name}");
        assert!(has("entropy_t", "-", [35.165_04, 0.0, 0.0]), "{name}");
        assert!(has("enthalpy_t", "-", [35.165_04, 0.0, 0.0]), "{name}");
        for variant in ["1,0,0", "2,0,0", "1,1,0", "1,0,1"] {
            assert!(has("gibbs", variant, [1e-6, 10.0, 0.0]), "{name} {variant}");
        }
        assert!(has("gibbs", "0,0,2", [42.0, -2.0, 10000.0]), "{name}");
        assert!(has("gibbs", "0,0,0", [120.0, 25.0, 0.0]), "{name}");
        assert!(has("sound_speed_t", "-", [50.0, 70.0, 0.0]), "{name}");
        assert!(has("pt0_from_t", "-", [42.0, 40.0, 10000.0]), "{name}");
        let pure_water_freezes = rows.iter().any(|r| {
            r[f] == "t_freezing" && r[o] != "-" && r[a1] == "0.0" && near(&r[a2], 10000.0)
        });
        assert!(pure_water_freezes, "{name}");
    }
}
