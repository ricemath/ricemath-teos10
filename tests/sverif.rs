//! SVERIF-2: fresh oracle points and the edge, property and error checks of docs/sverif/dod.md.
//!
//! The points of `tests/sverif/generated/fresh_points.tsv` come from `tools/sverif/fresh_points.py`
//! (route O, mpmath). Each row has `scale` and `k`: the bound is `k * eps * scale` of the type
//! under test, as in `tests/common/mod.rs` (that module keeps its helpers private, so the
//! few lines of the reader are repeated here). Ignored tests name a finding of
//! docs/sverif/report.md.

use ricemath_teos10::density::{
    alpha_wrt_t, beta_const_t, kappa_const_t, kappa_t, rho_t, sound_speed_t, specvol_t,
};
use ricemath_teos10::{
    Error, Float, alpha, beta, chem_potential_relative_t, chem_potential_water_t, cp_t,
    ct_freezing, ct_from_pt, ct_from_t, dilution_coefficient_t, enthalpy_t, entropy_t, gibbs,
    gibbs_ice, internal_energy_t, n_squared, n_squared_profile, pot_enthalpy_from_pt, pt_from_ct,
    pt_from_t, pt0_from_t, rho, rho_ice, sa_from_sp, sigma0, sound_speed, sp_from_sa, sp_from_sr,
    specvol, sr_from_sp, t_freezing, t_from_ct,
};

type R<T> = Result<T, Error>;

/// Calls one public function by its name; `None` for a name this file does not know.
fn call<T: Float>(f: &str, v: &str, a: &[T]) -> Option<R<T>> {
    let o: Vec<u32> = v.split(',').filter_map(|c| c.parse().ok()).collect();
    Some(match f {
        "gibbs" => gibbs(o[0], o[1], o[2], a[0], a[1], a[2]),
        "gibbs_ice" => gibbs_ice(o[0], o[1], a[0], a[1]),
        "rho_ice" => rho_ice(a[0], a[1]),
        "rho_t" => rho_t(a[0], a[1], a[2]),
        "specvol_t" => specvol_t(a[0], a[1], a[2]),
        "alpha_wrt_t" => alpha_wrt_t(a[0], a[1], a[2]),
        "beta_const_t" => beta_const_t(a[0], a[1], a[2]),
        "kappa_t" => kappa_t(a[0], a[1], a[2]),
        "kappa_const_t" => kappa_const_t(a[0], a[1], a[2]),
        "sound_speed_t" => sound_speed_t(a[0], a[1], a[2]),
        "entropy_t" => entropy_t(a[0], a[1], a[2]),
        "enthalpy_t" => enthalpy_t(a[0], a[1], a[2]),
        "internal_energy_t" => internal_energy_t(a[0], a[1], a[2]),
        "cp_t" => cp_t(a[0], a[1], a[2]),
        "chem_potential_water_t" => chem_potential_water_t(a[0], a[1], a[2]),
        "chem_potential_relative_t" => chem_potential_relative_t(a[0], a[1], a[2]),
        "dilution_coefficient_t" => dilution_coefficient_t(a[0], a[1], a[2]),
        "pt_from_t" => pt_from_t(a[0], a[1], a[2], a[3]),
        "pt0_from_t" => pt0_from_t(a[0], a[1], a[2]),
        "pot_enthalpy_from_pt" => pot_enthalpy_from_pt(a[0], a[1]),
        "ct_from_pt" => ct_from_pt(a[0], a[1]),
        "pt_from_ct" => pt_from_ct(a[0], a[1]),
        "ct_from_t" => ct_from_t(a[0], a[1], a[2]),
        "t_from_ct" => t_from_ct(a[0], a[1], a[2]),
        "rho" => rho(a[0], a[1], a[2]),
        "specvol" => specvol(a[0], a[1], a[2]),
        "alpha" => alpha(a[0], a[1], a[2]),
        "beta" => beta(a[0], a[1], a[2]),
        "sound_speed" => sound_speed(a[0], a[1], a[2]),
        "sigma0" => sigma0(a[0], a[1]),
        "sr_from_sp" => sr_from_sp(a[0]),
        "sp_from_sr" => sp_from_sr(a[0]),
        "sa_from_sp" => sa_from_sp(a[0], a[1]),
        "sp_from_sa" => sp_from_sa(a[0], a[1]),
        "t_freezing" => t_freezing(a[0], a[1]),
        "ct_freezing" => ct_freezing(a[0], a[1]),
        "n_squared" => n_squared(a[0], a[1], a[2], a[3], a[4], a[5], a[6]),
        _ => return call_extra(f, v, a),
    })
}

/// Dispatches extra scalar results and each component of small aggregate results.
fn call_extra<T: Float>(f: &str, v: &str, a: &[T]) -> Option<R<T>> {
    Some(match f {
        "melting_ice_sa_ct_ratio" => {
            ricemath_teos10::freezing::melting_ice_sa_ct_ratio(a[0], a[1], a[2], a[3])
        }
        "melting_ice_equilibrium_sa_ct_ratio" => {
            ricemath_teos10::freezing::melting_ice_equilibrium_sa_ct_ratio(a[0], a[1])
        }
        "melting_ice_into_seawater" => {
            ricemath_teos10::freezing::melting_ice_into_seawater(a[0], a[1], a[2], a[3], a[4])
                .map(|r| if v == "sa" { r.0 } else { r.1 })
        }
        "kappa_ice" => ricemath_teos10::ice::kappa_ice(a[0], a[1]),
        "sound_speed_ice" => ricemath_teos10::ice::sound_speed_ice(a[0], a[1]),
        "adiabatic_lapse_rate_ice" => ricemath_teos10::ice::adiabatic_lapse_rate_ice(a[0], a[1]),
        "pressure_coefficient_ice" => ricemath_teos10::ice::pressure_coefficient_ice(a[0], a[1]),
        "helmholtz_energy_ice" => ricemath_teos10::ice::helmholtz_energy_ice(a[0], a[1]),
        "chem_potential_water_ice" => ricemath_teos10::ice::chem_potential_water_ice(a[0], a[1]),
        "pt_from_t_ice" => ricemath_teos10::ice::pt_from_t_ice(a[0], a[1], a[2]),
        "t_from_pt0_ice" => ricemath_teos10::ice::t_from_pt0_ice(a[0], a[1]),
        "entropy_from_pt" => ricemath_teos10::conservative::entropy_from_pt(a[0], a[1]),
        "pt_from_entropy" => ricemath_teos10::conservative::pt_from_entropy(a[0], a[1]),
        "entropy_from_ct" => ricemath_teos10::conservative::entropy_from_ct(a[0], a[1]),
        "ct_from_entropy" => ricemath_teos10::conservative::ct_from_entropy(a[0], a[1]),
        "t_freezing_dsa" => ricemath_teos10::freezing::t_freezing_dsa(a[0], a[1]),
        "t_freezing_dp" => ricemath_teos10::freezing::t_freezing_dp(a[0], a[1]),
        "latentheat_melting" => ricemath_teos10::freezing::latentheat_melting(a[0], a[1]),
        "sa_freezing_from_t" => ricemath_teos10::freezing::sa_freezing_from_t(a[0], a[1]),
        "sigma1" => ricemath_teos10::ct_props::sigma1(a[0], a[1]),
        "sigma2" => ricemath_teos10::ct_props::sigma2(a[0], a[1]),
        "sigma3" => ricemath_teos10::ct_props::sigma3(a[0], a[1]),
        "sigma4" => ricemath_teos10::ct_props::sigma4(a[0], a[1]),
        "enthalpy" => ricemath_teos10::ct_props::enthalpy(a[0], a[1], a[2]),
        "internal_energy" => ricemath_teos10::ct_props::internal_energy(a[0], a[1], a[2]),
        "kappa" => ricemath_teos10::ct_props::kappa(a[0], a[1], a[2]),
        "alpha_on_beta" => ricemath_teos10::ct_props::alpha_on_beta(a[0], a[1], a[2]),
        "entropy_ice" => ricemath_teos10::ice::entropy_ice(a[0], a[1]),
        "enthalpy_ice" => ricemath_teos10::ice::enthalpy_ice(a[0], a[1]),
        "internal_energy_ice" => ricemath_teos10::ice::internal_energy_ice(a[0], a[1]),
        "cp_ice" => ricemath_teos10::ice::cp_ice(a[0], a[1]),
        "specvol_ice" => ricemath_teos10::ice::specvol_ice(a[0], a[1]),
        "alpha_wrt_t_ice" => ricemath_teos10::ice::alpha_wrt_t_ice(a[0], a[1]),
        "kappa_t_ice" => ricemath_teos10::ice::kappa_t_ice(a[0], a[1]),
        "pt0_from_t_ice" => ricemath_teos10::ice::pt0_from_t_ice(a[0], a[1]),
        _ => return call_components(f, v, a),
    })
}

/// Dispatches component results and the remaining extra properties.
fn call_components<T: Float>(f: &str, v: &str, a: &[T]) -> Option<R<T>> {
    Some(match f {
        "turner_angle" => {
            ricemath_teos10::stability::turner_angle(a[0], a[1], a[2], a[3], a[4], a[5])
        }
        "stability_ratio" => {
            ricemath_teos10::stability::stability_ratio(a[0], a[1], a[2], a[3], a[4], a[5])
        }
        "grav" => ricemath_teos10::stability::grav(a[0], a[1]),
        "ct_freezing_first_derivatives" => {
            ricemath_teos10::freezing::ct_freezing_first_derivatives(a[0], a[1])
                .map(|r| r[v.parse::<usize>().expect("component")])
        }
        "sa_freezing_from_ct" => ricemath_teos10::freezing::sa_freezing_from_ct(a[0], a[1]),
        "pressure_freezing_ct" => ricemath_teos10::freezing::pressure_freezing_ct(a[0], a[1]),
        "pot_enthalpy_ice_freezing" => {
            ricemath_teos10::freezing::pot_enthalpy_ice_freezing(a[0], a[1])
        }
        "specvol_anom_standard" => {
            ricemath_teos10::ct_props::specvol_anom_standard(a[0], a[1], a[2])
        }
        "dynamic_enthalpy" => ricemath_teos10::ct_props::dynamic_enthalpy(a[0], a[1], a[2]),
        "sa_from_rho" => ricemath_teos10::ct_props::sa_from_rho(a[0], a[1], a[2]),
        "ct_maxdensity" => ricemath_teos10::ct_props::ct_maxdensity(a[0], a[1]),
        "ct_first_derivatives" => ricemath_teos10::conservative::ct_first_derivatives(a[0], a[1])
            .map(|r| r[v.parse::<usize>().expect("component")]),
        "ct_first_derivatives_wrt_t" => {
            ricemath_teos10::conservative::ct_first_derivatives_wrt_t(a[0], a[1], a[2])
                .map(|r| r[v.parse::<usize>().expect("component")])
        }
        "pt_first_derivatives" => ricemath_teos10::conservative::pt_first_derivatives(a[0], a[1])
            .map(|r| r[v.parse::<usize>().expect("component")]),
        "ct_from_enthalpy" => ricemath_teos10::conservative::ct_from_enthalpy(a[0], a[1], a[2]),
        _ => return None,
    })
}

/// Replays the rows of the functions in `names` (all rows of the file when `names` is empty).
fn replay<T: Float>(names: &[&str]) {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py "));
    let eps = T::EPSILON.to_f64();
    let (mut rows, mut failures) = (0, Vec::new());
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if !names.is_empty() && !names.contains(&f[0]) {
            continue;
        }
        let a: Vec<T> = f[2..9]
            .iter()
            .filter(|s| **s != "-")
            .map(|s| T::from_f64(s.parse().expect("number")))
            .collect();
        let num = |s: &str| s.parse::<f64>().expect("number");
        let (o, bound) = (num(f[9]), num(f[11]) * eps * num(f[10]));
        rows += 1;
        match call::<T>(f[0], f[1], &a).expect("known function") {
            Ok(y) if (y.to_f64() - o).abs() <= bound => {
                if f[12] != "SKIPPED" {
                    let x = num(f[12]);
                    assert!(x.is_finite());
                    assert!(
                        (y.to_f64() - x).abs() <= bound + (x - o).abs(),
                        "route X: {line}"
                    );
                    assert!((x - o).abs() <= 1e-12 * num(f[10]), "oracle X: {line}");
                }
            }
            got => failures.push(format!("{line}\n  got {got:?} bound {bound:e}")),
        }
    }
    assert!(rows > 0, "no rows for {names:?}");
    assert!(
        failures.is_empty(),
        "{} of {rows} rows failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

macro_rules! group {
    ($f64:ident, $f32:ident, [$($n:literal),*]) => {
        #[test]
        fn $f64() {
            replay::<f64>(&[$($n),*]);
        }
        #[test]
        fn $f32() {
            replay::<f32>(&[$($n),*]);
        }
    };
}

group!(fresh_gibbs_f64, fresh_gibbs_f32, ["gibbs"]);
group!(
    fresh_density_f64,
    fresh_density_f32,
    [
        "rho_t",
        "specvol_t",
        "alpha_wrt_t",
        "beta_const_t",
        "kappa_t",
        "kappa_const_t",
        "sound_speed_t"
    ]
);
group!(
    fresh_energy_f64,
    fresh_energy_f32,
    ["entropy_t", "enthalpy_t", "internal_energy_t", "cp_t"]
);
group!(
    fresh_chemical_f64,
    fresh_chemical_f32,
    [
        "chem_potential_water_t",
        "chem_potential_relative_t",
        "dilution_coefficient_t"
    ]
);
group!(
    fresh_potential_f64,
    fresh_potential_f32,
    ["pt_from_t", "pt0_from_t"]
);
group!(
    fresh_conservative_f64,
    fresh_conservative_f32,
    [
        "pot_enthalpy_from_pt",
        "ct_from_pt",
        "pt_from_ct",
        "ct_from_t",
        "t_from_ct"
    ]
);
group!(
    fresh_ct_props_f64,
    fresh_ct_props_f32,
    ["rho", "specvol", "alpha", "beta", "sound_speed", "sigma0"]
);
group!(
    fresh_salinity_f64,
    fresh_salinity_f32,
    ["sr_from_sp", "sp_from_sr", "sa_from_sp", "sp_from_sa"]
);
group!(fresh_ice_f64, fresh_ice_f32, ["gibbs_ice", "rho_ice"]);
#[test]
fn fresh_freezing_f32() {
    replay::<f32>(&["t_freezing", "ct_freezing"]);
}
#[test]
fn fresh_freezing_f64() {
    replay::<f64>(&["t_freezing", "ct_freezing"]);
}
group!(fresh_n_squared_f64, fresh_n_squared_f32, ["n_squared"]);

/// SVERIF F2 (rule D45): f32 internal energy is within 4 eps of the oracle value.
#[test]
fn internal_energy_t_f32_f2_point() {
    // The inputs are the f32 values of F2 (shortest decimal that round-trips to the same f32).
    let got = internal_energy_t::<f32>(26.194_582, 3.488_372, 7_955.468).unwrap();
    let want = 11_923.375_451_521_902_f64;
    let err = (f64::from(got) - want).abs();
    assert!(
        err <= 4.0 * f64::from(f32::EPSILON) * want.abs(),
        "got {got}, oracle {want}"
    );
}

fn is_invalid<T>(r: &R<T>, want: &str) -> bool {
    matches!(r, Err(Error::InvalidInput { name, .. }) if *name == want)
}

/// D3.3, D3.4: NaN and infinity in each float input of the three-argument functions.
#[test]
fn non_finite_inputs_name_the_argument() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(is_invalid(&rho_t(bad, 10.0, 100.0), "sa"));
        assert!(is_invalid(&rho_t(35.0, bad, 100.0), "t"));
        assert!(is_invalid(&rho_t(35.0, 10.0, bad), "p"));
        assert!(is_invalid(&t_freezing(bad, 100.0), "sa"));
        assert!(is_invalid(&t_freezing(35.0, bad), "p"));
        assert!(is_invalid(&sr_from_sp(bad), "sp"));
    }
}

/// D3.5, D3.13: negative sa and p are `InvalidInput`, negative t is accepted, first bad argument.
#[test]
fn negative_inputs_and_argument_order() {
    assert!(is_invalid(&rho_t(-1.0, 10.0, 100.0), "sa"));
    assert!(is_invalid(&rho_t(35.0, 10.0, -1.0), "p"));
    assert!(rho_t(35.0, -1.0, 100.0).is_ok());
    assert!(is_invalid(&rho_t(-1.0, f64::NAN, -1.0), "sa"));
    assert!(is_invalid(&rho_t(35.0, f64::NAN, -1.0), "t"));
}

/// D3.6: a function with an SA derivative rejects sa = 0.
#[test]
fn sa_zero_is_invalid_for_sa_derivative() {
    assert!(beta_const_t(0.0, 10.0, 100.0).is_err());
    assert!(gibbs(1, 0, 0, 0.0, 10.0, 100.0).is_err());
}

/// D3.7, D3.8: zero, subnormal and the largest finite input give an error or a finite value.
#[test]
fn extreme_inputs_never_give_nan() {
    for sa in [0.0, 1e-310, f64::MAX] {
        for p in [0.0, f64::MAX] {
            for r in [
                rho_t(sa, 10.0, p),
                cp_t(sa, 10.0, p),
                pt0_from_t(sa, 10.0, p),
            ] {
                assert!(r.map_or(true, f64::is_finite), "sa {sa:e} p {p:e}");
            }
        }
    }
    for sa in [0.0f32, 1e-40, f32::MAX] {
        for p in [0.0f32, 3e38] {
            assert!(
                rho_t(sa, 10.0, p).map_or(true, f32::is_finite),
                "sa {sa:e} p {p:e}"
            );
        }
    }
}

/// D3.12: `pt_from_t` with `p_ref` = p returns t; `pt0_from_t` equals `p_ref` 0.
#[test]
fn potential_temperature_regimes() {
    for (sa, t, p) in [(35.0, 10.0, 1234.5), (0.5, -1.5, 9000.0), (41.0, 39.0, 0.0)] {
        assert_eq!(pt_from_t(sa, t, p, p).expect("same pressure"), t);
        assert_eq!(
            pt0_from_t(sa, t, p).expect("pt0"),
            pt_from_t(sa, t, p, 0.0).expect("pt")
        );
    }
}

/// D2.9, D4.1, D4.7, D4.14, D4.18: identities and purity.
#[test]
fn identities() {
    assert_eq!(sa_from_sp(20.0, 0.0), sr_from_sp(20.0));
    let sr = sr_from_sp(35.0).expect("sr");
    assert!(
        (sr - 35.16504).abs() < 1e-12 * 35.0 && sp_from_sr(35.16504).expect("sp") - 35.0 < 1e-12
    );
    assert_eq!(sr_from_sp(0.0).expect("zero"), 0.0);
    for (sa, t, p) in [(35.0, 10.0, 100.0), (20.0, 2.0, 5000.0)] {
        let prod = rho_t(sa, t, p).expect("rho") * specvol_t(sa, t, p).expect("v");
        assert!((prod - 1.0).abs() <= 4.0 * f64::EPSILON);
        assert_eq!(
            rho_t(sa, t, p).expect("a").to_bits(),
            rho_t(sa, t, p).expect("b").to_bits()
        );
        let back = t_from_ct(sa, ct_from_t(sa, t, p).expect("ct"), p).expect("t");
        assert!((back - t).abs() < 1e-9, "round trip {back} vs {t}");
    }
}

/// D3.14, D4.15: profile length checks and the profile equals the pairwise values.
#[test]
fn profile_lengths_and_values() {
    let (sa, ct, p) = ([34.0, 35.0, 35.2], [12.0, 8.0, 4.0], [10.0, 200.0, 800.0]);
    let (mut n2, mut pm) = ([0.0; 2], [0.0; 2]);
    assert!(n_squared_profile(&sa, &ct, &p, 9.81, &mut n2, &mut pm).is_ok());
    for i in 0..2 {
        let pair =
            n_squared(sa[i], ct[i], p[i], sa[i + 1], ct[i + 1], p[i + 1], 9.81).expect("pair");
        assert!((pair - n2[i]).abs() <= 1e-12 * pair.abs() && pair > 0.0);
    }
    for n in [0usize, 1] {
        assert!(n_squared_profile(&sa[..n], &ct[..n], &p[..n], 9.81, &mut [], &mut []).is_err());
    }
    assert!(n_squared_profile(&sa, &ct[..2], &p, 9.81, &mut n2, &mut pm).is_err());
}

/// D4.9: ice is lighter than water at 0 C and about 917 at -10 C.
#[test]
fn ice_density() {
    assert!(rho_ice(0.0, 0.0).expect("0 C") < 1000.0);
    let r = rho_ice(-10.0, 0.0).expect("-10 C");
    assert!((915.0..920.0).contains(&r), "rho_ice(-10, 0) = {r}");
}

/// Recheck D4.2, D4.3 and D4.10 to D4.13 on a bounded grid.
#[test]
fn recheck_grid_properties() {
    use ricemath_teos10::constants::{CP0, DBAR_TO_PA, P0, T0};

    for sa in [0.5, 20.0, 42.0] {
        for t in [-1.0, 10.0, 39.0] {
            for p in [0.0, 4321.0, 10000.0] {
                let g = gibbs(0, 0, 0, sa, t, p).unwrap();
                let gt = gibbs(0, 1, 0, sa, t, p).unwrap();
                let gtt = gibbs(0, 2, 0, sa, t, p).unwrap();
                let gp = gibbs(0, 0, 1, sa, t, p).unwrap();
                assert!(gp > 0.0 && gtt < 0.0);
                assert!(rho_t(sa + 0.01, t, p).unwrap() > rho_t(sa, t, p).unwrap());
                assert_eq!(entropy_t(sa, t, p).unwrap(), -gt);
                assert_eq!(enthalpy_t(sa, t, p).unwrap(), g - (T0 + t) * gt);
                assert_eq!(cp_t(sa, t, p).unwrap(), -(T0 + t) * gtt);
                let u = enthalpy_t(sa, t, p).unwrap() - (P0 + DBAR_TO_PA * p) * gp;
                assert_eq!(internal_energy_t(sa, t, p).unwrap(), u);
                let ct = ct_from_t(sa, t, p).unwrap();
                assert_eq!(
                    sound_speed(sa, ct, p),
                    sound_speed_t(sa, t_from_ct(sa, ct, p).unwrap(), p)
                );
                assert_eq!(sigma0(sa, ct).unwrap(), rho(sa, ct, 0.0).unwrap() - 1000.0);
                let h = pot_enthalpy_from_pt(sa, t).unwrap();
                assert!(
                    (ct_from_pt(sa, t).unwrap() * CP0 - h).abs() <= 4.0 * f64::EPSILON * h.abs()
                );
                let back = pt_from_ct(sa, ct_from_pt(sa, t).unwrap()).unwrap();
                assert!((back - t).abs() <= 32.0 * f64::EPSILON * 40.0);
            }
        }
    }
}

/// Recheck D3.10 through public calls rather than constructed errors.
#[test]
fn recheck_public_error_variants() {
    assert!(matches!(
        rho_t(-1.0, 10.0, 0.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        rho_t(f64::MAX, 10.0, 0.0),
        Err(Error::NoValue { .. })
    ));
    let mut found = false;
    for sa in [0.0, 35.0, 120.0, 500.0] {
        for t in [-100.0, -3.0, 30.0, 80.0, 500.0, 1e4] {
            for p in [0.0, 1e4, 5e4, 1e5] {
                if matches!(t_from_ct(sa, t, p), Err(Error::NoConvergence { .. })) {
                    found = true;
                }
            }
        }
    }
    assert!(found, "no public NoConvergence input in the bounded scan");
}

/// Corrected D4.4: route O agrees with the crate at the cold, low-SA counterexample, and the
/// recorded counterexample (potential temperature above in-situ t) is preserved.
#[test]
fn recheck_potential_falls_with_depth() {
    let route_o = -0.984_670_407_574_792_4_f64;
    let got = pt0_from_t(0.5, -1.0, 4321.0).unwrap();
    assert!(
        (got - route_o).abs() <= 1e-13,
        "pt0 = {got}, route O {route_o}"
    );
    assert!(
        got > -1.0,
        "the recorded counterexample is preserved: {got}"
    );
    // Away from the counterexample the blanket claim still holds at a warm, salty point.
    let warm = pt0_from_t(35.0, 10.0, 4000.0).unwrap();
    assert!(warm <= 10.0, "warm point: {warm}");
}

/// Corrected D7.7: a change beyond the declared tolerance is rejected; one ulp inside it is
/// not required to fail (the first `rho_t` fixture allows 7.1e-12, one ulp is 1.1e-13).
#[test]
fn recheck_replay_rejects_beyond_tolerance_only() {
    let (oracle, bound) = (1002.7_f64, 7.103_834_218_979_282e-12_f64);
    let accepts = |y: f64| (y - oracle).abs() <= bound;
    let ulp = f64::from_bits(oracle.to_bits() + 1) - oracle;
    assert!(accepts(oracle));
    assert!(
        accepts(oracle + ulp),
        "a one-ulp change is inside the tolerance"
    );
    assert!(
        !accepts(oracle + 2.0 * bound),
        "beyond the tolerance is rejected"
    );
    assert!(
        !accepts(oracle * (1.0 + 1e-9)),
        "a relative 1e-9 change is rejected"
    );
}

/// Corrected D7.5/D7.6 coverage: every function a spec names is checked for rows and an error
/// row in the f64 fixture; each gap must be named in the report so it stays visible.
#[test]
fn recheck_fixture_inventory_covers_spec_functions() {
    if !evidence_folders_present(&["spec", "docs/sverif"]) {
        return;
    }
    let fixture = evidence("tests/fixtures/values.tsv");
    let rows: Vec<Vec<&str>> = fixture
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect();
    let air = evidence("tests/data/freezing_air.tsv");
    let air_rows: Vec<Vec<&str>> = air
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect();
    let report = evidence("docs/sverif/report.md");
    let mut gaps = Vec::new();
    let spec_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("spec");
    let mut files: Vec<_> = std::fs::read_dir(spec_dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    for path in files {
        let text = std::fs::read_to_string(&path).unwrap();
        let Some(list) = text.lines().find_map(|l| l.strip_prefix("functions: [")) else {
            continue;
        };
        for name in list.trim_end_matches(']').split(',').map(str::trim) {
            let own: Vec<_> = rows.iter().filter(|r| r[0] == name).collect();
            let supplemental: Vec<_> = air_rows.iter().filter(|r| r[0] == name).collect();
            if !supplemental.is_empty() {
                assert!(supplemental.iter().any(|r| r[4] == "-"));
                assert!(
                    supplemental
                        .iter()
                        .any(|r| r[4].starts_with("InvalidInput:"))
                );
            } else if own.is_empty() {
                gaps.push(format!("{name}: no rows"));
            } else if own.iter().all(|r| r[9] == "-") {
                gaps.push(format!("{name}: no error row"));
            }
        }
    }
    eprintln!("fixture gaps: {gaps:?}");
    for gap in &gaps {
        let name = gap.split(':').next().unwrap();
        assert!(
            report.contains(&format!("`{name}`")),
            "gap not visible in report: {gap}"
        );
    }
    eprintln!("fixture gaps: {gaps:?}");
}

/// Given every spec, fresh scalar rows or explicit profile reasons must cover its functions.
#[test]
fn fresh_points_cover_every_spec_function() {
    if !evidence_folders_present(&["spec"]) {
        return;
    }
    let text = evidence("tests/sverif/generated/fresh_points.tsv");
    let covered: std::collections::BTreeSet<_> = text
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1)
        .map(|line| line.split('\t').next().unwrap())
        .collect();
    let air = evidence("tests/data/freezing_air.tsv");
    assert!(air.starts_with("# generator: tools/oracle/gen_freezing_air.py "));
    let mut count = 0;
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/spec")).unwrap() {
        let path = entry.unwrap().path();
        if !path.is_file() {
            continue;
        }
        let spec = std::fs::read_to_string(path).unwrap();
        let functions = spec
            .lines()
            .find_map(|line| line.strip_prefix("functions: ["))
            .unwrap();
        for name in functions.trim_end_matches(']').split(", ") {
            count += 1;
            if ["n_squared_profile", "turner_profile"].contains(&name) {
                assert!(
                    text.contains(&format!("# NONSCALAR {name}:")),
                    "missing profile reason: {name}"
                );
            } else if air
                .lines()
                .any(|line| line.starts_with(&format!("{name}\t")))
            {
                let rows: Vec<_> = air
                    .lines()
                    .filter(|line| line.starts_with(&format!("{name}\t")))
                    .map(|line| line.split('\t').collect::<Vec<_>>())
                    .collect();
                assert!(rows.iter().filter(|r| r[4] == "-").count() >= 3);
                assert!(rows.iter().any(|r| r[4].starts_with("InvalidInput:")));
            } else {
                assert!(covered.contains(name), "missing fresh route O: {name}");
                let variants: &[&str] = match name {
                    "gibbs" => &[
                        "0,0,0", "1,0,0", "0,1,0", "0,0,1", "2,0,0", "1,1,0", "1,0,1", "0,2,0",
                        "0,1,1", "0,0,2",
                    ],
                    "gibbs_ice" => &["0,0", "1,0", "0,1", "2,0", "1,1", "0,2"],
                    "ct_first_derivatives"
                    | "pt_first_derivatives"
                    | "ct_freezing_first_derivatives" => &["0", "1"],
                    "ct_first_derivatives_wrt_t" => &["0", "1", "2"],
                    "melting_ice_into_seawater" => &["sa", "ct"],
                    _ => &["-"],
                };
                for variant in variants {
                    let prefix = format!("{name}\t{variant}\t");
                    assert!(
                        text.lines()
                            .filter(|line| line.starts_with(&prefix))
                            .count()
                            >= 3,
                        "missing fresh component rows: {name} {variant}"
                    );
                }
            }
        }
    }
    assert_eq!(count, 91);
}

/// Given extra scalar and component rows, replay independent O and exact X in both types.
#[test]
fn fresh_extra_modules_both_precisions() {
    let names = [
        "melting_ice_sa_ct_ratio",
        "melting_ice_equilibrium_sa_ct_ratio",
        "melting_ice_into_seawater",
        "kappa_ice",
        "sound_speed_ice",
        "adiabatic_lapse_rate_ice",
        "pressure_coefficient_ice",
        "helmholtz_energy_ice",
        "chem_potential_water_ice",
        "pt_from_t_ice",
        "t_from_pt0_ice",
        "entropy_from_pt",
        "pt_from_entropy",
        "entropy_from_ct",
        "ct_from_entropy",
        "t_freezing_dsa",
        "t_freezing_dp",
        "latentheat_melting",
        "sa_freezing_from_t",
        "sigma1",
        "sigma2",
        "sigma3",
        "sigma4",
        "enthalpy",
        "internal_energy",
        "kappa",
        "alpha_on_beta",
        "entropy_ice",
        "enthalpy_ice",
        "internal_energy_ice",
        "cp_ice",
        "specvol_ice",
        "alpha_wrt_t_ice",
        "kappa_t_ice",
        "pt0_from_t_ice",
        "turner_angle",
        "stability_ratio",
        "grav",
        "ct_freezing_first_derivatives",
        "sa_freezing_from_ct",
        "pressure_freezing_ct",
        "pot_enthalpy_ice_freezing",
        "specvol_anom_standard",
        "dynamic_enthalpy",
        "sa_from_rho",
        "ct_maxdensity",
        "ct_first_derivatives",
        "ct_first_derivatives_wrt_t",
        "pt_first_derivatives",
        "ct_from_enthalpy",
    ];
    replay::<f64>(&names);
    replay::<f32>(&names);
}

/// Given generated points, rounded inputs must be fresh in both original fixture files.
#[test]
fn fresh_inputs_and_oracle_metadata() {
    let text = evidence("tests/sverif/generated/fresh_points.tsv");
    for required in [
        "2.0;",
        "python ",
        "mpmath ",
        "numpy ",
        "gsw ",
        "precision 60 digits",
    ] {
        assert!(
            text.contains(required),
            "missing oracle metadata: {required}"
        );
    }
    let rows = |text: &str| {
        text.lines()
            .filter(|l| !l.starts_with('#'))
            .skip(1)
            .map(|l| l.split('\t').map(str::to_owned).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    };
    let fixtures = [
        evidence("tests/fixtures/values.tsv"),
        evidence("tests/fixtures/values_f32.tsv"),
    ];
    let old: Vec<_> = fixtures.iter().flat_map(|s| rows(s)).collect();
    let mut seen = std::collections::BTreeSet::new();
    for r in rows(&text) {
        assert_eq!(r.len(), 13);
        assert!(seen.insert(r[..9].to_vec()), "duplicate fresh row: {r:?}");
        let args = |r: &[String]| {
            r[2..9]
                .iter()
                .filter(|s| *s != "-")
                .map(|s| s.parse::<f64>().unwrap())
                .collect::<Vec<_>>()
        };
        let fresh = args(&r);
        for value in &fresh {
            assert_eq!(
                *value,
                f64::from(f32::from_f64(*value)),
                "input not exactly f32: {r:?}"
            );
        }
        for fixture in old.iter().filter(|f| f[..2] == r[..2]) {
            let a = args(fixture);
            assert_ne!(fresh, a, "f64 fixture collision: {r:?}");
            let rounded: Vec<_> = a.iter().map(|v| f64::from(f32::from_f64(*v))).collect();
            assert_ne!(fresh, rounded, "f32 fixture collision: {r:?}");
        }
        if r[12] == "SKIPPED" {
            assert!(
                text.contains("; gsw none")
                    || [
                        "alpha_on_beta",
                        "grav",
                        "melting_ice_sa_ct_ratio",
                        "melting_ice_equilibrium_sa_ct_ratio"
                    ]
                    .contains(&r[0].as_str()),
                "unexpected X skip: {r:?}"
            );
        } else {
            let x = r[12].parse::<f64>().expect("finite upstream value");
            let o = r[9].parse::<f64>().unwrap();
            let scale = r[10].parse::<f64>().unwrap();
            assert!(
                x.is_finite() && (x - o).abs() <= 1e-12 * scale,
                "upstream disagrees: {r:?}"
            );
        }
    }
}

// ---- SVERIF-FIX-R2-4: edge and property proofs (D3.2, D3.9, D3.12, D4.15 to D4.17) ----

/// One public function with a valid input vector: the base of the argument matrix.
const MATRIX: &[(&str, &str, &[f64])] = &[
    ("gibbs", "0,0,0", &[35.0, 10.0, 100.0]),
    ("gibbs_ice", "0,0", &[-10.0, 100.0]),
    ("rho_ice", "", &[-10.0, 100.0]),
    ("rho_t", "", &[35.0, 10.0, 100.0]),
    ("specvol_t", "", &[35.0, 10.0, 100.0]),
    ("alpha_wrt_t", "", &[35.0, 10.0, 100.0]),
    ("beta_const_t", "", &[35.0, 10.0, 100.0]),
    ("kappa_t", "", &[35.0, 10.0, 100.0]),
    ("kappa_const_t", "", &[35.0, 10.0, 100.0]),
    ("sound_speed_t", "", &[35.0, 10.0, 100.0]),
    ("entropy_t", "", &[35.0, 10.0, 100.0]),
    ("enthalpy_t", "", &[35.0, 10.0, 100.0]),
    ("internal_energy_t", "", &[35.0, 10.0, 100.0]),
    ("cp_t", "", &[35.0, 10.0, 100.0]),
    ("chem_potential_water_t", "", &[35.0, 10.0, 100.0]),
    ("chem_potential_relative_t", "", &[35.0, 10.0, 100.0]),
    ("dilution_coefficient_t", "", &[35.0, 10.0, 100.0]),
    ("pt_from_t", "", &[35.0, 10.0, 100.0, 0.0]),
    ("pt0_from_t", "", &[35.0, 10.0, 100.0]),
    ("pot_enthalpy_from_pt", "", &[35.0, 10.0]),
    ("ct_from_pt", "", &[35.0, 10.0]),
    ("pt_from_ct", "", &[35.0, 10.0]),
    ("ct_from_t", "", &[35.0, 10.0, 100.0]),
    ("t_from_ct", "", &[35.0, 10.0, 100.0]),
    ("rho", "", &[35.0, 10.0, 100.0]),
    ("specvol", "", &[35.0, 10.0, 100.0]),
    ("alpha", "", &[35.0, 10.0, 100.0]),
    ("beta", "", &[35.0, 10.0, 100.0]),
    ("sound_speed", "", &[35.0, 10.0, 100.0]),
    ("sigma0", "", &[35.0, 10.0]),
    ("sr_from_sp", "", &[35.0]),
    ("sp_from_sr", "", &[35.0]),
    ("sa_from_sp", "", &[35.0, 0.0]),
    ("sp_from_sa", "", &[35.0, 0.0]),
    ("t_freezing", "", &[35.0, 100.0]),
    ("ct_freezing", "", &[35.0, 100.0]),
    ("n_squared", "", &[34.0, 12.0, 10.0, 35.0, 8.0, 200.0, 9.81]),
];

fn bad_name<T>(r: Option<R<T>>) -> Option<&'static str> {
    match r.and_then(Result::err) {
        Some(Error::InvalidInput { name, .. }) => Some(name),
        _ => None,
    }
}

/// D3.3, D3.4, D3.13: every float input of every function rejects NaN and both infinities
/// (f64 and f32 alike), and with two bad inputs the earlier argument is named.
#[test]
fn argument_matrix_names_first_invalid_input() {
    // Coverage guard: the matrix has no duplicate and covers all 37 functions of `call`.
    let all: Vec<&str> = MATRIX.iter().map(|m| m.0).collect();
    for (i, n) in all.iter().enumerate() {
        assert!(!all[..i].contains(n), "duplicate {n}");
    }
    assert_eq!(all.len(), 37, "matrix must cover every function of `call`");
    let mut unnamed = Vec::new();
    for (f, v, base) in MATRIX {
        assert!(call::<f64>(f, v, base).expect("known").is_ok(), "{f} base");
        let mut first = Vec::new();
        for i in 0..base.len() {
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut a = base.to_vec();
                a[i] = bad;
                let n64 = bad_name(call::<f64>(f, v, &a));
                match n64 {
                    Some(n) if bad.is_nan() => first.push(n),
                    Some(_) => {}
                    None => unnamed.push(format!("{f} arg {i} {bad}")),
                }
                let a32: Vec<f32> = a.iter().map(|x| f32::from_f64(*x)).collect();
                assert_eq!(bad_name(call::<f32>(f, v, &a32)), n64, "{f} arg {i} f32");
            }
        }
        for i in 0..first.len() {
            for j in i + 1..first.len() {
                let mut a = base.to_vec();
                a[i] = f64::NAN;
                a[j] = f64::INFINITY;
                assert_eq!(
                    bad_name(call::<f64>(f, v, &a)),
                    Some(first[i]),
                    "{f} {i},{j}"
                );
            }
        }
    }
    assert!(
        unnamed.is_empty(),
        "no InvalidInput for:\n{}",
        unnamed.join("\n")
    );
}

/// The float parameter names of `f` and the `range_note` of its spec, read from `spec/`.
fn spec_params(f: &str) -> (Vec<String>, String) {
    let marker = format!("pub fn {f}<T: Float>(");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("spec");
    for entry in std::fs::read_dir(dir).expect("spec/") {
        let path = entry.expect("entry").path();
        if !path.is_file() {
            continue;
        }
        let text = std::fs::read_to_string(path).expect("spec");
        let Some((_, rest)) = text.split_once(&marker) else {
            continue;
        };
        let params = rest
            .split(')')
            .next()
            .expect("signature")
            .split(',')
            .filter_map(|p| p.trim().strip_suffix(": T"))
            .map(str::to_owned)
            .collect();
        let note = text
            .lines()
            .find_map(|l| l.strip_prefix("range_note: "))
            .expect("range_note")
            .to_owned();
        return (params, note);
    }
    panic!("no spec signature for {f}");
}

/// Functions whose spec raises the lower end of `sa` from `>= 0` to `> 0`.
const SA_POSITIVE: &[&str] = &[
    "chem_potential_relative_t",
    "dilution_coefficient_t",
    "beta_const_t",
    "beta",
];

/// The values just outside the stated lower end of parameter `name` of `f`: `>= 0` ends
/// (salinities and sea pressures) and `> 0` ends (`sa1`, `sa2`, `grav`, the `SA_POSITIVE` sa).
/// Temperatures and `delta_sa` have no end besides finiteness (covered by the NaN matrix).
fn outside_end(f: &str, name: &str) -> &'static [f64] {
    match name {
        "sa" if SA_POSITIVE.contains(&f) => &[0.0, -1e-300, -1.0],
        "sa1" | "sa2" | "grav" => &[0.0, -1e-300, -1.0],
        "sa" | "sp" | "sr" | "p" | "p_ref" | "p1" | "p2" => &[-1e-300, -1.0, -1e30],
        _ => &[],
    }
}

/// D3.2 (per-spec outside end): for every function of the matrix, each argument set just
/// outside the lower end stated in its spec `range_note` gives `InvalidInput` with the spec
/// parameter name (f64 and f32 alike), and with two arguments outside their ends the earlier
/// one is named.
#[test]
fn outside_end_matrix_names_first_invalid_input() {
    if !evidence_folders_present(&["spec"]) {
        return;
    }
    let mut failures = Vec::new();
    let mut checked = 0;
    for (f, v, base) in MATRIX {
        let (params, note) = spec_params(f);
        assert_eq!(params.len(), base.len(), "{f}: spec parameters");
        if SA_POSITIVE.contains(f) {
            assert!(note.contains(f) && note.contains("> 0"), "{f}: spec end");
        }
        let ends: Vec<usize> = (0..base.len())
            .filter(|&i| !outside_end(f, &params[i]).is_empty())
            .collect();
        for &i in &ends {
            assert!(
                note.contains(params[i].as_str()),
                "{f}: {} not in range_note",
                params[i]
            );
            for &bad in outside_end(f, &params[i]) {
                let mut a = base.to_vec();
                a[i] = bad;
                checked += 1;
                let n64 = bad_name(call::<f64>(f, v, &a));
                let a32: Vec<f32> = a.iter().map(|x| f32::from_f64(*x)).collect();
                let n32 = bad_name(call::<f32>(f, v, &a32));
                let want = Some(params[i].as_str());
                // -1e-300 rounds to -0 in f32, which is inside a `>= 0` end.
                let f32_inside =
                    f32::from_f64(bad) == 0.0 && !outside_end(f, &params[i]).contains(&0.0);
                if n64 != want || (n32 != want && !(f32_inside && n32.is_none())) {
                    failures.push(format!("{f} {}={bad}: f64 {n64:?} f32 {n32:?}", params[i]));
                }
            }
        }
        for (k, &i) in ends.iter().enumerate() {
            for &j in &ends[k + 1..] {
                let mut a = base.to_vec();
                a[i] = -1.0;
                a[j] = -1.0;
                checked += 1;
                let got = bad_name(call::<f64>(f, v, &a));
                if got != Some(params[i].as_str()) {
                    failures.push(format!(
                        "{f} {} and {} outside: {got:?}",
                        params[i], params[j]
                    ));
                }
            }
        }
    }
    assert!(checked > 100, "only {checked} outside-end cases");
    assert!(
        failures.is_empty(),
        "outside-end matrix:\n{}",
        failures.join("\n")
    );
}

/// D3.9: f32 at p = 1e10 and p = 3e38 returns an error or a finite value; where f64 gives a
/// value at p = 1e10 the f32 value is within 1e-3 relative plus an absolute 1e-13 (the
/// compressibilities there are about 1e-14, far below their 4e-10 physical scale, and f32
/// flushes them to zero; f64 is the reference).
#[test]
fn extreme_pressure_f32_matches_f64_or_errors() {
    let with_p = [
        "gibbs",
        "rho_t",
        "specvol_t",
        "alpha_wrt_t",
        "beta_const_t",
        "kappa_t",
        "kappa_const_t",
        "sound_speed_t",
        "entropy_t",
        "enthalpy_t",
        "internal_energy_t",
        "cp_t",
        "pt0_from_t",
        "ct_from_t",
        "t_from_ct",
        "rho",
        "specvol",
        "alpha",
        "beta",
        "sound_speed",
    ];
    let mut tested = 0;
    for (f, v, base) in MATRIX {
        if !with_p.contains(f) {
            continue;
        }
        for p in [1e10_f64, 3e38] {
            let mut a = base.to_vec();
            a[2] = p;
            let a32: Vec<f32> = a.iter().map(|x| f32::from_f64(*x)).collect();
            tested += 1;
            if let Ok(y) = call::<f32>(f, v, &a32).expect("known") {
                assert!(y.is_finite(), "{f} p {p:e} f32 gave {y}");
                if p < 1e11 {
                    if let Ok(y64) = call::<f64>(f, v, &a).expect("known") {
                        let scale = y64.abs().max(f64::from(y).abs());
                        assert!(
                            (f64::from(y) - y64).abs() <= 1e-3 * scale + 1e-13,
                            "{f}: f32 {y} f64 {y64}"
                        );
                    }
                }
            }
        }
    }
    assert_eq!(tested, 2 * with_p.len(), "every listed function was run");
}

/// D3.12: across the freezing line and across p the freezing root is continuous, and the
/// state functions are continuous across the line (no regime jump). The density step over
/// 2e-6 K is bounded by 1 kg/m^3/K (observed about 0.1 to 0.3).
#[test]
fn freezing_regime_is_continuous() {
    let d = 1e-6;
    for sa in [0.5, 20.0, 35.0, 40.0] {
        for p in [0.0, 100.0, 1000.0, 5000.0, 9000.0] {
            let tf = t_freezing(sa, p).unwrap();
            let ctf = ct_freezing(sa, p).unwrap();
            // Generous slope bounds of the freezing line (observed: about 8e-4 K per dbar,
            // 0.06 K per g/kg).
            assert!((t_freezing(sa, p + d).unwrap() - tf).abs() <= 1e-2 * d);
            assert!((t_freezing(sa + d, p).unwrap() - tf).abs() <= 1.0 * d);
            assert!((ct_freezing(sa, p + d).unwrap() - ctf).abs() <= 1e-2 * d);
            let (r0, r1) = (rho_t(sa, tf - d, p).unwrap(), rho_t(sa, tf + d, p).unwrap());
            assert!((r1 - r0).abs() <= 1.0 * 2.0 * d, "rho jump {r0} {r1}");
            let (h0, h1) = (
                pt0_from_t(sa, tf - d, p).unwrap(),
                pt0_from_t(sa, tf + d, p).unwrap(),
            );
            assert!(
                (h1 - h0 - 2.0 * d).abs() <= 0.5 * 2.0 * d,
                "pt0 jump {h0} {h1}"
            );
            let back = ct_from_t(sa, tf, p).unwrap();
            assert!((back - ctf).abs() <= 1e-8, "ct_from_t(tf) {back} vs {ctf}");
        }
    }
}

/// Skip repository-only checks in crate archives; missing files in present folders still fail.
fn evidence_folders_present(folders: &[&str]) -> bool {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for folder in folders {
        if !root.join(folder).is_dir() {
            eprintln!("{folder} is absent; repository evidence check skipped");
            return false;
        }
    }
    true
}

/// Read repository evidence, without depending on the current working directory.
fn evidence(path: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// Return attached function docs only, excluding module docs and examples of other functions.
fn function_docs(source: &str, name: &str) -> String {
    let marker = format!("\npub fn {name}<");
    let before = source.split_once(&marker).expect("public function").0;
    let mut lines: Vec<_> = before
        .lines()
        .rev()
        .take_while(|line| line.starts_with("///"))
        .collect();
    lines.reverse();
    lines.join("\n")
}

/// Normalize source titles without inventing a locator for an unread source.
fn citation_label(source: &str) -> &str {
    for label in [
        "IAPWS-08",
        "IAPWS-09",
        "IAPWS-06",
        "gsw",
        "Moritz",
        "McDougall",
    ] {
        if source.contains(label) {
            return label;
        }
    }
    assert!(source.contains("TEOS-10") || source.contains("IOC, SCOR"));
    "TEOS-10 manual"
}

/// Check one function's docs against its spec text.
fn check_function_docs(spec: &str, source: &str, name: &str, range_note: &str) {
    let docs = function_docs(source, name);
    assert!(
        docs.replace('`', "").contains(range_note),
        "{name}: spec range note"
    );
    for line in spec.lines() {
        if let Some(citation) = line.trim().strip_prefix("- source: ") {
            let label = citation_label(citation);
            assert!(docs.contains(label), "{name}: source {label}");
        }
    }
    let mut locators = 0;
    for line in spec.lines() {
        if let Some(locator) = line.trim().strip_prefix("locator: ") {
            assert!(
                docs.contains(&format!("locator: {locator}"))
                    || docs.contains(&format!("locator: {}", locator.trim_matches('"'))),
                "{name}: locator"
            );
            locators += 1;
        }
    }
    let reads: Vec<_> = spec
        .lines()
        .filter_map(|line| line.trim().strip_prefix("read: "))
        .collect();
    assert_eq!(reads.len(), locators, "{name}: citation read values");
    for read in ["none", "direct", "via"] {
        assert_eq!(
            docs.matches(&format!("read: {read}")).count(),
            reads.iter().filter(|value| **value == read).count(),
            "{name}: read {read}"
        );
    }
    let citations = docs
        .lines()
        .find(|line| line.starts_with("/// Citations:"))
        .unwrap();
    if reads.iter().all(|read| *read == "none") {
        assert!(
            !citations.contains("DOI")
                && !citations.contains("section ")
                && !citations.contains("page ")
        );
    }
    assert!(docs.contains("f32:"), "{name}: arithmetic rule");
    assert!(docs.contains("Input units:"), "{name}: input units");
    assert!(docs.contains("Result units:"), "{name}: result units");
}

/// Given every spec function, when its attached rustdoc is compared with that spec,
/// then the range note and every citation's source, locator and read value are explicit.
#[test]
fn documentation_matches_every_spec() {
    if !evidence_folders_present(&["spec"]) {
        return;
    }
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("spec");
    let mut checked = std::collections::BTreeSet::new();
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "yaml") {
            continue;
        }
        let spec = std::fs::read_to_string(&path).unwrap();
        let field = |key: &str| {
            spec.lines()
                .find_map(|line| line.strip_prefix(key))
                .expect("spec field")
                .trim()
                .trim_matches('"')
        };
        let source = evidence(&format!("src/{}.rs", field("module:")));
        for name in field("functions:").trim_matches(['[', ']']).split(", ") {
            assert!(checked.insert(name.to_owned()), "duplicate function {name}");
            check_function_docs(&spec, &source, name, field("range_note:"));
        }
    }
    assert_eq!(checked.len(), 91);
    // Reverse inventory: a new public function cannot silently escape the spec-driven check.
    for module in [
        "energy",
        "density",
        "conservative",
        "ct_props",
        "freezing",
        "freezing_air",
        "ice",
        "chemical",
        "stability",
        "salinity",
        "potential",
        "gibbs",
    ] {
        let source = evidence(&format!("src/{module}.rs"));
        for line in source
            .lines()
            .filter_map(|line| line.strip_prefix("pub fn "))
        {
            let name = line.split('<').next().unwrap();
            // A `_u` or `_propagate` form is covered by the spec of its plain function.
            let plain = name
                .strip_suffix("_u")
                .or_else(|| name.strip_suffix("_propagate"))
                .unwrap_or(name);
            assert!(
                checked.contains(name) || checked.contains(plain),
                "{name}: missing from specs"
            );
        }
    }
}

/// D4.15: N^2 of stable (positive) and unstable (negative) pairs equals
/// g^2 * (rho2 - rho1) / dp(Pa) with both densities at the mid pressure; the profile equals
/// the pairwise values for a mixed-sign profile.
#[test]
fn n_squared_both_signs_match_density_difference() {
    use ricemath_teos10::constants::DBAR_TO_PA;
    let g = 9.81;
    let cases = [
        ([34.0, 12.0, 100.0], [35.0, 8.0, 300.0], 1.0),
        ([35.0, 4.0, 100.0], [35.0, 12.0, 300.0], -1.0),
        ([34.0, 8.0, 1000.0], [35.0, 8.0, 1200.0], 1.0),
        ([35.0, 8.0, 1000.0], [34.0, 8.0, 1200.0], -1.0),
    ];
    for (u, l, sign) in cases {
        let n2 = n_squared(u[0], u[1], u[2], l[0], l[1], l[2], g).unwrap();
        assert!(n2 * sign > 0.0, "sign of {n2}");
        let pm = f64::midpoint(u[2], l[2]);
        let dr = rho(l[0], l[1], pm).unwrap() - rho(u[0], u[1], pm).unwrap();
        let want = g * g * dr / ((l[2] - u[2]) * DBAR_TO_PA);
        assert!(
            (n2 - want).abs() <= 1e-2 * want.abs(),
            "n2 {n2} density form {want}"
        );
    }
    let (sa, ct, p) = ([35.0, 34.0, 35.0], [4.0, 12.0, 12.5], [100.0, 300.0, 600.0]);
    let (mut n2, mut pm) = ([0.0; 2], [0.0; 2]);
    n_squared_profile(&sa, &ct, &p, g, &mut n2, &mut pm).unwrap();
    for i in 0..2 {
        let pair = n_squared(sa[i], ct[i], p[i], sa[i + 1], ct[i + 1], p[i + 1], g).unwrap();
        assert!((pair - n2[i]).abs() <= 1e-12 * pair.abs(), "pair {i}");
    }
    assert!(n2[0] < 0.0);
}

/// D4.16: pressure in dbar, derivative per Pa. The isothermal compressibility equals the
/// central difference of `ln(rho_t)` in p divided by `DBAR_TO_PA`. Step 1 dbar: truncation error
/// is far below the 1e-5 relative bound; rounding error is about eps / step.
#[test]
fn pressure_finite_difference_matches_kappa_const_t() {
    use ricemath_teos10::constants::DBAR_TO_PA;
    for (sa, t) in [(35.0, 10.0), (0.5, 2.0), (41.0, 30.0)] {
        for p in [10.0, 1000.0, 6000.0] {
            let h = 1.0;
            let fd = (rho_t(sa, t, p + h).unwrap().ln() - rho_t(sa, t, p - h).unwrap().ln())
                / (2.0 * h * DBAR_TO_PA);
            let k = kappa_const_t(sa, t, p).unwrap();
            assert!(
                (fd - k).abs() <= 1e-5 * k,
                "sa {sa} t {t} p {p}: fd {fd} kappa {k}"
            );
            // Per Pa, not per dbar: the value is of order 4e-10, not 4e-6.
            assert!(k > 1e-10 && k < 1e-9, "unit check {k}");
            assert!(
                kappa_t(sa, t, p).unwrap() < k,
                "isentropic below isothermal"
            );
        }
    }
}

/// D4.17: on the 27-state grid f32 agrees with f64 within `64 * eps(f32) * |value|`.
#[test]
fn f32_agrees_with_f64_on_whole_grid() {
    let names = [
        "rho_t",
        "specvol_t",
        "alpha_wrt_t",
        "beta_const_t",
        "kappa_t",
        "kappa_const_t",
        "sound_speed_t",
        "cp_t",
        "enthalpy_t",
        "pt0_from_t",
        "ct_from_t",
    ];
    let eps = f64::from(f32::EPSILON);
    let mut bad = Vec::new();
    for f in names {
        for sa in [0.5, 20.0, 42.0] {
            for t in [-1.0, 10.0, 39.0] {
                for p in [0.0, 4321.0, 10000.0] {
                    let y64 = call::<f64>(f, "", &[sa, t, p]).unwrap().unwrap();
                    let a32 = [f32::from_f64(sa), f32::from_f64(t), f32::from_f64(p)];
                    let y32 = call::<f32>(f, "", &a32).unwrap().unwrap();
                    let scale = y64.abs().max(1.0e-30);
                    if (f64::from(y32) - y64).abs() > 64.0 * eps * scale {
                        bad.push(format!("{f} {sa} {t} {p}: {y32} vs {y64}"));
                    }
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} outside bound:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// Given cancellation-sensitive energy functions, when their public docs are read,
/// then they promise the same one-rounding rule that the energy tests exercise.
#[test]
fn documentation_energy_f32_rule() {
    let source = evidence("src/energy.rs");
    for name in ["enthalpy_t", "internal_energy_t"] {
        let docs = function_docs(&source, name);
        assert!(
            docs.contains("f64 accumulation followed by one rounding to f32"),
            "{name}"
        );
        assert!(
            docs.contains("f32 inputs are converted exactly to f64"),
            "{name}"
        );
    }
}

/// Stale PLAN statements must stay in PLAN and be recorded in the report.
fn plan_staleness_recorded(report: &str) {
    let plan = evidence("PLAN.md")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for stale in [
        "the Python package and calculator pages",
        "gravity from latitude",
        "ice-seawater equilibrium (melting, frazil)",
        "no code exists",
    ] {
        assert!(plan.contains(stale));
        assert!(
            report.contains(stale),
            "unrecorded stale PLAN text: {stale}"
        );
    }
}

/// Given README and binding-guide claims, when compared with declaration inventories,
/// then stale counts and narrower binding surfaces are identified in the audit report.
#[test]
fn documentation_binding_inventory_evidence() {
    use std::collections::BTreeSet;

    if !evidence_folders_present(&["docs/sverif", "capi", "wasm"]) {
        return;
    }
    let header = evidence("capi/include/ricemath_teos10.h");
    let all: BTreeSet<_> = header
        .lines()
        .filter_map(|line| line.strip_prefix("int32_t rm_teos10_"))
        .filter_map(|line| line.split_once('(').map(|(name, _)| name))
        .collect();
    // The ratio and i64 forms come with their own pages; count a name as a form
    // only when its plain function exists.
    let c_names: BTreeSet<_> = all
        .iter()
        .copied()
        .filter(|name| {
            let plain = name
                .strip_suffix("_ratio")
                .or_else(|| name.strip_suffix("_i64"));
            !name.ends_with("_f32")
                && *name != "error_kind"
                && !plain.is_some_and(|p| all.contains(p))
        })
        .collect();
    assert_eq!(c_names.len(), 98);
    let wasm = evidence("wasm/src/lib.rs");
    let table = wasm
        .split_once("table! {")
        .unwrap()
        .1
        .split_once("\n}")
        .unwrap()
        .0;
    let wasm_names: BTreeSet<_> = table
        .lines()
        .filter_map(|line| line.split_once("c\"").map(|(_, rest)| rest))
        .map(|rest| rest.split('"').next().unwrap())
        .collect();
    assert_eq!(wasm_names.len(), 93);
    assert!(wasm_names.is_subset(&c_names));
    let python_guide = evidence("docs/python.md");
    let python_names: BTreeSet<_> = python_guide
        .lines()
        .filter(|line| line.starts_with("| `"))
        .filter_map(|line| line.split_once("`rm_teos10_").map(|(_, rest)| rest))
        .map(|rest| rest.split('`').next().unwrap())
        .collect();
    assert_eq!(python_names.len(), 88);
    assert!(python_names.is_subset(&c_names));
    let report = evidence("docs/sverif/report.md");
    for claim in [
        "98 C functions",
        "93 Wasm functions",
        "88 documented Python functions",
    ] {
        assert!(
            report.contains(claim),
            "missing inventory evidence: {claim}"
        );
    }
    // The root README is outside this task's editable documentation surface.
    let claim = "all 38 C-library functions";
    assert!(evidence("README.md").contains(claim));
    assert!(report.contains("README.md") && report.contains(claim));
    for guide in ["docs/wasm.md", "docs/go.md"] {
        let page = evidence(guide);
        assert!(!page.contains("38 C") && !page.contains("38 functions"));
    }
    plan_staleness_recorded(&report);
    // The Go guide's full public Rust inventory is separate from its narrower cgo claim.
    let go_guide = evidence("docs/go.md");
    for name in &c_names {
        assert!(
            go_guide.contains(&format!("`{name}`")),
            "Go guide omits {name}"
        );
    }
}
