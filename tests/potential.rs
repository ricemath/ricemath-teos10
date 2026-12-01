//! Tests of the potential temperature (seed): the replay of every fixture row with the routes
//! O and X, and properties of the function (route P).

mod common;

use ricemath_teos10::potential::{pt_from_t, pt0_from_t};
use ricemath_teos10::{Error, Float};

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    let a = common::replay::<T, _>("pt_from_t", |_, a| pt_from_t(a[0], a[1], a[2], a[3]));
    let b = common::replay::<T, _>("pt0_from_t", |_, a| pt0_from_t(a[0], a[1], a[2]));
    [(a.rows, a.error_rows), (b.rows, b.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS);
}

/// The row counts (rows, error rows) of `pt_from_t` and `pt0_from_t` in both fixture files.
const COUNTS: [(usize, usize); 2] = [(256, 8), (130, 6)];

/// Route P: a round trip from `p` to `p_ref` and back gives the start temperature.
#[test]
fn round_trip() {
    for sa in [0.0, 20.0, 35.0, 42.0] {
        for t in [-1.0, 5.0, 25.0] {
            for (p, pr) in [(0.0, 4000.0), (6000.0, 0.0), (1000.0, 9000.0)] {
                let pt = pt_from_t(sa, t, p, pr).unwrap();
                let back = pt_from_t(sa, pt, pr, p).unwrap();
                assert!((back - t).abs() <= 1e-12, "{sa} {t} {p} {pr}: {back}");
            }
        }
    }
}

/// Route P: seawater warms when it is compressed (the adiabatic lapse rate is positive above
/// the temperature of maximum density), so the potential temperature at the surface is below
/// the in-situ temperature at depth, and it falls with the depth of the parcel.
#[test]
fn potential_temperature_falls_with_depth() {
    for t in [4.0, 10.0, 20.0] {
        let mut last = t;
        for p in [1000.0, 3000.0, 6000.0, 10000.0] {
            let pt = pt0_from_t(35.0, t, p).unwrap();
            assert!(pt < last, "{t} {p}: {pt} {last}");
            last = pt;
        }
    }
}

/// Route P: the f32 function agrees with the f64 function at f32 inputs.
#[test]
fn f32_agrees_with_f64() {
    for t in [-1.5_f32, 2.0, 18.0] {
        for p in [0.0_f32, 2500.0, 9000.0] {
            let a = pt0_from_t(35.0_f32, t, p).unwrap();
            let b = pt0_from_t(35.0, f64::from(t), f64::from(p)).unwrap();
            assert!((f64::from(a) - b).abs() <= 1e-4, "{t} {p}: {a} {b}");
        }
    }
}

/// The input checks come first, in the order of the arguments.
#[test]
fn checks_come_first() {
    assert!(matches!(
        pt_from_t(f64::NAN, f64::NAN, 0.0, 0.0),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
    assert!(matches!(
        pt_from_t(35.0_f32, 1.0, -0.5, 0.0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        pt0_from_t(35.0_f64, f64::INFINITY, 0.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
}
