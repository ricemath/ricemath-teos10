//! Edge inputs in every numeric argument: errors or values without NaN, never panics.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_teos10 as teos;
use std::panic::catch_unwind;

const SPECIAL: [f64; 17] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
    1.401_298_464_324_817e-45,
    -1.401_298_464_324_817e-45,
    1.175_494_350_822_287_5e-38,
    3.402_823_466_385_288_6e38,
    -3.402_823_466_385_288_6e38,
];

/// Runs a call and names the inputs on panic or successful NaN.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts special values in each argument alone and each pair simultaneously.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

/// Repeats each scalar sweep with both floating point implementations.
macro_rules! scalar_sweep {
    ($name:expr, $good:expr, |$v:ident| $call:expr) => {{
        sweep($name, $good, |$v| $call);
        sweep($name, $good, |v| {
            let $v = v.map(<f32 as teos::Float>::from_f64);
            $call
        });
    }};
}

#[test]
fn chemical_edges() {
    scalar_sweep!("chem_potential_water_t", [35.0, 10.0, 0.0], |v| {
        teos::chemical::chem_potential_water_t(v[0], v[1], v[2])
    });
    scalar_sweep!("chem_potential_relative_t", [35.0, 10.0, 0.0], |v| {
        teos::chemical::chem_potential_relative_t(v[0], v[1], v[2])
    });
    scalar_sweep!("dilution_coefficient_t", [35.0, 10.0, 0.0], |v| {
        teos::chemical::dilution_coefficient_t(v[0], v[1], v[2])
    });
}

#[test]
fn conservative_edges() {
    scalar_sweep!("entropy_from_pt", [35.0, 10.0], |v| {
        teos::conservative::entropy_from_pt(v[0], v[1])
    });
    scalar_sweep!("pt_from_entropy", [35.0, 100.0], |v| {
        teos::conservative::pt_from_entropy(v[0], v[1])
    });
    scalar_sweep!("entropy_from_ct", [35.0, 10.0], |v| {
        teos::conservative::entropy_from_ct(v[0], v[1])
    });
    scalar_sweep!("ct_from_entropy", [35.0, 100.0], |v| {
        teos::conservative::ct_from_entropy(v[0], v[1])
    });
    scalar_sweep!("pot_enthalpy_from_pt", [35.0, 10.0], |v| {
        teos::conservative::pot_enthalpy_from_pt(v[0], v[1])
    });
    scalar_sweep!("ct_from_pt", [35.0, 10.0], |v| {
        teos::conservative::ct_from_pt(v[0], v[1])
    });
    scalar_sweep!("pt_from_ct", [35.0, 10.0], |v| {
        teos::conservative::pt_from_ct(v[0], v[1])
    });
    scalar_sweep!("ct_from_t", [35.0, 10.0, 0.0], |v| {
        teos::conservative::ct_from_t(v[0], v[1], v[2])
    });
    scalar_sweep!("t_from_ct", [35.0, 10.0, 0.0], |v| {
        teos::conservative::t_from_ct(v[0], v[1], v[2])
    });
    scalar_sweep!("ct_first_derivatives", [35.0, 10.0], |v| {
        teos::conservative::ct_first_derivatives(v[0], v[1])
    });
    scalar_sweep!("ct_first_derivatives_wrt_t", [35.0, 10.0, 0.0], |v| {
        teos::conservative::ct_first_derivatives_wrt_t(v[0], v[1], v[2])
    });
    scalar_sweep!("pt_first_derivatives", [35.0, 10.0], |v| {
        teos::conservative::pt_first_derivatives(v[0], v[1])
    });
    scalar_sweep!("ct_from_enthalpy", [35.0, 40000.0, 0.0], |v| {
        teos::conservative::ct_from_enthalpy(v[0], v[1], v[2])
    });
}

#[test]
fn ct_props_edges() {
    scalar_sweep!("rho", [35.0, 10.0, 0.0], |v| teos::ct_props::rho(
        v[0], v[1], v[2]
    ));
    scalar_sweep!("specvol", [35.0, 10.0, 0.0], |v| teos::ct_props::specvol(
        v[0], v[1], v[2]
    ));
    scalar_sweep!("alpha", [35.0, 10.0, 0.0], |v| teos::ct_props::alpha(
        v[0], v[1], v[2]
    ));
    scalar_sweep!("beta", [35.0, 10.0, 0.0], |v| teos::ct_props::beta(
        v[0], v[1], v[2]
    ));
    scalar_sweep!("sound_speed", [35.0, 10.0, 0.0], |v| {
        teos::ct_props::sound_speed(v[0], v[1], v[2])
    });
    scalar_sweep!("sigma0", [35.0, 10.0], |v| teos::ct_props::sigma0(
        v[0], v[1]
    ));
    scalar_sweep!("sigma1", [35.0, 10.0], |v| teos::ct_props::sigma1(
        v[0], v[1]
    ));
    scalar_sweep!("sigma2", [35.0, 10.0], |v| teos::ct_props::sigma2(
        v[0], v[1]
    ));
    scalar_sweep!("sigma3", [35.0, 10.0], |v| teos::ct_props::sigma3(
        v[0], v[1]
    ));
    scalar_sweep!("sigma4", [35.0, 10.0], |v| teos::ct_props::sigma4(
        v[0], v[1]
    ));
    scalar_sweep!("enthalpy", [35.0, 10.0, 0.0], |v| teos::ct_props::enthalpy(
        v[0], v[1], v[2]
    ));
    scalar_sweep!("internal_energy", [35.0, 10.0, 0.0], |v| {
        teos::ct_props::internal_energy(v[0], v[1], v[2])
    });
    scalar_sweep!("kappa", [35.0, 10.0, 0.0], |v| teos::ct_props::kappa(
        v[0], v[1], v[2]
    ));
    scalar_sweep!("alpha_on_beta", [35.0, 10.0, 0.0], |v| {
        teos::ct_props::alpha_on_beta(v[0], v[1], v[2])
    });
    scalar_sweep!("specvol_anom_standard", [35.0, 10.0, 0.0], |v| {
        teos::ct_props::specvol_anom_standard(v[0], v[1], v[2])
    });
    scalar_sweep!("dynamic_enthalpy", [35.0, 10.0, 0.0], |v| {
        teos::ct_props::dynamic_enthalpy(v[0], v[1], v[2])
    });
    scalar_sweep!("sa_from_rho", [1026.0, 10.0, 0.0], |v| {
        teos::ct_props::sa_from_rho(v[0], v[1], v[2])
    });
    scalar_sweep!("ct_maxdensity", [5.0, 0.0], |v| {
        teos::ct_props::ct_maxdensity(v[0], v[1])
    });
}

#[test]
fn density_edges() {
    scalar_sweep!("rho_t", [35.0, 10.0, 0.0], |v| teos::density::rho_t(
        v[0], v[1], v[2]
    ));
    scalar_sweep!(
        "specvol_t",
        [35.0, 10.0, 0.0],
        |v| teos::density::specvol_t(v[0], v[1], v[2])
    );
    scalar_sweep!("alpha_wrt_t", [35.0, 10.0, 0.0], |v| {
        teos::density::alpha_wrt_t(v[0], v[1], v[2])
    });
    scalar_sweep!("beta_const_t", [35.0, 10.0, 0.0], |v| {
        teos::density::beta_const_t(v[0], v[1], v[2])
    });
    scalar_sweep!("kappa_t", [35.0, 10.0, 0.0], |v| teos::density::kappa_t(
        v[0], v[1], v[2]
    ));
    scalar_sweep!("kappa_const_t", [35.0, 10.0, 0.0], |v| {
        teos::density::kappa_const_t(v[0], v[1], v[2])
    });
    scalar_sweep!("sound_speed_t", [35.0, 10.0, 0.0], |v| {
        teos::density::sound_speed_t(v[0], v[1], v[2])
    });
}

#[test]
fn energy_edges() {
    scalar_sweep!("entropy_t", [35.0, 10.0, 0.0], |v| teos::energy::entropy_t(
        v[0], v[1], v[2]
    ));
    scalar_sweep!("enthalpy_t", [35.0, 10.0, 0.0], |v| {
        teos::energy::enthalpy_t(v[0], v[1], v[2])
    });
    scalar_sweep!("internal_energy_t", [35.0, 10.0, 0.0], |v| {
        teos::energy::internal_energy_t(v[0], v[1], v[2])
    });
    scalar_sweep!("cp_t", [35.0, 10.0, 0.0], |v| teos::energy::cp_t(
        v[0], v[1], v[2]
    ));
}

#[test]
fn frazil_edges() {
    scalar_sweep!("frazil_ratios_adiabatic", [35.0, 0.0, 0.1], |v| {
        teos::frazil::frazil_ratios_adiabatic(v[0], v[1], v[2])
    });
    scalar_sweep!("frazil_properties", [35.0, 100_000.0, 0.0], |v| {
        teos::frazil::frazil_properties(v[0], v[1], v[2])
    });
    scalar_sweep!("frazil_properties_potential", [35.0, 100_000.0, 0.0], |v| {
        teos::frazil::frazil_properties_potential(v[0], v[1], v[2])
    });
}

#[test]
fn freezing_edges() {
    scalar_sweep!("t_freezing", [35.0, 0.0], |v| teos::freezing::t_freezing(
        v[0], v[1]
    ));
    scalar_sweep!("ct_freezing", [35.0, 0.0], |v| teos::freezing::ct_freezing(
        v[0], v[1]
    ));
    scalar_sweep!("t_freezing_dsa", [35.0, 0.0], |v| {
        teos::freezing::t_freezing_dsa(v[0], v[1])
    });
    scalar_sweep!("t_freezing_dp", [35.0, 0.0], |v| {
        teos::freezing::t_freezing_dp(v[0], v[1])
    });
    scalar_sweep!("latentheat_melting", [35.0, 0.0], |v| {
        teos::freezing::latentheat_melting(v[0], v[1])
    });
    scalar_sweep!("sa_freezing_from_t", [-2.0, 0.0], |v| {
        teos::freezing::sa_freezing_from_t(v[0], v[1])
    });
    scalar_sweep!("melting_ice_sa_ct_ratio", [35.0, 10.0, 0.0, -10.0], |v| {
        teos::freezing::melting_ice_sa_ct_ratio(v[0], v[1], v[2], v[3])
    });
    scalar_sweep!("melting_ice_equilibrium_sa_ct_ratio", [35.0, 100.0], |v| {
        teos::freezing::melting_ice_equilibrium_sa_ct_ratio(v[0], v[1])
    });
    scalar_sweep!(
        "melting_ice_into_seawater",
        [35.0, 10.0, 0.0, 0.1, -10.0],
        |v| teos::freezing::melting_ice_into_seawater(v[0], v[1], v[2], v[3], v[4])
    );
    scalar_sweep!("ct_freezing_first_derivatives", [35.0, 0.0], |v| {
        teos::freezing::ct_freezing_first_derivatives(v[0], v[1])
    });
    scalar_sweep!("sa_freezing_from_ct", [-2.0, 0.0], |v| {
        teos::freezing::sa_freezing_from_ct(v[0], v[1])
    });
    scalar_sweep!("pressure_freezing_ct", [35.0, -2.1], |v| {
        teos::freezing::pressure_freezing_ct(v[0], v[1])
    });
    scalar_sweep!("pot_enthalpy_ice_freezing", [35.0, 0.0], |v| {
        teos::freezing::pot_enthalpy_ice_freezing(v[0], v[1])
    });
}

#[test]
fn freezing_air_edges() {
    scalar_sweep!("t_freezing_air", [35.0, 0.0, 1.0], |v| {
        teos::freezing_air::t_freezing_air(v[0], v[1], v[2])
    });
    scalar_sweep!("ct_freezing_air", [35.0, 0.0, 1.0], |v| {
        teos::freezing_air::ct_freezing_air(v[0], v[1], v[2])
    });
}

#[test]
fn geostrophy_edges() {
    scalar_sweep!("coriolis", [30.0], |v| teos::geostrophy::coriolis(v[0]));
    scalar_sweep!("geostrophic_velocity", [10.0, 11.0, 10000.0, 30.0], |v| {
        teos::geostrophy::geostrophic_velocity(v[0], v[1], v[2], v[3])
    });
}

#[test]
fn ice_edges() {
    scalar_sweep!("rho_ice", [-10.0, 0.0], |v| teos::ice::rho_ice(v[0], v[1]));
    scalar_sweep!("entropy_ice", [-10.0, 0.0], |v| teos::ice::entropy_ice(
        v[0], v[1]
    ));
    scalar_sweep!("enthalpy_ice", [-10.0, 0.0], |v| teos::ice::enthalpy_ice(
        v[0], v[1]
    ));
    scalar_sweep!("internal_energy_ice", [-10.0, 0.0], |v| {
        teos::ice::internal_energy_ice(v[0], v[1])
    });
    scalar_sweep!("cp_ice", [-10.0, 0.0], |v| teos::ice::cp_ice(v[0], v[1]));
    scalar_sweep!("specvol_ice", [-10.0, 0.0], |v| teos::ice::specvol_ice(
        v[0], v[1]
    ));
    scalar_sweep!("alpha_wrt_t_ice", [-10.0, 0.0], |v| {
        teos::ice::alpha_wrt_t_ice(v[0], v[1])
    });
    scalar_sweep!("kappa_t_ice", [-10.0, 0.0], |v| teos::ice::kappa_t_ice(
        v[0], v[1]
    ));
    scalar_sweep!("pt0_from_t_ice", [-10.0, 0.0], |v| {
        teos::ice::pt0_from_t_ice(v[0], v[1])
    });
    scalar_sweep!("kappa_ice", [-10.0, 0.0], |v| teos::ice::kappa_ice(
        v[0], v[1]
    ));
    scalar_sweep!("sound_speed_ice", [-10.0, 0.0], |v| {
        teos::ice::sound_speed_ice(v[0], v[1])
    });
    scalar_sweep!("adiabatic_lapse_rate_ice", [-10.0, 0.0], |v| {
        teos::ice::adiabatic_lapse_rate_ice(v[0], v[1])
    });
    scalar_sweep!("pressure_coefficient_ice", [-10.0, 0.0], |v| {
        teos::ice::pressure_coefficient_ice(v[0], v[1])
    });
    scalar_sweep!("helmholtz_energy_ice", [-10.0, 0.0], |v| {
        teos::ice::helmholtz_energy_ice(v[0], v[1])
    });
    scalar_sweep!("chem_potential_water_ice", [-10.0, 0.0], |v| {
        teos::ice::chem_potential_water_ice(v[0], v[1])
    });
    scalar_sweep!("pt_from_t_ice", [-10.0, 0.0, 0.0], |v| {
        teos::ice::pt_from_t_ice(v[0], v[1], v[2])
    });
    scalar_sweep!("t_from_pt0_ice", [-10.0, 0.0], |v| {
        teos::ice::t_from_pt0_ice(v[0], v[1])
    });
}

#[test]
fn potential_edges() {
    scalar_sweep!("pt_from_t", [35.0, 10.0, 0.0, 0.0], |v| {
        teos::potential::pt_from_t(v[0], v[1], v[2], v[3])
    });
    scalar_sweep!("pt0_from_t", [35.0, 10.0, 0.0], |v| {
        teos::potential::pt0_from_t(v[0], v[1], v[2])
    });
}

#[test]
fn salinity_edges() {
    scalar_sweep!("sr_from_sp", [35.0], |v| teos::salinity::sr_from_sp(v[0]));
    scalar_sweep!("sp_from_sr", [35.0], |v| teos::salinity::sp_from_sr(v[0]));
    scalar_sweep!("sa_from_sp", [35.0, 0.005], |v| teos::salinity::sa_from_sp(
        v[0], v[1]
    ));
    scalar_sweep!("sp_from_sa", [35.0, 0.005], |v| teos::salinity::sp_from_sa(
        v[0], v[1]
    ));
}

#[test]
fn stability_edges() {
    scalar_sweep!("n_squared", [35.0, 10.0, 0.0, 35.5, 9.0, 100.0, 9.8], |v| {
        teos::stability::n_squared(v[0], v[1], v[2], v[3], v[4], v[5], v[6])
    });
    scalar_sweep!("turner_angle", [35.0, 10.0, 0.0, 35.5, 9.0, 100.0], |v| {
        teos::stability::turner_angle(v[0], v[1], v[2], v[3], v[4], v[5])
    });
    scalar_sweep!(
        "stability_ratio",
        [35.0, 10.0, 0.0, 35.5, 9.0, 100.0],
        |v| teos::stability::stability_ratio(v[0], v[1], v[2], v[3], v[4], v[5])
    );
    scalar_sweep!("grav", [30.0, -100.0], |v| teos::stability::grav(
        v[0], v[1]
    ));
}

#[test]
fn gibbs_edges_and_orders() {
    for ns in [0, 1, 2, u32::MAX] {
        for nt in [0, 1, 2, u32::MAX] {
            for np in [0, 1, 2, u32::MAX] {
                run("gibbs", &[], || teos::gibbs(ns, nt, np, 35.0, 10.0, 0.0));
            }
        }
    }
    for ns in 0..=2 {
        for nt in 0..=2 - ns {
            for np in 0..=2 - ns - nt {
                scalar_sweep!("gibbs", [35.0, 10.0, 0.0], |v| teos::gibbs(
                    ns, nt, np, v[0], v[1], v[2]
                ));
            }
        }
    }
    for nt in [0, 1, 2, u32::MAX] {
        for np in [0, 1, 2, u32::MAX] {
            run("gibbs_ice", &[], || teos::gibbs_ice(nt, np, -10.0, 0.0));
        }
    }
    for nt in 0..=2 {
        for np in 0..=2 - nt {
            scalar_sweep!("gibbs_ice", [-10.0, 0.0], |v| teos::gibbs_ice(
                nt, np, v[0], v[1]
            ));
        }
    }
}

#[test]
fn profile_edges() {
    scalar_sweep!(
        "n_squared_profile",
        [35.0, 10.0, 0.0, 35.5, 9.0, 100.0, 9.8],
        |v| {
            let [s, c, p, s2, c2, p2, g] = v;
            let (mut n, mut mid) = ([0.0], [0.0]);
            teos::stability::n_squared_profile(&[s, s2], &[c, c2], &[p, p2], g, &mut n, &mut mid)
                .map(|()| (n, mid))
        }
    );
    scalar_sweep!("turner_profile", [35.0, 10.0, 0.0, 35.5, 9.0, 100.0], |v| {
        let [s, c, p, s2, c2, p2] = v;
        let (mut tu, mut ratio, mut mid) = ([0.0], [0.0], [0.0]);
        teos::stability::turner_profile(&[s, s2], &[c, c2], &[p, p2], &mut tu, &mut ratio, &mut mid)
            .map(|()| (tu, ratio, mid))
    });
    scalar_sweep!(
        "geo_strf_dyn_height_trapz",
        [35.0, 10.0, 0.0, 35.5, 9.0, 100.0, 0.0],
        |v| {
            let [s, c, p, s2, c2, p2, reference] = v;
            let mut out = [0.0; 2];
            teos::geostrophy::geo_strf_dyn_height_trapz(
                &[s, s2],
                &[c, c2],
                &[p, p2],
                reference,
                &mut out,
            )
            .map(|()| out)
        }
    );
    scalar_sweep!(
        "geo_strf_montgomery_trapz",
        [35.0, 10.0, 0.0, 35.5, 9.0, 100.0, 0.0],
        |v| {
            let [s, c, p, s2, c2, p2, reference] = v;
            let mut out = [0.0; 2];
            teos::geostrophy::geo_strf_montgomery_trapz(
                &[s, s2],
                &[c, c2],
                &[p, p2],
                reference,
                &mut out,
            )
            .map(|()| out)
        }
    );
}

#[test]
fn empty_and_wrong_profile_lengths() {
    // Each argument length changes independently from an otherwise valid two-bottle profile.
    for slot in 0..6 {
        for bad in [0, 3] {
            let mut lengths = [2, 2, 2, 1, 1, 1];
            lengths[slot] = bad;
            let [s, c, p, a, b, d] = lengths;
            let sa = &vec![35.0; s];
            let ct = &vec![10.0; c];
            let pressure: Vec<f64> = (0..p)
                .map(|i| f64::from(u32::try_from(i).unwrap()) * 100.0)
                .collect();
            if slot < 5 {
                run("n_squared_profile", &[], || {
                    let result = teos::stability::n_squared_profile(
                        sa,
                        ct,
                        &pressure,
                        9.8,
                        &mut vec![0.0; a],
                        &mut vec![0.0; b],
                    );
                    assert!(result.is_err(), "n_squared_profile accepted {lengths:?}");
                    result
                });
            }
            run("turner_profile", &[], || {
                let result = teos::stability::turner_profile(
                    sa,
                    ct,
                    &pressure,
                    &mut vec![0.0; a],
                    &mut vec![0.0; b],
                    &mut vec![0.0; d],
                );
                assert!(result.is_err(), "turner_profile accepted {lengths:?}");
                result
            });
        }
    }
    for slot in 0..4 {
        for bad in [0, 1, 3] {
            let mut lengths = [2; 4];
            lengths[slot] = bad;
            let [s, c, p, out] = lengths;
            let sa = &vec![35.0; s];
            let ct = &vec![10.0; c];
            let pressure: Vec<f64> = (0..p)
                .map(|i| f64::from(u32::try_from(i).unwrap()) * 100.0)
                .collect();
            run("geo_strf_dyn_height_trapz", &[], || {
                let result = teos::geostrophy::geo_strf_dyn_height_trapz(
                    sa,
                    ct,
                    &pressure,
                    0.0,
                    &mut vec![0.0; out],
                );
                assert!(
                    result.is_err(),
                    "geo_strf_dyn_height_trapz accepted {lengths:?}"
                );
                result
            });
            run("geo_strf_montgomery_trapz", &[], || {
                let result = teos::geostrophy::geo_strf_montgomery_trapz(
                    sa,
                    ct,
                    &pressure,
                    0.0,
                    &mut vec![0.0; out],
                );
                assert!(
                    result.is_err(),
                    "geo_strf_montgomery_trapz accepted {lengths:?}"
                );
                result
            });
        }
    }
}

#[test]
fn integer_metadata_edges() {
    for id in [0, 1, u32::MAX] {
        let result = catch_unwind(|| teos::bulk::function_info(id));
        assert!(result.is_ok(), "function_info panicked for {id}");
    }
}

// not here: batch_kernel: kernel selector gives text; tested in tests/batch.rs
// not here: error_kind: C status decoder has exact integer tests in capi/tests/smoke.c
// not here: error_kind_name: C status decoder gives text; tested in capi/tests/smoke.c
// not here: version: C version accessor gives text; tested in capi/tests/smoke.c
// not here: note_text: C uncertainty note accessor gives text; tested in capi/tests/uncertain_abi.rs
// not here: status_code: error enum conversion gives exact integers; tested in tests/bulk.rs
// not here: function_count: metadata count has no numeric inputs; tested in tests/bulk.rs
// not here: function_id: metadata lookup accepts text; tested in tests/bulk.rs
// not here: function_info: metadata lookup returns descriptors; tested in tests/bulk.rs
// not here: call_batch: column dispatcher delegates to scalar functions; tested in tests/bulk.rs
// not here: call_batch_stats: statistics dispatcher delegates to scalar functions; tested in tests/bulk_stats.rs
// not here: bulk_call: C column dispatcher delegates to scalar functions; tested in capi/tests/bulk.rs
// not here: bulk_call_stats: C statistics dispatcher; tested in capi/tests/bulk_stats.rs
// not here: bulk_function_id: C metadata lookup accepts text; tested in capi/tests/bulk.rs
// not here: bulk_input_count: C metadata lookup gives exact integers; tested in capi/tests/bulk.rs
// not here: bulk_output_count: C metadata lookup gives exact integers; tested in capi/tests/bulk.rs
// not here: bulk_stats_merge: C accumulator helper; tested in capi/tests/bulk_stats.rs
// not here: bulk_stats_size: C buffer size helper gives exact integers; tested in capi/tests/bulk_stats.rs
// not here: bulk_summary_merge: C summary helper; tested in capi/tests/bulk_stats.rs
