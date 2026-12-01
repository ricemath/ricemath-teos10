//! Density fixture replay (routes O and X) and thermodynamic properties (route P).
mod common;

use ricemath_teos10::density::{
    alpha_wrt_t, beta_const_t, kappa_const_t, kappa_t, rho_t, sound_speed_t, specvol_t,
};
use ricemath_teos10::{Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("rho_t", |_, a| rho_t(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (130, 6));
    let r = common::replay::<T, _>("specvol_t", |_, a| specvol_t(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (130, 6));
    let r = common::replay::<T, _>("alpha_wrt_t", |_, a| alpha_wrt_t(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (130, 6));
    let r = common::replay::<T, _>("beta_const_t", |_, a| beta_const_t(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (107, 7));
    let r = common::replay::<T, _>("kappa_t", |_, a| kappa_t(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (130, 6));
    let r = common::replay::<T, _>("kappa_const_t", |_, a| kappa_const_t(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (130, 6));
    let r = common::replay::<T, _>("sound_speed_t", |_, a| sound_speed_t(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (130, 6));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

/// Route P: reciprocal density and volume, acoustic identity and compression signs.
#[test]
fn thermodynamic_identities() {
    for sa in [0.0_f64, 20.0, 35.0, 42.0] {
        for t in [-1.0, 10.0, 30.0] {
            for p in [0.0, 5000.0] {
                let rho = rho_t(sa, t, p).unwrap();
                let v = specvol_t(sa, t, p).unwrap();
                assert!((rho * v - 1.0).abs() <= 4.0 * f64::EPSILON);
                let c = sound_speed_t(sa, t, p).unwrap();
                let kappa = kappa_t(sa, t, p).unwrap();
                assert!((c * c * rho * kappa - 1.0).abs() <= 16.0 * f64::EPSILON);
                assert!(kappa > 0.0);
                assert!(kappa_const_t(sa, t, p).unwrap() > kappa);
            }
        }
    }
}

/// Route P: density and sound speed agree between types at identical f32 inputs.
#[test]
fn f32_agrees_with_f64() {
    for sa in [0.0_f32, 20.0, 35.0, 42.0] {
        for t in [-1.0_f32, 10.0, 30.0] {
            for p in [0.0_f32, 5000.0] {
                let args = (f64::from(sa), f64::from(t), f64::from(p));
                let pairs = [
                    (
                        rho_t(sa, t, p).unwrap(),
                        rho_t(args.0, args.1, args.2).unwrap(),
                    ),
                    (
                        sound_speed_t(sa, t, p).unwrap(),
                        sound_speed_t(args.0, args.1, args.2).unwrap(),
                    ),
                ];
                for (a, b) in pairs {
                    assert!((f64::from(a) - b).abs() <= 1e-4 * b.abs());
                }
            }
        }
    }
}

/// Input errors are reported before any Gibbs evaluation.
#[test]
fn checks_come_first() {
    assert!(matches!(
        rho_t(f64::NAN, 0.0, 0.0),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
    assert!(matches!(
        beta_const_t(0.0_f64, 10.0, 0.0),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
    assert!(matches!(
        sound_speed_t(35.0_f64, 1.0, -1.0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    // State checks precede beta's additional positive-salinity check.
    assert!(matches!(
        beta_const_t(0.0_f64, f64::NAN, -1.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(matches!(
        rho_t(-1.0_f64, f64::NAN, -1.0),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
}
