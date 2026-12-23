//! Part 5 of the uncertain forms: `ct_props` and `freezing`. Each gradient is checked against a
//! central difference of the plain function (a test-only route), the value bits against the plain
//! result, and the all-exact and the bad-input cases.

use ricemath_teos10::Error;
use ricemath_teos10::ct_props as c;
use ricemath_teos10::freezing as f;
use ricemath_teos10::uncertain::{Measured, Propagated, UncertainError};

fn central<const N: usize>(
    plain: &dyn Fn([f64; N]) -> Result<f64, Error>,
    x: [f64; N],
    i: usize,
    h: f64,
) -> f64 {
    let (mut a, mut b) = (x, x);
    a[i] += h;
    b[i] -= h;
    (plain(a).unwrap() - plain(b).unwrap()) / (2.0 * h)
}

fn check<const N: usize>(
    name: &str,
    plain: &dyn Fn([f64; N]) -> Result<f64, Error>,
    x: [f64; N],
    steps: [f64; N],
    gradient: [f64; N],
) {
    for i in 0..N {
        let fd = central(plain, x, i, steps[i]);
        let tol = 2e-5 * (fd.abs() + gradient[i].abs()) + 1e-12;
        assert!(
            (fd - gradient[i]).abs() <= tol,
            "{name} input {i}: gradient {} difference {fd}",
            gradient[i]
        );
    }
}

#[test]
fn ct_props_gradients_agree_with_differences() {
    let x: [f64; 3] = [35.0, 10.0, 1000.0];
    let st = [1e-3, 1e-3, 1.0];
    let (kappa, aob, anom, dyn_h) = (
        c::kappa_propagate,
        c::alpha_on_beta_propagate,
        c::specvol_anom_standard_propagate,
        c::dynamic_enthalpy_propagate,
    );
    type F3 = fn(f64, f64, f64) -> Result<f64, Error>;
    let cases: [(&str, Propagated<f64, 3>, F3); 4] = [
        (
            "kappa",
            kappa(x, [0.01, 0.01, 1.0], None).unwrap(),
            c::kappa::<f64>,
        ),
        (
            "alpha_on_beta",
            aob(x, [0.01, 0.01, 1.0], None).unwrap(),
            c::alpha_on_beta::<f64>,
        ),
        (
            "specvol_anom_standard",
            anom(x, [0.01, 0.01, 1.0], None).unwrap(),
            c::specvol_anom_standard::<f64>,
        ),
        (
            "dynamic_enthalpy",
            dyn_h(x, [0.01, 0.01, 1.0], None).unwrap(),
            c::dynamic_enthalpy::<f64>,
        ),
    ];
    for (name, r, p) in cases {
        assert_eq!(
            r.output.value.to_bits(),
            p(x[0], x[1], x[2]).unwrap().to_bits(),
            "{name}"
        );
        check(name, &|v| p(v[0], v[1], v[2]), x, st, r.gradient);
    }
}

#[test]
fn implicit_roots_have_implicit_slopes() {
    let rho = c::rho(35.0_f64, 10.0, 1000.0).unwrap();
    let x = [rho, 10.0, 1000.0];
    let r = c::sa_from_rho_propagate(x, [0.01, 0.01, 1.0], None).unwrap();
    assert_eq!(
        r.output.value.to_bits(),
        c::sa_from_rho(x[0], x[1], x[2]).unwrap().to_bits()
    );
    check(
        "sa_from_rho",
        &|v| c::sa_from_rho(v[0], v[1], v[2]),
        x,
        [1e-4, 1e-3, 1.0],
        r.gradient,
    );
    let y: [f64; 2] = [10.0, 1000.0];
    let r = c::ct_maxdensity_propagate(y, [0.01, 1.0], None).unwrap();
    assert_eq!(
        r.output.value.to_bits(),
        c::ct_maxdensity(10.0_f64, 1000.0).unwrap().to_bits()
    );
    check(
        "ct_maxdensity",
        &|v| c::ct_maxdensity(v[0], v[1]),
        y,
        [1e-3, 1.0],
        r.gradient,
    );
}

#[test]
fn freezing_gradients_agree_with_differences() {
    let x: [f64; 2] = [35.0, 1000.0];
    let st = [1e-3, 1.0];
    type F = fn(f64, f64) -> Result<f64, Error>;
    let cases: [(&str, Propagated<f64, 2>, F); 6] = [
        (
            "t_freezing",
            f::t_freezing_propagate(x, [0.01, 1.0], None).unwrap(),
            f::t_freezing::<f64>,
        ),
        (
            "ct_freezing",
            f::ct_freezing_propagate(x, [0.01, 1.0], None).unwrap(),
            f::ct_freezing::<f64>,
        ),
        (
            "t_freezing_dsa",
            f::t_freezing_dsa_propagate(x, [0.01, 1.0], None).unwrap(),
            f::t_freezing_dsa::<f64>,
        ),
        (
            "t_freezing_dp",
            f::t_freezing_dp_propagate(x, [0.01, 1.0], None).unwrap(),
            f::t_freezing_dp::<f64>,
        ),
        (
            "latentheat_melting",
            f::latentheat_melting_propagate(x, [0.01, 1.0], None).unwrap(),
            f::latentheat_melting::<f64>,
        ),
        (
            "melting_equilibrium",
            f::melting_ice_equilibrium_sa_ct_ratio_propagate(x, [0.01, 1.0], None).unwrap(),
            f::melting_ice_equilibrium_sa_ct_ratio::<f64>,
        ),
    ];
    for (name, r, p) in cases {
        assert_eq!(
            r.output.value.to_bits(),
            p(x[0], x[1]).unwrap().to_bits(),
            "{name}"
        );
        check(name, &|v| p(v[0], v[1]), x, st, r.gradient);
    }
    let y: [f64; 2] = [-2.0, 1000.0];
    let r = f::sa_freezing_from_t_propagate(y, [0.01, 1.0], None).unwrap();
    check(
        "sa_freezing_from_t",
        &|v| f::sa_freezing_from_t(v[0], v[1]),
        y,
        [1e-3, 1.0],
        r.gradient,
    );
    let z: [f64; 4] = [35.0, 2.0, 1000.0, -10.0];
    let r = f::melting_ice_sa_ct_ratio_propagate(z, [0.01, 0.01, 1.0, 0.1], None).unwrap();
    check(
        "melting_ice_sa_ct_ratio",
        &|v| f::melting_ice_sa_ct_ratio(v[0], v[1], v[2], v[3]),
        z,
        [1e-3, 1e-3, 1.0, 1e-2],
        r.gradient,
    );
}

#[test]
fn multi_output_gradients_agree_with_differences() {
    let x: [f64; 2] = [35.0, 1000.0];
    let r = f::ct_freezing_first_derivatives_propagate(x, [0.01, 1.0], None).unwrap();
    for (k, out) in r.iter().enumerate() {
        let out = out.as_ref().unwrap();
        check(
            "ct_freezing_first_derivatives",
            &|v| f::ct_freezing_first_derivatives(v[0], v[1]).map(|a| a[k]),
            x,
            [1e-3, 1.0],
            out.gradient,
        );
    }
    let z: [f64; 5] = [35.0, 5.0, 1000.0, 0.2, -10.0];
    let r = f::melting_ice_into_seawater_propagate(z, [0.01, 0.01, 1.0, 0.01, 0.1], None).unwrap();
    for (k, out) in r.iter().enumerate() {
        let out = out.as_ref().unwrap();
        check(
            "melting_ice_into_seawater",
            &|v| {
                f::melting_ice_into_seawater(v[0], v[1], v[2], v[3], v[4])
                    .map(|a| if k == 0 { a.0 } else { a.1 })
            },
            z,
            [1e-3, 1e-3, 1.0, 1e-4, 1e-2],
            out.gradient,
        );
    }
}

#[test]
fn exact_inputs_give_zero_and_bad_std_dev_is_an_error() {
    let r = f::t_freezing_u(Measured::exact(35.0_f64), Measured::exact(1000.0)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    assert_eq!(
        r.value.to_bits(),
        f::t_freezing(35.0_f64, 1000.0).unwrap().to_bits()
    );
    assert!(Measured::new(35.0_f64, -1.0).is_err());
    let e = f::t_freezing_propagate([35.0_f64, 0.0], [f64::NAN, 0.0], None).unwrap_err();
    assert!(matches!(e, UncertainError::BadStdDev { .. }));
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    assert!(c::ct_maxdensity_propagate([10.0_f64, 0.0], [0.01, 1.0], Some(&bad)).is_err());
}

#[test]
fn edge_of_range_warns_and_sa_zero_is_unavailable() {
    let r = f::t_freezing_u(Measured::new(0.01_f64, 0.01).unwrap(), Measured::exact(0.0)).unwrap();
    assert!(r.warning.is_some());
    let e =
        f::t_freezing_u(Measured::new(0.0_f64, 0.01).unwrap(), Measured::exact(0.0)).unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
    let ok = f::t_freezing_u(Measured::exact(0.0_f64), Measured::new(10.0, 1.0).unwrap()).unwrap();
    assert!(ok.std_dev > 0.0);
    let o = f::ct_freezing_first_derivatives_u(
        Measured::new(0.0_f64, 0.01).unwrap(),
        Measured::exact(0.0),
    )
    .unwrap();
    assert!(o[0].is_err() && o[1].is_err());
    let g = c::sa_from_rho_u(
        Measured::new(c::rho(0.0_f64, 10.0, 0.0).unwrap(), 0.01).unwrap(),
        Measured::exact(10.0),
        Measured::exact(0.0),
    )
    .unwrap();
    assert_eq!(g.std_dev, 0.0);
}
