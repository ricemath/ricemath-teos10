//! Density and related properties from Conservative Temperature: fixture replay and route P.
mod common;

use ricemath_teos10::conservative::t_from_ct;
use ricemath_teos10::ct_props::{alpha, beta, rho, sigma0, sound_speed, specvol};
use ricemath_teos10::{Error, Float, gibbs};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("rho", |_, a| rho(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (70, 6));
    let r = common::replay::<T, _>("specvol", |_, a| specvol(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (70, 6));
    let r = common::replay::<T, _>("alpha", |_, a| alpha(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (70, 6));
    let r = common::replay::<T, _>("beta", |_, a| beta(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (55, 7));
    let r = common::replay::<T, _>("sound_speed", |_, a| sound_speed(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (70, 6));
    let r = common::replay::<T, _>("sigma0", |_, a| sigma0(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (20, 4));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

/// Route P: `rho` equals `1 / g_p` at the in-situ temperature from `t_from_ct`.
#[test]
fn rho_matches_gibbs_at_t_from_ct() {
    let states = [
        (0.0, 4.0, 0.0),
        (10.0, 15.0, 1000.0),
        (35.0, 3.0, 0.0),
        (35.0, 15.0, 4000.0),
        (35.165_04, 10.0, 1000.0),
        (42.0, 30.0, 10_000.0),
    ];
    for (sa, ct, p) in states {
        let t = t_from_ct(sa, ct, p).unwrap();
        let expect = 1.0 / gibbs(0, 0, 1, sa, t, p).unwrap();
        let got = rho(sa, ct, p).unwrap();
        let gap = (got - expect).abs();
        assert!(
            gap <= 8.0 * f64::EPSILON * expect.abs(),
            "{sa} {ct} {p}: {gap}"
        );
    }
}

/// Route P: `alpha` and `beta` match central differences of `rho` (step `1e-3`).
#[test]
fn alpha_beta_match_central_differences() {
    let step = 1e-3;
    for ct in [3.0, 15.0] {
        for p in [0.0, 4000.0] {
            let sa = 35.0;
            let rho0 = rho(sa, ct, p).unwrap();
            let d_ct =
                (rho(sa, ct + step, p).unwrap() - rho(sa, ct - step, p).unwrap()) / (2.0 * step);
            let d_sa =
                (rho(sa + step, ct, p).unwrap() - rho(sa - step, ct, p).unwrap()) / (2.0 * step);
            let alpha_fd = -d_ct / rho0;
            let beta_fd = d_sa / rho0;
            let a = alpha(sa, ct, p).unwrap();
            let b = beta(sa, ct, p).unwrap();
            assert!(
                (a - alpha_fd).abs() <= 1e-6 * a.abs(),
                "{ct} {p}: alpha {a} fd {alpha_fd}"
            );
            assert!(
                (b - beta_fd).abs() <= 1e-6 * b.abs(),
                "{ct} {p}: beta {b} fd {beta_fd}"
            );
        }
    }
}

/// Route P: `sigma0(sa, ct)` equals `rho(sa, ct, 0) - 1000` bit for bit.
#[test]
fn sigma0_matches_surface_density() {
    for (sa, ct) in [(0.0_f64, 4.0), (35.0, 3.0), (35.0, 15.0), (42.0, 30.0)] {
        let anomaly = rho(sa, ct, 0.0).unwrap() - 1000.0;
        assert_eq!(sigma0(sa, ct).unwrap().to_bits(), anomaly.to_bits());
    }
    for (sa, ct) in [(0.0_f32, 4.0), (35.0, 15.0)] {
        let anomaly = rho(sa, ct, 0.0).unwrap() - 1000.0;
        assert_eq!(sigma0(sa, ct).unwrap().to_bits(), anomaly.to_bits());
    }
}

fn agrees(got: f32, expect: f64) {
    assert!(
        (f64::from(got) - expect).abs() <= 1e-4 * expect.abs(),
        "{got} vs {expect}"
    );
}

/// Route P: each `f32` function agrees with the `f64` function at the same inputs.
#[test]
fn f32_agrees_with_f64() {
    for sa in [20.0_f32, 35.0] {
        for ct in [3.0_f32, 15.0] {
            for p in [0.0_f32, 4000.0] {
                let (x, y, z) = (f64::from(sa), f64::from(ct), f64::from(p));
                agrees(rho(sa, ct, p).unwrap(), rho(x, y, z).unwrap());
                agrees(specvol(sa, ct, p).unwrap(), specvol(x, y, z).unwrap());
                agrees(alpha(sa, ct, p).unwrap(), alpha(x, y, z).unwrap());
                agrees(beta(sa, ct, p).unwrap(), beta(x, y, z).unwrap());
                agrees(
                    sound_speed(sa, ct, p).unwrap(),
                    sound_speed(x, y, z).unwrap(),
                );
            }
        }
        let ct = 10.0_f32;
        agrees(
            sigma0(sa, ct).unwrap(),
            sigma0(f64::from(sa), f64::from(ct)).unwrap(),
        );
    }
}

/// Input errors are reported before any Gibbs evaluation, in argument order.
#[test]
fn checks_come_first() {
    assert!(matches!(
        beta(0.0_f64, 1.0, 0.0),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
    assert!(matches!(
        rho(35.0_f64, f64::NAN, 0.0),
        Err(Error::InvalidInput { name: "ct", .. })
    ));
    assert!(matches!(
        sound_speed(35.0_f64, 1.0, -1.0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    // The positive-salinity check of beta is part of the sa check, before ct and p.
    assert!(matches!(
        beta(0.0_f64, f64::NAN, -1.0),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
    assert!(matches!(
        sigma0(-1.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
}
