//! Buoyancy frequency: fixture replay and route P properties and input checks.
mod common;

use ricemath_teos10::stability::{n_squared, n_squared_profile};
use ricemath_teos10::{Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("n_squared", |_, a| {
        n_squared(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
    });
    assert_eq!((r.rows, r.error_rows), (32, 13));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn profile_matches_pairs<T: Float>() {
    let sa = [34.5, 34.6, 34.7, 34.8, 34.9, 35.0].map(T::from_f64);
    let ct = [15.0, 12.0, 9.0, 6.0, 4.0, 2.0].map(T::from_f64);
    let p = [0.0, 1000.0, 2000.0, 3000.0, 4000.0, 5000.0].map(T::from_f64);
    let grav = T::from_f64(9.81);
    let mut n2 = [T::NAN; 5];
    let mut p_mid = [T::NAN; 5];
    n_squared_profile(&sa, &ct, &p, grav, &mut n2, &mut p_mid).unwrap();
    for i in 0..5 {
        let expected = n_squared(sa[i], ct[i], p[i], sa[i + 1], ct[i + 1], p[i + 1], grav).unwrap();
        assert_eq!(n2[i].to_f64().to_bits(), expected.to_f64().to_bits());
        let midpoint = (p[i] + p[i + 1]) / T::TWO;
        assert_eq!(p_mid[i].to_f64().to_bits(), midpoint.to_f64().to_bits());
    }
}

#[test]
fn profile_matches_each_pair_bit_for_bit() {
    profile_matches_pairs::<f64>();
    profile_matches_pairs::<f32>();
}

#[test]
fn colder_below_is_stable() {
    for (ct1, ct2) in [(15.0, 10.0), (10.0, 5.0), (5.0, 2.0)] {
        assert!(n_squared(35.0_f64, ct1, 0.0, 35.0, ct2, 1000.0, 9.81).unwrap() > 0.0);
    }
}

#[test]
fn f32_agrees_with_f64() {
    for (sa2, ct2) in [(35.0_f32, 5.0_f32), (35.5, 15.0), (34.5, 12.0)] {
        let got = n_squared(35.0_f32, 10.0, 100.0, sa2, ct2, 1100.0, 9.81).unwrap();
        let expected = n_squared(
            35.0_f64,
            10.0,
            100.0,
            f64::from(sa2),
            f64::from(ct2),
            1100.0,
            f64::from(9.81_f32),
        )
        .unwrap();
        assert!((f64::from(got) - expected).abs() <= 1e-3 * expected.abs());
    }
}

#[test]
fn bottle_checks_in_argument_order() {
    assert!(matches!(
        n_squared(35.0_f64, 10.0, 100.0, 35.0, 9.0, 100.0, 9.81),
        Err(Error::InvalidInput { name: "p2", .. })
    ));
    assert!(matches!(
        n_squared(0.0_f64, f64::NAN, -1.0, 0.0, f64::NAN, -1.0, 0.0),
        Err(Error::InvalidInput { name: "sa1", .. })
    ));
    assert!(matches!(
        n_squared(35.0_f64, 10.0, 100.0, 35.0, 9.0, 50.0, 0.0),
        Err(Error::InvalidInput { name: "p2", .. })
    ));
}

#[test]
fn profile_length_checks() {
    let sa = [35.0_f64; 2];
    let ct = [10.0, 9.0];
    let p = [0.0, 100.0];
    let mut n2 = [0.0];
    let mut p_mid = [0.0];
    for short in [&[][..], &[35.0][..]] {
        assert!(matches!(
            n_squared_profile(short, short, short, 9.81, &mut [], &mut []),
            Err(Error::InvalidInput { name: "sa", .. })
        ));
    }
    assert!(matches!(
        n_squared_profile(&sa, &[10.0], &p, 9.81, &mut n2, &mut p_mid),
        Err(Error::InvalidInput { name: "ct", .. })
    ));
    assert!(matches!(
        n_squared_profile(&sa, &ct, &[0.0], 9.81, &mut n2, &mut p_mid),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        n_squared_profile(&sa, &ct, &p, 9.81, &mut [], &mut p_mid),
        Err(Error::InvalidInput { name: "n2", .. })
    ));
    assert!(matches!(
        n_squared_profile(&sa, &ct, &p, 9.81, &mut n2, &mut []),
        Err(Error::InvalidInput { name: "p_mid", .. })
    ));
}

#[test]
fn profile_stops_at_first_invalid_pair() {
    let mut n2 = [f64::NAN; 2];
    let mut p_mid = [f64::NAN; 2];
    let result = n_squared_profile(
        &[35.0_f64; 3],
        &[10.0, 9.0, 8.0],
        &[0.0, 100.0, 100.0],
        9.81,
        &mut n2,
        &mut p_mid,
    );
    assert!(matches!(
        result,
        Err(Error::InvalidInput { name: "p2", .. })
    ));
    assert!(n2[0] > 0.0);
    assert_eq!(p_mid[0].to_bits(), 50.0_f64.to_bits());
    assert!(n2[1].is_nan());
    assert!(p_mid[1].is_nan());
}
