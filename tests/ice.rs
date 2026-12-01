//! Ice Gibbs fixtures (routes O and X) and thermodynamic properties (route P).
mod common;

use ricemath_teos10::ice::{gibbs_ice, rho_ice};
use ricemath_teos10::{Error, Float};

fn replay<T: Float>() {
    let r = common::replay::<T, _>("gibbs_ice", |v, a| {
        let o: Vec<u32> = v.split(',').map(|s| s.parse().unwrap()).collect();
        gibbs_ice(o[0], o[1], a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (102, 6));
    let r = common::replay::<T, _>("rho_ice", |_, a| rho_ice(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (20, 4));
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

#[test]
fn derivatives_agree_with_differences() {
    for (want, base, axis) in [
        ([1, 0], [0, 0], 0),
        ([0, 1], [0, 0], 1),
        ([2, 0], [1, 0], 0),
        ([1, 1], [1, 0], 1),
        ([1, 1], [0, 1], 0),
        ([0, 2], [0, 1], 1),
    ] {
        let h = if axis == 0 { 0.01 } else { 1.0 };
        let shift = |delta| {
            let mut x = [-5.0, 2000.0];
            x[axis] += delta;
            gibbs_ice(base[0], base[1], x[0], x[1]).unwrap()
        };
        let unit = if axis == 0 { 1.0 } else { 1e4 };
        let diff = (shift(h) - shift(-h)) / (2.0 * h * unit);
        let exact = gibbs_ice(want[0], want[1], -5.0_f64, 2000.0).unwrap();
        assert!(
            (diff - exact).abs() <= 1e-5 * exact.abs(),
            "{want:?}: {diff} {exact}"
        );
    }
}

#[test]
fn thermodynamic_signs_and_density() {
    for t in [-30.0, -10.0, 0.0] {
        for p in [0.0, 5000.0, 10000.0] {
            assert!(gibbs_ice(2, 0, t, p).unwrap() < 0.0);
            assert!(gibbs_ice(0, 2, t, p).unwrap() < 0.0);
        }
    }
    let rho = rho_ice(0.0_f64, 0.0).unwrap();
    assert!((916.0..918.0).contains(&rho));
}

#[test]
fn f32_agrees_with_f64() {
    for t in [-30.0_f32, -10.0, 0.0] {
        for p in [0.0_f32, 5000.0, 10000.0] {
            for (nt, np) in [(0, 0), (1, 0), (0, 1), (2, 0), (1, 1), (0, 2)] {
                let a = gibbs_ice(nt, np, t, p).unwrap();
                let b = gibbs_ice(nt, np, f64::from(t), f64::from(p)).unwrap();
                assert!(
                    (f64::from(a) - b).abs() <= 1e-4 * b.abs(),
                    "t={t} p={p}: f32={a} f64={b}"
                );
            }
            let a = rho_ice(t, p).unwrap();
            let b = rho_ice(f64::from(t), f64::from(p)).unwrap();
            assert!(
                (f64::from(a) - b).abs() <= 1e-4 * b.abs(),
                "t={t} p={p}: f32={a} f64={b}"
            );
        }
    }
}

#[test]
fn checks_come_first() {
    for (nt, np) in [(2, 1), (u32::MAX, 1), (1, u32::MAX)] {
        assert!(matches!(
            gibbs_ice(nt, np, 0.0_f64, 0.0),
            Err(Error::InvalidInput { name: "order", .. })
        ));
        assert!(matches!(
            gibbs_ice(nt, np, f64::NAN, -1.0),
            Err(Error::InvalidInput { name: "order", .. })
        ));
    }
    assert!(matches!(
        rho_ice(0.0_f64, -1.0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        rho_ice(f64::NAN, -1.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(matches!(
        gibbs_ice(0, 0, f32::INFINITY, -1.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
}
