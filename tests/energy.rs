//! Tests of the specific entropy, enthalpy, internal energy and isobaric heat capacity
//! (row ENERGY-T): the replay of every fixture row with the routes O and X, and properties
//! of the functions (route P).

mod common;

use ricemath_teos10::energy::{cp_t, enthalpy_t, entropy_t, internal_energy_t};
use ricemath_teos10::gibbs::gibbs;
use ricemath_teos10::{Error, Float};

fn replay_counts<T: Float>() -> [(usize, usize); 4] {
    let entropy = common::replay::<T, _>("entropy_t", |_, a| entropy_t(a[0], a[1], a[2]));
    let enthalpy = common::replay::<T, _>("enthalpy_t", |_, a| enthalpy_t(a[0], a[1], a[2]));
    let internal = common::replay::<T, _>("internal_energy_t", |_, a| {
        internal_energy_t(a[0], a[1], a[2])
    });
    let cp = common::replay::<T, _>("cp_t", |_, a| cp_t(a[0], a[1], a[2]));
    [
        (entropy.rows, entropy.error_rows),
        (enthalpy.rows, enthalpy.error_rows),
        (internal.rows, internal.error_rows),
        (cp.rows, cp.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_counts::<f64>(), COUNTS);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_counts::<f32>(), COUNTS);
}

/// The row counts (rows, error rows) of the four functions, the same in both fixture files.
const COUNTS: [(usize, usize); 4] = [(130, 6), (130, 6), (130, 6), (130, 6)];

/// Route P: `cp_t > 0`, and the entropy rises with `t`, for SA 0, 35 and 42, `t` from -2
/// to 40 in steps of 6, and `p` of 0 and 6000 dbar.
#[test]
fn heat_capacity_is_positive_and_entropy_rises() {
    for sa in [0.0, 35.0, 42.0] {
        for p in [0.0, 6000.0] {
            let mut previous: Option<f64> = None;
            for step in 0_i32..=7 {
                let t = -2.0 + f64::from(step) * 6.0;
                let cp = cp_t(sa, t, p).unwrap();
                assert!(cp > 0.0, "cp {sa} {t} {p}: {cp}");
                let eta = entropy_t(sa, t, p).unwrap();
                if let Some(before) = previous {
                    assert!(eta > before, "entropy {sa} {t} {p}: {eta} {before}");
                }
                previous = Some(eta);
            }
        }
    }
}

/// Route P: `enthalpy_t - internal_energy_t` equals `(P0 + 10^4 p) / rho` for six states.
#[test]
fn enthalpy_minus_internal_energy_is_pressure_work() {
    let states = [
        (0.0, 0.0, 0.0),
        (35.165_04, 0.0, 0.0),
        (35.0, 10.0, 1000.0),
        (42.0, 40.0, 6000.0),
        (10.0, -2.0, 2000.0),
        (20.0, 25.0, 8000.0),
    ];
    for (sa, t, p) in states {
        let rho = 1.0 / gibbs(0, 0, 1, sa, t, p).unwrap();
        let gap = enthalpy_t(sa, t, p).unwrap() - internal_energy_t(sa, t, p).unwrap();
        let work = (101_325.0 + 1e4 * p) / rho;
        let err = (gap - work).abs();
        assert!(
            err <= 1e-12 * work.abs(),
            "{sa} {t} {p}: {gap} {work} {err}"
        );
    }
}

/// Route P: at the reference state the entropy and the enthalpy are near 0.
///
/// The Gibbs coefficients leave a residual of about 1e-6 J/(kg K) and 3e-4 J/kg at
/// `(SSO, 0, 0)` (the fixture row at that state). The bounds sit one decade above it.
#[test]
fn reference_state_is_near_zero() {
    let eta = entropy_t(35.165_04_f64, 0.0, 0.0).unwrap();
    let h = enthalpy_t(35.165_04_f64, 0.0, 0.0).unwrap();
    assert!(eta.abs() < 1e-5, "{eta}");
    assert!(h.abs() < 1e-3, "{h}");
}

/// Route P: the f32 functions agree with the f64 functions at f32 inputs.
/// The heat capacity agrees within a relative `1e-4`.
#[test]
fn f32_agrees_with_f64() {
    for sa in [0.0_f32, 35.0, 42.0] {
        for t in [4.0_f32, 20.0, 40.0] {
            for p in [0.0_f32, 4000.0] {
                let (sa64, t64, p64) = (f64::from(sa), f64::from(t), f64::from(p));
                let cp32 = cp_t(sa, t, p).unwrap();
                let cp64 = cp_t(sa64, t64, p64).unwrap();
                let cp_err = (f64::from(cp32) - cp64).abs();
                assert!(
                    cp_err <= 1e-4 * cp64.abs(),
                    "cp {sa} {t} {p}: {cp32} {cp64}"
                );
                let samples = [
                    (
                        "entropy",
                        entropy_t(sa, t, p).unwrap(),
                        entropy_t(sa64, t64, p64).unwrap(),
                    ),
                    (
                        "enthalpy",
                        enthalpy_t(sa, t, p).unwrap(),
                        enthalpy_t(sa64, t64, p64).unwrap(),
                    ),
                    (
                        "internal_energy",
                        internal_energy_t(sa, t, p).unwrap(),
                        internal_energy_t(sa64, t64, p64).unwrap(),
                    ),
                ];
                for (name, a, b) in samples {
                    let err = (f64::from(a) - b).abs();
                    assert!(err <= 1e-4 * b.abs(), "{name} {sa} {t} {p}: {a} {b}");
                }
            }
        }
    }
}

/// The input checks come first, in the order of the arguments.
#[test]
fn checks_come_first() {
    assert!(matches!(
        cp_t(-1.0_f64, 0.0, 0.0),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
    assert!(matches!(
        entropy_t(35.0_f64, f64::INFINITY, 0.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(matches!(
        enthalpy_t(35.0_f64, 10.0, -1.0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
}

/// Given f32 states including cancellation and pure water, when energy is evaluated,
/// then each result is the single rounding of the f64 calculation at those exact inputs.
#[test]
fn f32_energy_rounds_f64_once() {
    for sa in [0.0_f32, 0.01, 35.165_04, 42.0] {
        for t in [-2.0_f32, 0.0, 3.5, 40.0] {
            for p in [0.0_f32, 2000.0, 8000.0, 10000.0] {
                let args = (f64::from(sa), f64::from(t), f64::from(p));
                for (got, wide) in [
                    (enthalpy_t(sa, t, p), enthalpy_t(args.0, args.1, args.2)),
                    (
                        internal_energy_t(sa, t, p),
                        internal_energy_t(args.0, args.1, args.2),
                    ),
                ] {
                    assert_eq!(
                        got.unwrap().to_bits(),
                        f32::from_f64(wide.unwrap()).to_bits()
                    );
                }
            }
        }
    }
}
