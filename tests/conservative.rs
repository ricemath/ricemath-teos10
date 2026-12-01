//! Conservative Temperature: fixture replay (routes O and X) and properties (route P).
mod common;

use ricemath_teos10::conservative::{
    ct_from_pt, ct_from_t, pot_enthalpy_from_pt, pt_from_ct, t_from_ct,
};
use ricemath_teos10::constants::CP0;
use ricemath_teos10::{Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("pot_enthalpy_from_pt", |_, a| {
        pot_enthalpy_from_pt(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (29, 4));
    let r = common::replay::<T, _>("ct_from_pt", |_, a| ct_from_pt(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (29, 4));
    let r = common::replay::<T, _>("pt_from_ct", |_, a| pt_from_ct(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (29, 4));
    let r = common::replay::<T, _>("ct_from_t", |_, a| ct_from_t(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (70, 6));
    let r = common::replay::<T, _>("t_from_ct", |_, a| t_from_ct(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (70, 6));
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
fn round_trips_and_enthalpy_identity() {
    for sa in [0.0, 20.0, 35.0, 42.0] {
        for t in [-1.5, 5.0, 20.0, 35.0] {
            let pt = pt_from_ct(sa, t).unwrap();
            let ct = ct_from_pt(sa, pt).unwrap();
            assert!((ct - t).abs() <= 1e-12, "{sa} {t}: {ct}");
            let h = pot_enthalpy_from_pt(sa, t).unwrap();
            let scaled = CP0 * ct_from_pt(sa, t).unwrap();
            assert!((h - scaled).abs() <= 4.0 * f64::EPSILON * h.abs());
            for p in [0.0, 3000.0, 9000.0] {
                let ct = ct_from_t(sa, t, p).unwrap();
                let back = t_from_ct(sa, ct, p).unwrap();
                assert!((back - t).abs() <= 1e-11, "{sa} {t} {p}: {back}");
            }
        }
    }
}

#[test]
fn ct_rises_with_potential_temperature() {
    let mut last = ct_from_pt(35.0, -2.0).unwrap();
    for pt in [0.0, 5.0, 10.0, 20.0, 35.0] {
        let ct = ct_from_pt(35.0, pt).unwrap();
        assert!(ct > last);
        last = ct;
    }
}

#[test]
fn f32_agrees_with_f64() {
    for sa in [0.0_f32, 20.0, 35.0, 42.0] {
        for t in [-1.5_f32, 5.0, 20.0, 35.0] {
            let sa64 = f64::from(sa);
            let t64 = f64::from(t);
            let a = pot_enthalpy_from_pt(sa, t).unwrap();
            let b = pot_enthalpy_from_pt(sa64, t64).unwrap();
            // Compare potential enthalpy in the temperature units defined by CP0.
            assert!((f64::from(a) - b).abs() / CP0 <= 1e-4);
            let a = ct_from_pt(sa, t).unwrap();
            let b = ct_from_pt(sa64, t64).unwrap();
            assert!((f64::from(a) - b).abs() <= 1e-4);
            let a = pt_from_ct(sa, t).unwrap();
            let b = pt_from_ct(sa64, t64).unwrap();
            assert!((f64::from(a) - b).abs() <= 1e-4);
            for p in [0.0_f32, 3000.0, 9000.0] {
                let a = ct_from_t(sa, t, p).unwrap();
                let b = ct_from_t(sa64, t64, f64::from(p)).unwrap();
                assert!((f64::from(a) - b).abs() <= 1e-4);
                let a = t_from_ct(sa, t, p).unwrap();
                let b = t_from_ct(sa64, t64, f64::from(p)).unwrap();
                assert!((f64::from(a) - b).abs() <= 1e-4);
            }
        }
    }
    // Low-enthalpy pure-water states also meet an absolute bound of 1e-4 J/kg.
    for pt in [-0.001_f32, 0.0, 0.001] {
        let a = pot_enthalpy_from_pt(0.0_f32, pt).unwrap();
        let b = pot_enthalpy_from_pt(0.0_f64, f64::from(pt)).unwrap();
        assert!((f64::from(a) - b).abs() <= 1e-4, "{pt}: {a} {b}");
    }
}

#[test]
fn checks_come_first() {
    assert!(matches!(
        pt_from_ct(-1.0_f64, 0.0),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
    assert!(matches!(
        ct_from_pt(35.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "pt", .. })
    ));
    assert!(matches!(
        t_from_ct(35.0_f64, 1.0, -1.0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        ct_from_t(-1.0_f64, f64::NAN, -1.0),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
    assert!(matches!(
        t_from_ct(35.0_f64, f64::NAN, -1.0),
        Err(Error::InvalidInput { name: "ct", .. })
    ));
    assert!(matches!(
        pot_enthalpy_from_pt(-1.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
}

fn validation_precedence<T: Float>() {
    let sa = T::from_f64(35.0);
    for invalid in [T::from_f64(-1.0), T::NAN, T::from_f64(f64::INFINITY)] {
        for result in [
            pot_enthalpy_from_pt(invalid, T::NAN),
            ct_from_pt(invalid, T::NAN),
            pt_from_ct(invalid, T::NAN),
            ct_from_t(invalid, T::NAN, invalid),
            t_from_ct(invalid, T::NAN, invalid),
        ] {
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "sa", .. })
            ));
        }
        assert!(matches!(
            ct_from_t(sa, T::NAN, invalid),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert!(matches!(
            t_from_ct(sa, T::NAN, invalid),
            Err(Error::InvalidInput { name: "ct", .. })
        ));
        assert!(matches!(
            ct_from_t(sa, T::ZERO, invalid),
            Err(Error::InvalidInput { name: "p", .. })
        ));
        assert!(matches!(
            t_from_ct(sa, T::ZERO, invalid),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
    for invalid in [
        T::NAN,
        T::from_f64(f64::INFINITY),
        T::from_f64(f64::NEG_INFINITY),
    ] {
        for result in [pot_enthalpy_from_pt(sa, invalid), ct_from_pt(sa, invalid)] {
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "pt", .. })
            ));
        }
        assert!(matches!(
            pt_from_ct(sa, invalid),
            Err(Error::InvalidInput { name: "ct", .. })
        ));
    }
}

#[test]
fn invalid_inputs_are_checked_in_argument_order_for_both_types() {
    validation_precedence::<f64>();
    validation_precedence::<f32>();
}
