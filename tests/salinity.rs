//! Tests of Reference Salinity and Absolute Salinity (row SALINITY): replay of every fixture
//! row (routes O and X) and properties of the four conversions (route P).

mod common;

use ricemath_teos10::constants::SSO;
use ricemath_teos10::salinity::{sa_from_sp, sp_from_sa, sp_from_sr, sr_from_sp};
use ricemath_teos10::{Error, Float};

/// Replays each salinity function and checks the row counts of criterion 1.
fn replay_counts<T: Float>() {
    let r = common::replay::<T, _>("sr_from_sp", |_, a| sr_from_sp(a[0]));
    assert_eq!((r.rows, r.error_rows), (7, 2));
    let r = common::replay::<T, _>("sp_from_sr", |_, a| sp_from_sr(a[0]));
    assert_eq!((r.rows, r.error_rows), (7, 2));
    let r = common::replay::<T, _>("sa_from_sp", |_, a| sa_from_sp(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (15, 3));
    let r = common::replay::<T, _>("sp_from_sa", |_, a| sp_from_sa(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (12, 3));
}

#[test]
fn replay_f64() {
    replay_counts::<f64>();
}

#[test]
fn replay_f32() {
    replay_counts::<f32>();
}

/// Route P: Practical Salinity 35 is the Reference Salinity `SSO`.
#[test]
fn reference_salinity_of_standard_seawater() {
    let sr = sr_from_sp(35.0_f64).unwrap();
    assert!((sr - SSO).abs() <= 2.0 * f64::EPSILON * SSO, "{sr}");
}

/// Route P: each conversion and its inverse return the Practical Salinity.
#[test]
fn round_trips() {
    for sp in [0.5_f64, 10.0, 35.0, 42.0] {
        let back = sp_from_sr(sr_from_sp(sp).unwrap()).unwrap();
        assert!(
            (back - sp).abs() <= 4.0 * f64::EPSILON * sp,
            "sp_from_sr {sp}: {back}"
        );
        for d in [0.0_f64, 0.01, -0.0005] {
            let back = sp_from_sa(sa_from_sp(sp, d).unwrap(), d).unwrap();
            assert!(
                (back - sp).abs() <= 4.0 * f64::EPSILON * sp,
                "sp_from_sa {sp} {d}: {back}"
            );
        }
    }
}

/// Route P: a negative Absolute Salinity, or a negative Reference Salinity, is `NoValue`.
#[test]
fn negative_result_is_no_value() {
    assert!(matches!(
        sa_from_sp(0.0_f64, -0.1),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        sp_from_sa(0.0_f64, 0.1),
        Err(Error::NoValue { .. })
    ));
}

/// `|f32 - f64| <= 1e-6 * scale`, with both zeros accepted.
fn agrees(narrow: f32, wide: f64, what: &str) {
    let got = f64::from(narrow);
    let scale = got.abs().max(wide.abs());
    assert!(
        (got - wide).abs() <= 1e-6 * scale,
        "{what}: {got} vs {wide}"
    );
}

/// Route P: the `f32` functions agree with the `f64` functions.
#[test]
fn f32_agrees_with_f64() {
    for sp in [0.0_f32, 0.5, 10.0, 35.0, 42.0] {
        let sp64 = f64::from(sp);
        agrees(
            sr_from_sp(sp).unwrap(),
            sr_from_sp(sp64).unwrap(),
            "sr_from_sp",
        );
        agrees(
            sp_from_sr(sp).unwrap(),
            sp_from_sr(sp64).unwrap(),
            "sp_from_sr",
        );
        for d in [0.0_f32, 0.01, -0.0005] {
            let d64 = f64::from(d);
            match (sa_from_sp(sp, d), sa_from_sp(sp64, d64)) {
                (Ok(a), Ok(b)) => agrees(a, b, "sa_from_sp"),
                (Err(Error::NoValue { .. }), Err(Error::NoValue { .. })) => {}
                (a, b) => panic!("sa_from_sp {sp} {d}: {a:?} vs {b:?}"),
            }
            match (sp_from_sa(sp, d), sp_from_sa(sp64, d64)) {
                (Ok(a), Ok(b)) => agrees(a, b, "sp_from_sa"),
                (Err(Error::NoValue { .. }), Err(Error::NoValue { .. })) => {}
                (a, b) => panic!("sp_from_sa {sp} {d}: {a:?} vs {b:?}"),
            }
        }
    }
}

/// Route P: the input checks come first, in the order of the arguments.
#[test]
fn checks_come_first() {
    assert!(matches!(
        sr_from_sp(-1.0_f64),
        Err(Error::InvalidInput { name: "sp", .. })
    ));
    assert!(matches!(
        sa_from_sp(35.0_f64, f64::NAN),
        Err(Error::InvalidInput {
            name: "delta_sa",
            ..
        })
    ));
    assert!(matches!(
        sa_from_sp(-1.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "sp", .. })
    ));
    assert!(matches!(
        sp_from_sa(f64::NAN, f64::INFINITY),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
    assert!(matches!(
        sp_from_sr(f64::NEG_INFINITY),
        Err(Error::InvalidInput { name: "sr", .. })
    ));
    // A signed zero is finite and not below 0, so the product keeps the sign of zero.
    assert!(sr_from_sp(-0.0_f64).unwrap().is_sign_negative());
}
