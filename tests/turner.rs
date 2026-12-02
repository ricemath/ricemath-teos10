//! Turner angle, stability ratio, their profile and gravity from latitude and height.
#![cfg(test)]

use ricemath_teos10::stability::{grav, stability_ratio, turner_angle, turner_profile};
use ricemath_teos10::{Error, Float};

const F64_ROWS: &str = include_str!("data/turner.tsv");
const F32_ROWS: &str = include_str!("data/turner_f32.tsv");
const NAMES: [&str; 3] = ["turner_angle", "stability_ratio", "grav"];

fn call<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match (name, a) {
        ("turner_angle", &[a1, a2, a3, a4, a5, a6]) => turner_angle(a1, a2, a3, a4, a5, a6),
        ("stability_ratio", &[a1, a2, a3, a4, a5, a6]) => stability_ratio(a1, a2, a3, a4, a5, a6),
        ("grav", &[lat, z]) => grav(lat, z),
        _ => panic!("unknown row {name} with {} arguments", a.len()),
    }
}

fn num(field: &str) -> f64 {
    field.parse().unwrap()
}

/// Checks one row (columns: function variant a1 .. a6 error o `o_dec` scale k x).
fn check<T: Float>(line: &str) -> Option<String> {
    let f: Vec<&str> = line.split('\t').collect();
    let &[name, _, a1, a2, a3, a4, a5, a6, error, o, _, scale, k, x] = f.as_slice() else {
        panic!("bad row {line:?}");
    };
    let args: Vec<T> = [a1, a2, a3, a4, a5, a6]
        .iter()
        .filter(|v| **v != "-")
        .map(|v| T::from_f64(num(v)))
        .collect();
    let got = call(name, &args);
    if error != "-" {
        let ok = match (error.strip_prefix("InvalidInput:"), &got) {
            (Some(want), Err(Error::InvalidInput { name, .. })) => *name == want,
            (None, Err(Error::NoValue { .. })) => error == "NoValue",
            _ => false,
        };
        return (!ok).then(|| format!("{line}: got {got:?}"));
    }
    let Ok(y) = got else {
        return Some(format!("{line}: got {got:?}"));
    };
    let y = y.to_f64();
    let o = num(o);
    let bound = num(k) * T::EPSILON.to_f64() * num(scale);
    let near_o = (y - o).abs() <= bound;
    let near_x = x == "-" || (y - num(x)).abs() <= bound + (num(x) - o).abs();
    (!(near_o && near_x)).then(|| format!("{line}: got {y:e}, bound {bound:e}"))
}

/// Replays a file: every function has value rows and error rows.
fn replay<T: Float>(text: &str) {
    let rows: Vec<&str> = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .collect();
    for name in NAMES {
        let of_name = rows.iter().filter(|l| l.split('\t').next() == Some(name));
        let (errors, values): (Vec<&&str>, Vec<&&str>) =
            of_name.partition(|l| l.contains("InvalidInput:") || l.contains("\tNoValue\t"));
        assert!(values.len() >= 21, "{name}: {} value rows", values.len());
        assert!(errors.len() >= 7, "{name}: {} error rows", errors.len());
    }
    let failures: Vec<String> = rows.iter().filter_map(|l| check::<T>(l)).collect();
    assert!(
        failures.is_empty(),
        "{} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn replay_f64() {
    replay::<f64>(F64_ROWS);
}

#[test]
fn replay_f32() {
    replay::<f32>(F32_ROWS);
}

const SA: [f64; 4] = [35.0, 34.97, 34.9, 35.2];
const CT: [f64; 4] = [15.0, 14.8, 14.0, 14.5];
const P: [f64; 4] = [0.0, 10.0, 100.0, 300.0];

/// Route P: the profile equals the pair functions bit for bit.
#[test]
fn profile_equals_pairs() {
    let (mut tu, mut rr, mut mid) = ([0.0; 3], [0.0; 3], [0.0; 3]);
    turner_profile(&SA, &CT, &P, &mut tu, &mut rr, &mut mid).unwrap();
    for i in 0..3 {
        let (a, b) = (i, i + 1);
        let t = turner_angle(SA[a], CT[a], P[a], SA[b], CT[b], P[b]).unwrap();
        let r = stability_ratio(SA[a], CT[a], P[a], SA[b], CT[b], P[b]).unwrap();
        assert_eq!(tu[i].to_bits(), t.to_bits());
        assert_eq!(rr[i].to_bits(), r.to_bits());
        assert_eq!(mid[i], f64::midpoint(P[a], P[b]));
    }
}

/// Route P: `R_rho = -tan(Tu + 45 deg)`.
#[test]
fn ratio_from_angle() {
    for i in 0..3 {
        let (a, b) = (i, i + 1);
        let t = turner_angle(SA[a], CT[a], P[a], SA[b], CT[b], P[b]).unwrap();
        let r = stability_ratio(SA[a], CT[a], P[a], SA[b], CT[b], P[b]).unwrap();
        let want = -libm::tan((t + 45.0).to_radians());
        assert!((r - want).abs() <= 1e-9 * (1.0 + r.abs()), "{r} vs {want}");
    }
}

/// Route P: gravity at the equator surface, and the limits of its inputs.
#[test]
fn grav_equator_and_errors() {
    assert_eq!(grav(0.0_f64, 0.0).unwrap(), 9.780_327);
    assert!(grav(90.0_f64, 0.0).unwrap() > grav(0.0, 0.0).unwrap());
    assert!(grav(45.0_f64, -5000.0).unwrap() > grav(45.0, 0.0).unwrap());
    assert!(matches!(
        grav(90.5_f64, 0.0),
        Err(Error::InvalidInput { name: "lat", .. })
    ));
    assert!(matches!(
        grav(0.0_f64, 1.0),
        Err(Error::InvalidInput { name: "z", .. })
    ));
}

/// Route P: the profile checks its lengths in order.
#[test]
fn profile_length_errors() {
    let name_of = |r: Result<(), Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    let (mut a, mut b, mut c) = ([0.0; 3], [0.0; 3], [0.0; 3]);
    assert_eq!(
        name_of(turner_profile(&SA[..1], &CT, &P, &mut a, &mut b, &mut c)),
        "sa"
    );
    assert_eq!(
        name_of(turner_profile(&SA, &CT[..3], &P, &mut a, &mut b, &mut c)),
        "ct"
    );
    assert_eq!(
        name_of(turner_profile(&SA, &CT, &P[..3], &mut a, &mut b, &mut c)),
        "p"
    );
    assert_eq!(
        name_of(turner_profile(&SA, &CT, &P, &mut a[..2], &mut b, &mut c)),
        "tu"
    );
    assert_eq!(
        name_of(turner_profile(&SA, &CT, &P, &mut a, &mut b[..2], &mut c)),
        "rsubrho"
    );
    assert_eq!(
        name_of(turner_profile(&SA, &CT, &P, &mut a, &mut b, &mut c[..2])),
        "p_mid"
    );
}

/// Route P: each `f32` function is near the `f64` function.
#[test]
fn f32_near_f64() {
    let t32 = turner_angle(35.0_f32, 15.0, 0.0, 34.97, 14.8, 10.0).unwrap();
    let t64 = turner_angle(35.0_f64, 15.0, 0.0, 34.97, 14.8, 10.0).unwrap();
    assert!((f64::from(t32) - t64).abs() <= 1e-3 * t64.abs());
    let r32 = stability_ratio(35.0_f32, 15.0, 0.0, 34.97, 14.8, 10.0).unwrap();
    let r64 = stability_ratio(35.0_f64, 15.0, 0.0, 34.97, 14.8, 10.0).unwrap();
    assert!((f64::from(r32) - r64).abs() <= 1e-3 * r64.abs());
    let g32 = grav(30.0_f32, -1000.0).unwrap();
    let g64 = grav(30.0_f64, -1000.0).unwrap();
    assert!((f64::from(g32) - g64).abs() <= 1e-5 * g64);
}
