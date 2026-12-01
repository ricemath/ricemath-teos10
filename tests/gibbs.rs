//! Tests of the Gibbs function of seawater (seed): the replay of every fixture row with the
//! routes O and X, and properties of the function (route P).

mod common;

use ricemath_teos10::gibbs::gibbs;
use ricemath_teos10::{Error, Float};

/// The derivative order of the column `variant` (`ns,nt,np`).
fn order(variant: &str) -> [u32; 3] {
    let v: Vec<u32> = variant.split(',').map(|s| s.parse().unwrap()).collect();
    [v[0], v[1], v[2]]
}

fn replay_all<T: Float>() -> (usize, usize) {
    let r = common::replay::<T, _>("gibbs", |v, a| {
        let o = order(v);
        gibbs(o[0], o[1], o[2], a[0], a[1], a[2])
    });
    (r.rows, r.error_rows)
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), (GIBBS_ROWS, GIBBS_ERROR_ROWS));
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), (GIBBS_ROWS, GIBBS_ERROR_ROWS));
}

/// The row counts of the fixture files (both files have the same rows).
const GIBBS_ROWS: usize = 1180;
const GIBBS_ERROR_ROWS: usize = 36;

fn g(order: [u32; 3], sa: f64, t: f64, p: f64) -> f64 {
    gibbs(order[0], order[1], order[2], sa, t, p).unwrap()
}

/// Route P: each first derivative agrees with a central difference of the function, and each
/// second derivative with a central difference of a first derivative.
#[test]
fn derivatives_agree_with_differences() {
    let (sa, t, p) = (34.0, 7.0, 2500.0);
    let (hs, ht, hp) = (1e-3, 1e-3, 1e-1);
    let pa = 1e4; // Pa per dbar
    let checks = [
        ([1, 0, 0], [0, 0, 0], hs, 0, 0.0),
        ([0, 1, 0], [0, 0, 0], ht, 1, 0.0),
        ([0, 0, 1], [0, 0, 0], hp, 2, pa),
        ([2, 0, 0], [1, 0, 0], hs, 0, 0.0),
        ([0, 2, 0], [0, 1, 0], ht, 1, 0.0),
        ([0, 0, 2], [0, 0, 1], hp, 2, pa),
        ([1, 1, 0], [0, 1, 0], hs, 0, 0.0),
        ([0, 1, 1], [0, 0, 1], ht, 1, 0.0),
        ([1, 0, 1], [0, 0, 1], hs, 0, 0.0),
    ];
    for (want, base, h, axis, unit) in checks {
        let shift = |d: f64| {
            let mut x = [sa, t, p];
            x[axis] += d;
            g(base, x[0], x[1], x[2])
        };
        let mut diff = (shift(h) - shift(-h)) / (2.0 * h);
        if unit > 0.0 {
            diff /= unit;
        }
        let exact = g(want, sa, t, p);
        assert!(
            (diff - exact).abs() <= 1e-6 * exact.abs(),
            "{want:?}: {diff} {exact}"
        );
    }
}

/// Route P: thermodynamic signs in the TEOS-10 range: the specific volume `g_p` is positive,
/// `g_tt` (minus the heat capacity over T) and `g_pp` (minus the compressibility times the
/// specific volume) are negative, and `g_ss` is positive (the mixing is stable).
#[test]
fn signs_in_the_range() {
    for sa in [0.5, 20.0, 35.165_04, 42.0] {
        for t in [-2.0, 10.0, 40.0] {
            for p in [0.0, 5000.0, 10000.0] {
                assert!(g([0, 0, 1], sa, t, p) > 0.0);
                assert!(g([0, 2, 0], sa, t, p) < 0.0);
                assert!(g([0, 0, 2], sa, t, p) < 0.0);
                assert!(g([2, 0, 0], sa, t, p) > 0.0);
            }
        }
    }
}

/// Route P: the f32 function agrees with the f64 function at f32 inputs (relative to the
/// specific volume, a value far from 0).
#[test]
fn f32_agrees_with_f64() {
    for sa in [0.0_f32, 10.0, 35.0] {
        for t in [-1.0_f32, 15.0] {
            for p in [0.0_f32, 3000.0] {
                let a = gibbs(0, 0, 1, sa, t, p).unwrap();
                let b = gibbs(0, 0, 1, f64::from(sa), f64::from(t), f64::from(p)).unwrap();
                assert!((f64::from(a) - b).abs() <= 64.0 * f64::from(f32::EPSILON) * b);
            }
        }
    }
}

/// The input checks come first: the order, then `sa`, `t`, `p`.
#[test]
fn order_is_checked_first() {
    assert!(matches!(
        gibbs(2, 1, 0, f64::NAN, 0.0, 0.0),
        Err(Error::InvalidInput { name: "order", .. })
    ));
    assert!(matches!(
        gibbs(0, 0, 0, 1.0_f32, f32::INFINITY, -1.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
}
