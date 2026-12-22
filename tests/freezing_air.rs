//! Air-saturated freezing temperature: fixture replay (route O), stated values (route X), properties (P).
use ricemath_teos10::freezing::{ct_freezing, t_freezing};
use ricemath_teos10::freezing_air::{ct_freezing_air, t_freezing_air};
use ricemath_teos10::{Error, Float};

const F64: &str = include_str!("data/freezing_air.tsv");
const F32: &str = include_str!("data/freezing_air_f32.tsv");

fn call<T: Float>(name: &str, sa: T, p: T, f: T) -> Result<T, Error> {
    match name {
        "t_freezing_air" => t_freezing_air(sa, p, f),
        "ct_freezing_air" => ct_freezing_air(sa, p, f),
        _ => panic!("unknown function {name}"),
    }
}

/// Replays a file: route O `|y - o| <= k eps scale`; error rows must name the argument.
fn replay<T: Float>(text: &str) -> (usize, usize) {
    let (mut rows, mut errors) = (0, 0);
    let eps = T::EPSILON.to_f64();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 8, "bad row {line}");
        let num = |s: &str| s.parse::<f64>().unwrap();
        let got = call(
            f[0],
            T::from_f64(num(f[1])),
            T::from_f64(num(f[2])),
            T::from_f64(num(f[3])),
        );
        rows += 1;
        if f[4] != "-" {
            errors += 1;
            let want = f[4].strip_prefix("InvalidInput:").unwrap();
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{line}: got {got:?}"
            );
            continue;
        }
        let y = got.unwrap_or_else(|e| panic!("{line}: {e:?}")).to_f64();
        let bound = num(f[7]) * eps * num(f[6]);
        assert!((y - num(f[5])).abs() <= bound, "{line}: route O got {y:e}");
    }
    (rows, errors)
}

#[test]
fn replay_f64() {
    assert_eq!(replay::<f64>(F64), (110, 14));
}

#[test]
fn replay_f32() {
    assert_eq!(replay::<f32>(F32), (110, 14));
}

#[test]
fn stated_values_of_the_manual_are_met() {
    // Manual section 3.33: about 2.4 mK for pure water and 1.9 mK at SA = 35.16504 g/kg.
    for (sa, want) in [(0.0_f64, 2.4e-3), (35.16504, 1.9e-3)] {
        let drop = t_freezing(sa, 0.0).unwrap() - t_freezing_air(sa, 0.0, 1.0).unwrap();
        assert!((drop - want).abs() < 1e-12, "{sa}: {drop}");
    }
}

#[test]
fn fraction_zero_equals_the_air_free_functions_bit_for_bit() {
    for sa in [0.0_f64, 10.0, 35.0, 40.0] {
        for p in [0.0, 1000.0, 5000.0] {
            let t = t_freezing_air(sa, p, 0.0).unwrap();
            assert_eq!(t.to_bits(), t_freezing(sa, p).unwrap().to_bits());
            let c = ct_freezing_air(sa, p, 0.0).unwrap();
            assert_eq!(c.to_bits(), ct_freezing(sa, p).unwrap().to_bits());
        }
    }
}

#[test]
fn lowering_is_linear_in_the_fraction_and_decreases_the_result() {
    let free = t_freezing(20.0_f64, 100.0).unwrap();
    let half = t_freezing_air(20.0_f64, 100.0, 0.5).unwrap();
    let full = t_freezing_air(20.0_f64, 100.0, 1.0).unwrap();
    assert!(full < half && half < free);
    assert!(((free - half) * 2.0 - (free - full)).abs() < 1e-14);
}

#[test]
fn each_limited_argument_has_an_invalid_case() {
    for (sa, p, f, name) in [
        (-1.0_f64, 0.0, 0.5, "sa"),
        (35.0, -1.0, 0.5, "p"),
        (35.0, 0.0, 1.5, "saturation_fraction"),
        (35.0, 0.0, -0.5, "saturation_fraction"),
    ] {
        for r in [t_freezing_air(sa, p, f), ct_freezing_air(sa, p, f)] {
            assert!(matches!(r, Err(Error::InvalidInput { name: n, .. }) if n == name));
        }
    }
}
