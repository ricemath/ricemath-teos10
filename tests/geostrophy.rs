//! Geostrophic and frazil functions against mpmath values (`tools/oracle/gen_geo_frazil.py`).

use ricemath_teos10::Error;
use ricemath_teos10::frazil::{
    frazil_properties, frazil_properties_potential, frazil_ratios_adiabatic,
};
use ricemath_teos10::geostrophy::{
    coriolis, geo_strf_dyn_height_trapz, geo_strf_montgomery_trapz, geostrophic_velocity,
};

fn rows(key: &str) -> Vec<Vec<f64>> {
    let found: Vec<Vec<f64>> = include_str!("data/geo_frazil.tsv")
        .lines()
        .filter_map(|line| line.strip_prefix(key)?.strip_prefix('\t'))
        .map(|rest| rest.split('\t').map(|v| v.parse().unwrap()).collect())
        .collect();
    assert!(!found.is_empty(), "no rows for {key}");
    found
}

fn near(got: f64, want: f64, rel: f64) {
    assert!(
        (got - want).abs() <= rel * want.abs().max(1e-12),
        "got {got:e}, want {want:e}"
    );
}

#[test]
fn profile_matches_mpmath() {
    // Given a profile, when integrated, then height and Montgomery match mpmath.
    let data = rows("geo_strf_dyn_height_trapz");
    let column = |i: usize| data.iter().map(|r| r[i]).collect::<Vec<_>>();
    let (sa, ct, p) = (column(0), column(1), column(2));
    let mut height = vec![0.0; sa.len()];
    let mut montgomery = vec![0.0; sa.len()];
    geo_strf_dyn_height_trapz(&sa, &ct, &p, 1000.0, &mut height).unwrap();
    geo_strf_montgomery_trapz(&sa, &ct, &p, 1000.0, &mut montgomery).unwrap();
    for (i, row) in data.iter().enumerate() {
        near(height[i], row[3], 1e-9);
        near(montgomery[i], row[4], 1e-9);
    }
}

#[test]
fn profile_rejects_bad_input() {
    // Given bad profiles, when integrated, then the argument is named.
    let name = |sa: &[f64], p: &[f64], p_ref: f64| {
        let mut out = [0.0; 2];
        match geo_strf_dyn_height_trapz(sa, &[5.0, 5.0], p, p_ref, &mut out) {
            Err(Error::InvalidInput { name, .. }) => name,
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(name(&[35.0], &[0.0, 10.0], 0.0), "sa");
    assert_eq!(name(&[35.0, 35.0], &[10.0, 10.0], 10.0), "p");
    assert_eq!(name(&[35.0, 35.0], &[0.0, 10.0], 11.0), "p_ref");
}

#[test]
fn coriolis_and_velocity() {
    // Given latitudes, when f is computed, then it matches mpmath and drives the velocity.
    for row in rows("coriolis") {
        near(coriolis(row[0]).unwrap(), row[1], 1e-14);
        let v = geostrophic_velocity(1.0, 3.0, 5.0e4, row[0]).unwrap();
        near(v, 2.0 / (row[1] * 5.0e4), 1e-14);
    }
    assert!(coriolis(91.0_f64).is_err());
    assert!(geostrophic_velocity(0.0_f64, 1.0, 1.0, 0.0).is_err());
    assert!(geostrophic_velocity(0.0_f64, 1.0, 0.0, 10.0).is_err());
}

#[test]
fn frazil_properties_match_mpmath() {
    // Given bulk salt and enthalpy, when solved, then the chosen final state returns.
    for (key, potential) in [
        ("frazil_properties", false),
        ("frazil_properties_potential", true),
    ] {
        for r in rows(key) {
            let solve = if potential {
                frazil_properties_potential
            } else {
                frazil_properties
            };
            let (sa, ct, w) = solve(r[0], r[1], r[2]).unwrap();
            near(sa, r[3], 1e-9);
            near(ct, r[4], 1e-9);
            near(w, r[5], 1e-8);
        }
    }
}

#[test]
fn frazil_ratios_match_mpmath() {
    // Given a state with ice, when rates are computed, then they match the entropy curve.
    for r in rows("frazil_ratios_adiabatic") {
        let (ratio, dsa_dp, dct_dp) = frazil_ratios_adiabatic(r[0], r[1], r[2]).unwrap();
        near(ratio, r[3], 1e-8);
        near(dsa_dp, r[4], 1e-8);
        near(dct_dp, r[5], 1e-8);
    }
}

#[test]
fn warm_mixture_has_no_ice_and_f32_is_near() {
    // Given warm water, when solved, then there is no ice; f32 follows f64.
    let (sa, ct, w) = frazil_properties(35.0_f64, 40_000.0, 0.0).unwrap();
    assert!((sa - 35.0).abs() < 1e-12 && ct > 9.0 && w.abs() < 1e-15);
    let (_, ct, w) =
        frazil_properties_potential(35.0_f64, 10.0 * ricemath_teos10::constants::CP0, 0.0).unwrap();
    assert!((ct - 10.0).abs() < 1e-6 && w.abs() < 1e-15);
    let (_, _, single) = frazil_properties(35.0_f32, -20_000.0, 100.0).unwrap();
    let (_, _, double) = frazil_properties(35.0_f64, -20_000.0, 100.0).unwrap();
    assert!((f64::from(single) - double).abs() < 1e-4);
    assert!(frazil_properties(0.0_f64, 0.0, 0.0).is_err());
    assert!(frazil_ratios_adiabatic(35.0_f64, 0.0, 1.0).is_err());
}
