//! Replays `tests/data/uncertain_reference.tsv` (mpmath derivatives, 50 digits) against the
//! gradients of the `_propagate` forms of the ice functions. Relative tolerance 1e-9 of the
//! largest derivative of the row (a derivative that is near 0 by cancellation has no relative
//! meaning of its own).

use ricemath_teos10::ice::*;

const ROWS: &str = include_str!("data/uncertain_reference.tsv");

fn grad2(name: &str, v: [f64; 2]) -> [f64; 2] {
    let s = [0.0, 0.0];
    macro_rules! g {
        ($f:ident) => {
            $f(v, s, None).unwrap().gradient
        };
    }
    match name {
        "rho_ice" => g!(rho_ice_propagate),
        "entropy_ice" => g!(entropy_ice_propagate),
        "enthalpy_ice" => g!(enthalpy_ice_propagate),
        "internal_energy_ice" => g!(internal_energy_ice_propagate),
        "cp_ice" => g!(cp_ice_propagate),
        "specvol_ice" => g!(specvol_ice_propagate),
        "alpha_wrt_t_ice" => g!(alpha_wrt_t_ice_propagate),
        "kappa_t_ice" => g!(kappa_t_ice_propagate),
        "kappa_ice" => g!(kappa_ice_propagate),
        "sound_speed_ice" => g!(sound_speed_ice_propagate),
        "adiabatic_lapse_rate_ice" => g!(adiabatic_lapse_rate_ice_propagate),
        "pressure_coefficient_ice" => g!(pressure_coefficient_ice_propagate),
        "helmholtz_energy_ice" => g!(helmholtz_energy_ice_propagate),
        "chem_potential_water_ice" => g!(chem_potential_water_ice_propagate),
        "gibbs_ice_0_0" => gibbs_ice_propagate(0, 0, v, s, None).unwrap().gradient,
        "gibbs_ice_1_0" => gibbs_ice_propagate(1, 0, v, s, None).unwrap().gradient,
        "gibbs_ice_0_1" => gibbs_ice_propagate(0, 1, v, s, None).unwrap().gradient,
        "gibbs_ice_2_0" => gibbs_ice_propagate(2, 0, v, s, None).unwrap().gradient,
        "gibbs_ice_1_1" => gibbs_ice_propagate(1, 1, v, s, None).unwrap().gradient,
        "gibbs_ice_0_2" => gibbs_ice_propagate(0, 2, v, s, None).unwrap().gradient,
        "pt0_from_t_ice" => g!(pt0_from_t_ice_propagate),
        other => panic!("unknown function {other}"),
    }
}

#[test]
fn the_reference_rows_agree_with_the_gradients() {
    let mut count = 0;
    for line in ROWS.lines().skip(2) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0].starts_with("sw:") {
            continue; // seawater rows: see the next test
        }
        let x: Vec<f64> = f[1..].iter().map(|s| s.parse().unwrap()).collect();
        let (t, p, pref) = (x[0], x[1], x[2]);
        let (want, plain) = if f[0] == "pt_from_t_ice" {
            let r = pt_from_t_ice_propagate([t, p, pref], [0.0; 3], None).unwrap();
            (x[4..7].to_vec(), r.gradient.to_vec())
        } else {
            (x[4..6].to_vec(), grad2(f[0], [t, p]).to_vec())
        };
        let scale = want.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
        for (a, b) in plain.iter().zip(&want) {
            assert!((a - b).abs() <= 1e-9 * scale, "{line}: {a} against {b}");
        }
        count += 1;
    }
    assert_eq!(count, 14 * 5 + 6 * 5 + 5 + 10);
}

type Prop = fn(
    [f64; 3],
    [f64; 3],
    Option<&[[f64; 3]; 3]>,
) -> Result<
    ricemath_teos10::uncertain::Propagated<f64, 3>,
    ricemath_teos10::uncertain::UncertainError,
>;

fn seawater(name: &str) -> Prop {
    use ricemath_teos10::{chemical as c, density as d, energy as e};
    match name {
        "rho_t" => d::rho_t_propagate,
        "specvol_t" => d::specvol_t_propagate,
        "alpha_wrt_t" => d::alpha_wrt_t_propagate,
        "beta_const_t" => d::beta_const_t_propagate,
        "kappa_t" => d::kappa_t_propagate,
        "kappa_const_t" => d::kappa_const_t_propagate,
        "sound_speed_t" => d::sound_speed_t_propagate,
        "entropy_t" => e::entropy_t_propagate,
        "enthalpy_t" => e::enthalpy_t_propagate,
        "internal_energy_t" => e::internal_energy_t_propagate,
        "cp_t" => e::cp_t_propagate,
        "chem_potential_water_t" => c::chem_potential_water_t_propagate,
        "chem_potential_relative_t" => c::chem_potential_relative_t_propagate,
        "dilution_coefficient_t" => c::dilution_coefficient_t_propagate,
        other => panic!("unknown function {other}"),
    }
}

#[test]
fn the_seawater_rows_agree_with_the_gradients() {
    // Columns: function, sa, t, p, value, d_sa, d_t, d_p. Relative tolerance 1e-9 of each
    // derivative, plus 1e-11 of the largest derivative of the row for a cancellation near 0.
    let mut count = 0;
    for line in ROWS.lines().skip(2) {
        let f: Vec<&str> = line.split('\t').collect();
        let Some(name) = f[0].strip_prefix("sw:") else {
            continue;
        };
        let x: Vec<f64> = f[1..].iter().map(|s| s.parse().unwrap()).collect();
        let r = seawater(name)([x[0], x[1], x[2]], [0.0; 3], None).unwrap();
        assert!((r.output.value - x[3]).abs() <= 1e-9 * x[3].abs(), "{line}");
        let want = &x[4..7];
        let scale = want.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
        for (a, b) in r.gradient.iter().zip(want) {
            assert!(
                (a - b).abs() <= 1e-9 * b.abs() + 1e-11 * scale,
                "{line}: {a} against {b}"
            );
        }
        count += 1;
    }
    assert_eq!(count, 14 * 5);
}
