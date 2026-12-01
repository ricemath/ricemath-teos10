//! Air-free freezing: fixture replay (routes O and X) and properties (route P).
mod common;

use ricemath_teos10::conservative::ct_from_t;
use ricemath_teos10::freezing::{ct_freezing, t_freezing};
use ricemath_teos10::gibbs::gibbs;
use ricemath_teos10::ice::gibbs_ice;
use ricemath_teos10::{Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("t_freezing", |_, a| t_freezing(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (20, 4));
    let r = common::replay::<T, _>("ct_freezing", |_, a| ct_freezing(a[0], a[1]));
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

#[test]
fn freezing_falls_with_salinity_and_pressure() {
    let mut last = t_freezing(0.0_f64, 0.0).unwrap();
    for sa in [10.0, 20.0, 35.0, 42.0] {
        let t = t_freezing(sa, 0.0).unwrap();
        assert!(t < last, "{sa}: {t} >= {last}");
        last = t;
    }
    last = t_freezing(35.0_f64, 0.0).unwrap();
    for p in [2000.0, 6000.0, 10_000.0] {
        let t = t_freezing(35.0, p).unwrap();
        assert!(t < last, "{p}: {t} >= {last}");
        last = t;
    }
}

#[test]
fn chemical_potentials_agree_at_root() {
    for sa in [0.0_f64, 1e-6, 10.0, 35.0, 42.0] {
        for p in [0.0, 2000.0, 6000.0, 10_000.0] {
            let t = t_freezing(sa, p).unwrap();
            let mut water = gibbs(0, 0, 0, sa, t, p).unwrap();
            if sa > 0.0 {
                water -= sa * gibbs(1, 0, 0, sa, t, p).unwrap();
            }
            let ice = gibbs_ice(0, 0, t, p).unwrap();
            assert!((water - ice).abs() < 1e-9 * ice.abs() + 1.0);
        }
    }
}

#[test]
fn pure_water_freezing_at_surface() {
    let t = t_freezing(0.0_f64, 0.0).unwrap();
    assert!(t > 0.002 && t < 0.003, "{t}");
}

#[test]
fn conservative_freezing_is_exact_composition() {
    for sa in [0.0_f32, 10.0, 35.0, 42.0] {
        for p in [0.0_f32, 2000.0, 6000.0, 10_000.0] {
            let t = t_freezing(sa, p).unwrap();
            let ct = ct_freezing(sa, p).unwrap();
            assert_eq!(ct.to_bits(), ct_from_t(sa, t, p).unwrap().to_bits());
            let sa = f64::from(sa);
            let p = f64::from(p);
            let t = t_freezing(sa, p).unwrap();
            let ct = ct_freezing(sa, p).unwrap();
            assert_eq!(ct.to_bits(), ct_from_t(sa, t, p).unwrap().to_bits());
        }
    }
}

#[test]
fn f32_agrees_with_f64() {
    for sa in [0.0_f32, 10.0, 20.0, 35.0, 42.0] {
        for p in [0.0_f32, 2000.0, 6000.0, 10_000.0] {
            let sa64 = f64::from(sa);
            let p64 = f64::from(p);
            let t = t_freezing(sa, p).unwrap();
            let t64 = t_freezing(sa64, p64).unwrap();
            assert!((f64::from(t) - t64).abs() <= 1e-4, "{sa} {p}: {t} {t64}");
            let ct = ct_freezing(sa, p).unwrap();
            let ct64 = ct_freezing(sa64, p64).unwrap();
            assert!(
                (f64::from(ct) - ct64).abs() <= 1e-4,
                "{sa} {p}: {ct} {ct64}"
            );
        }
    }
}

#[test]
fn checks_come_first() {
    for bad in [-1.0_f64, f64::NAN, f64::INFINITY] {
        for result in [t_freezing(bad, f64::NAN), ct_freezing(bad, f64::NAN)] {
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "sa", .. })
            ));
        }
        for result in [t_freezing(35.0, bad), ct_freezing(35.0, bad)] {
            assert!(matches!(result, Err(Error::InvalidInput { name: "p", .. })));
        }
    }
    assert!(matches!(
        t_freezing(-1.0_f64, 0.0),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
    for result in [t_freezing(-1.0_f32, 0.0), ct_freezing(-1.0_f32, f32::NAN)] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput { name: "sa", .. })
        ));
    }
    for result in [t_freezing(35.0_f32, f32::NAN), ct_freezing(35.0_f32, -1.0)] {
        assert!(matches!(result, Err(Error::InvalidInput { name: "p", .. })));
    }
}
