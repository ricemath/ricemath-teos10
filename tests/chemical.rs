//! Tests of the chemical potentials and the dilution coefficient: fixture replay (routes O
//! and X) and properties of the functions (route P).

mod common;

use ricemath_teos10::chemical::{
    chem_potential_relative_t, chem_potential_water_t, dilution_coefficient_t,
};
use ricemath_teos10::{Error, Float, gibbs};

/// The row counts (rows, error rows) of the three functions, the same in both fixture files.
const COUNTS: [(usize, usize); 3] = [(130, 6), (107, 7), (107, 7)];

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    let water = common::replay::<T, _>("chem_potential_water_t", |_, a| {
        chem_potential_water_t(a[0], a[1], a[2])
    });
    let relative = common::replay::<T, _>("chem_potential_relative_t", |_, a| {
        chem_potential_relative_t(a[0], a[1], a[2])
    });
    let dilution = common::replay::<T, _>("dilution_coefficient_t", |_, a| {
        dilution_coefficient_t(a[0], a[1], a[2])
    });
    [
        (water.rows, water.error_rows),
        (relative.rows, relative.error_rows),
        (dilution.rows, dilution.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS);
}

/// `|got - expect| <= rel * |expect|`. `expect` is not 0 at the states these tests use.
fn assert_rel(got: f64, expect: f64, rel: f64, what: &str) {
    let scale = expect.abs();
    assert!(scale > 0.0, "{what}: expect is 0");
    let err = (got - expect).abs() / scale;
    assert!(
        err <= rel,
        "{what}: got {got} expect {expect} relative {err} bound {rel}"
    );
}

/// Route P: at SA = 0 the chemical potential of water is `g / 1000`.
#[test]
fn pure_water_is_gibbs_over_1000() {
    let pairs = [
        (-2.0, 0.0),
        (0.0, 0.0),
        (4.0, 1000.0),
        (15.0, 4000.0),
        (30.0, 10000.0),
        (40.0, 1000.0),
    ];
    for (t, p) in pairs {
        let mu = chem_potential_water_t(0.0, t, p).unwrap();
        let g = gibbs(0, 0, 0, 0.0, t, p).unwrap() / 1000.0;
        assert_rel(mu, g, 4.0 * f64::EPSILON, "pure water");
    }
}

/// Route P: the central difference of the water potential in SA equals `-D / 1000`.
#[test]
fn central_difference_matches_minus_dilution() {
    let step = 1e-3;
    let t = 10.0;
    let p = 1000.0;
    for sa in [10.0, 35.0, 42.0] {
        let plus = chem_potential_water_t(sa + step, t, p).unwrap();
        let minus = chem_potential_water_t(sa - step, t, p).unwrap();
        let slope = (plus - minus) / (2.0 * step);
        let deriv = -dilution_coefficient_t(sa, t, p).unwrap() / 1000.0;
        assert_rel(slope, deriv, 1e-6, "central difference");
    }
}

/// Route P: the dilution coefficient is positive over the stated states.
#[test]
fn dilution_coefficient_is_positive() {
    for sa in [1.0, 20.0, 42.0] {
        for t in [-2.0, 20.0, 40.0] {
            for p in [0.0, 1000.0] {
                let d = dilution_coefficient_t(sa, t, p).unwrap();
                assert!(d > 0.0, "{sa} {t} {p}: {d}");
            }
        }
    }
}

/// Route P: each f32 function agrees with the f64 function at f32 inputs.
#[test]
fn f32_agrees_with_f64() {
    let states = [
        (10.0_f32, -2.0, 0.0),
        (35.0, 10.0, 1000.0),
        (42.0, 20.0, 4000.0),
        (1.0, 40.0, 10000.0),
    ];
    for (sa, t, p) in states {
        let (sa64, t64, p64) = (f64::from(sa), f64::from(t), f64::from(p));
        assert_rel(
            f64::from(chem_potential_water_t(sa, t, p).unwrap()),
            chem_potential_water_t(sa64, t64, p64).unwrap(),
            1e-4,
            "water f32",
        );
        assert_rel(
            f64::from(chem_potential_relative_t(sa, t, p).unwrap()),
            chem_potential_relative_t(sa64, t64, p64).unwrap(),
            1e-4,
            "relative f32",
        );
        assert_rel(
            f64::from(dilution_coefficient_t(sa, t, p).unwrap()),
            dilution_coefficient_t(sa64, t64, p64).unwrap(),
            1e-4,
            "dilution f32",
        );
    }
    let mu32 = chem_potential_water_t(0.0_f32, 4.0, 1000.0).unwrap();
    let mu64 = chem_potential_water_t(0.0, 4.0, 1000.0).unwrap();
    assert_rel(f64::from(mu32), mu64, 1e-4, "pure water f32");
}

/// The input checks come first, in the order of the arguments.
#[test]
fn checks_come_first() {
    assert!(matches!(
        dilution_coefficient_t(0.0_f64, 10.0, 0.0),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
    assert!(matches!(
        chem_potential_water_t(35.0_f64, 10.0, -1.0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        chem_potential_relative_t(0.0_f32, 10.0, 0.0),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
    // `check_state` accepts `sa = 0`, so a negative pressure is named before the `sa > 0` check.
    assert!(matches!(
        chem_potential_relative_t(0.0_f64, 10.0, -1.0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        chem_potential_water_t(f64::NAN, f64::INFINITY, -1.0),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
    assert!(chem_potential_water_t(0.0_f64, 10.0, 0.0).is_ok());
}
