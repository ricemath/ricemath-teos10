//! Entropy conversions: fixture replay (routes O and X) and properties (route P).

use ricemath_teos10::conservative::{
    ct_from_entropy, entropy_from_ct, entropy_from_pt, pt_from_entropy,
};
use ricemath_teos10::{Error, Float};

const F64_ROWS: &str = include_str!("data/entropy_conv.tsv");
const F32_ROWS: &str = include_str!("data/entropy_conv_f32.tsv");
/// Value rows and error rows of each function in each file.
const COUNTS: (usize, usize) = (20, 6);

type Function<T> = fn(T, T) -> Result<T, Error>;

fn functions<T: Float>() -> [(&'static str, &'static str, Function<T>); 4] {
    [
        ("entropy_from_pt", "pt", entropy_from_pt::<T>),
        ("pt_from_entropy", "entropy", pt_from_entropy::<T>),
        ("entropy_from_ct", "ct", entropy_from_ct::<T>),
        ("ct_from_entropy", "entropy", ct_from_entropy::<T>),
    ]
}

fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// Checks one row `function a1 a2 error o scale k x`; returns whether it is an error row.
fn check_row<T: Float>(f: Function<T>, row: &[&str]) -> bool {
    let got = f(T::from_f64(num(row[1])), T::from_f64(num(row[2])));
    if let Some(want) = row[3].strip_prefix("InvalidInput:") {
        assert!(
            matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
            "{row:?}: {got:?}"
        );
        return true;
    }
    assert_eq!(row[3], "-", "{row:?}: unknown error column");
    let y = got.unwrap_or_else(|e| panic!("{row:?}: {e}")).to_f64();
    let (o, x) = (num(row[4]), num(row[7]));
    let bound = num(row[6]) * T::EPSILON.to_f64() * num(row[5]);
    assert!((y - o).abs() <= bound, "{row:?}: route O: got {y:e}");
    assert!(
        (y - x).abs() <= bound + (x - o).abs(),
        "{row:?}: route X: got {y:e}"
    );
    false
}

fn replay<T: Float>(text: &str) {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\ta1\ta2\terror\to\tscale\tk\tx")
    );
    let rows: Vec<Vec<&str>> = lines.map(|l| l.split('\t').collect()).collect();
    let mut total = 0;
    for (name, _, f) in functions::<T>() {
        let (mut values, mut errors) = (0, 0);
        for row in rows.iter().filter(|r| r[0] == name) {
            if check_row(f, row) {
                errors += 1;
            } else {
                values += 1;
            }
        }
        assert_eq!((values, errors), COUNTS, "{name}");
        total += values + errors;
    }
    assert_eq!(total, rows.len(), "rows of an unknown function");
}

#[test]
fn replay_f64() {
    replay::<f64>(F64_ROWS);
}

#[test]
fn replay_f32() {
    replay::<f32>(F32_ROWS);
}

const SALINITIES: [f32; 4] = [0.0, 10.0, 35.16504, 42.0];
const TEMPERATURES: [f32; 5] = [-2.0, 0.0, 10.0, 25.0, 40.0];

#[test]
fn round_trips_from_pt_and_ct() {
    for sa in SALINITIES.map(f64::from) {
        for x in TEMPERATURES.map(f64::from) {
            let pt = pt_from_entropy(sa, entropy_from_pt(sa, x).unwrap()).unwrap();
            assert!((pt - x).abs() <= 1e-12, "pt {sa} {x}: {pt}");
            let ct = ct_from_entropy(sa, entropy_from_ct(sa, x).unwrap()).unwrap();
            assert!((ct - x).abs() <= 1e-12, "ct {sa} {x}: {ct}");
        }
    }
}

#[test]
fn entropy_rises_with_potential_temperature() {
    for sa in SALINITIES.map(f64::from) {
        let mut last = entropy_from_pt(sa, -5.0).unwrap();
        for pt in TEMPERATURES.map(f64::from) {
            let entropy = entropy_from_pt(sa, pt).unwrap();
            assert!(entropy > last, "{sa} {pt}");
            last = entropy;
        }
    }
}

#[test]
fn f32_agrees_with_f64() {
    for sa in SALINITIES {
        for x in TEMPERATURES {
            let (sa64, x64) = (f64::from(sa), f64::from(x));
            // Entropy is compared in J/(kg K): 1e-4 degrees C is about 1.5e-3 J/(kg K).
            let a = entropy_from_pt(sa, x).unwrap();
            let b = entropy_from_pt(sa64, x64).unwrap();
            assert!((f64::from(a) - b).abs() <= 2e-3, "{sa} {x}: {a} {b}");
            let back = pt_from_entropy(sa, a).unwrap();
            assert!((back - x).abs() <= 1e-4, "{sa} {x}: {back}");
            let a = entropy_from_ct(sa, x).unwrap();
            let b = entropy_from_ct(sa64, x64).unwrap();
            assert!((f64::from(a) - b).abs() <= 2e-3, "{sa} {x}: {a} {b}");
            let back = ct_from_entropy(sa, a).unwrap();
            assert!((back - x).abs() <= 1e-4, "{sa} {x}: {back}");
        }
    }
}

fn argument_order<T: Float>() {
    let sa = T::from_f64(35.0);
    for (name, other, f) in functions::<T>() {
        for bad in [T::from_f64(-1.0), T::NAN, T::from_f64(f64::INFINITY)] {
            let got = f(bad, T::NAN);
            assert!(
                matches!(got, Err(Error::InvalidInput { name: "sa", .. })),
                "{name}: {got:?}"
            );
        }
        for bad in [
            T::NAN,
            T::from_f64(f64::INFINITY),
            T::from_f64(f64::NEG_INFINITY),
        ] {
            let got = f(sa, bad);
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == other),
                "{name}: {got:?}"
            );
        }
    }
}

#[test]
fn invalid_inputs_are_checked_in_argument_order() {
    argument_order::<f64>();
    argument_order::<f32>();
}
