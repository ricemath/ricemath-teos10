//! Sigma1 to sigma4, enthalpy, internal energy, kappa and alpha/beta from (SA, CT, p).
#![cfg(test)]

use ricemath_teos10::ct_props::{
    alpha_on_beta, enthalpy, internal_energy, kappa, rho, sigma1, sigma2, sigma3, sigma4, specvol,
};
use ricemath_teos10::{Error, Float};

const F64_ROWS: &str = include_str!("data/ct_props2.tsv");
const F32_ROWS: &str = include_str!("data/ct_props2_f32.tsv");
const NAMES: [&str; 8] = [
    "sigma1",
    "sigma2",
    "sigma3",
    "sigma4",
    "enthalpy",
    "internal_energy",
    "kappa",
    "alpha_on_beta",
];

fn call<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match (name, a) {
        ("sigma1", &[sa, ct]) => sigma1(sa, ct),
        ("sigma2", &[sa, ct]) => sigma2(sa, ct),
        ("sigma3", &[sa, ct]) => sigma3(sa, ct),
        ("sigma4", &[sa, ct]) => sigma4(sa, ct),
        ("enthalpy", &[sa, ct, p]) => enthalpy(sa, ct, p),
        ("internal_energy", &[sa, ct, p]) => internal_energy(sa, ct, p),
        ("kappa", &[sa, ct, p]) => kappa(sa, ct, p),
        ("alpha_on_beta", &[sa, ct, p]) => alpha_on_beta(sa, ct, p),
        _ => panic!("unknown row {name} with {} arguments", a.len()),
    }
}

fn num(field: &str) -> f64 {
    field.parse().unwrap()
}

/// Checks one row (columns: function variant a1 a2 a3 error o `o_dec` scale k x).
fn check<T: Float>(line: &str) -> Option<String> {
    let f: Vec<&str> = line.split('\t').collect();
    let &[name, _, a1, a2, a3, error, o, _, scale, k, x] = f.as_slice() else {
        panic!("bad row {line:?}");
    };
    let args: Vec<T> = [a1, a2, a3]
        .iter()
        .filter(|v| **v != "-")
        .map(|v| T::from_f64(num(v)))
        .collect();
    let got = call(name, &args);
    if error != "-" {
        let want = error.strip_prefix("InvalidInput:").unwrap();
        let ok = matches!(got, Err(Error::InvalidInput { name, .. }) if name == want);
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
            of_name.partition(|l| l.contains("InvalidInput:"));
        assert!(values.len() >= 16, "{name}: {} value rows", values.len());
        assert!(errors.len() >= 4, "{name}: {} error rows", errors.len());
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

/// Route P: `sigmaN` equals `rho` at N thousand dbar minus 1000, bit for bit.
fn sigma_bits<T: Float>() {
    type Sigma<T> = fn(T, T) -> Result<T, Error>;
    let all: [(Sigma<T>, f64); 4] = [
        (sigma1, 1000.0),
        (sigma2, 2000.0),
        (sigma3, 3000.0),
        (sigma4, 4000.0),
    ];
    for (sa, ct) in [(0.0, 4.0), (35.0, 3.0), (35.165_04, 15.0), (42.0, 30.0)] {
        let (sa, ct) = (T::from_f64(sa), T::from_f64(ct));
        for (sigma, p) in all {
            let want = rho(sa, ct, T::from_f64(p)).unwrap() - T::from_f64(1000.0);
            let got = sigma(sa, ct).unwrap();
            assert_eq!(got.to_f64().to_bits(), want.to_f64().to_bits());
        }
    }
}

#[test]
fn sigma_matches_density() {
    sigma_bits::<f64>();
    sigma_bits::<f32>();
}

/// Route P: `kappa > 0` and `u = h - (P0 + DBAR_TO_PA p) v`, also at the grid edges.
#[test]
fn kappa_positive_and_internal_energy_identity() {
    for sa in [0.0, 1e-6, 35.165_04, 120.0] {
        for ct in [-1.5, 10.0, 30.0] {
            for p in [0.0, 1000.0, 10_000.0] {
                assert!(kappa(sa, ct, p).unwrap() > 0.0, "{sa} {ct} {p}");
                let h = enthalpy(sa, ct, p).unwrap();
                let pv = (101_325.0 + 1e4 * p) * specvol(sa, ct, p).unwrap();
                let u = internal_energy(sa, ct, p).unwrap();
                // Rounding of the term sums: a few EPSILON times |h| + |pv| + 1e5 J/kg.
                let bound = 64.0 * f64::EPSILON * (h.abs() + pv.abs() + 1e5);
                assert!((u - (h - pv)).abs() <= bound, "{sa} {ct} {p}: {u}");
            }
        }
    }
}

fn agrees(got: Result<f32, Error>, expect: Result<f64, Error>) {
    let (got, expect) = (f64::from(got.unwrap()), expect.unwrap());
    assert!(
        (got - expect).abs() <= 1e-4 * expect.abs(),
        "{got} vs {expect}"
    );
}

/// Route P: each `f32` function is near the `f64` function.
#[test]
fn f32_near_f64() {
    for sa in [20.0_f32, 35.0] {
        for ct in [10.0_f32, 15.0] {
            let (x, y) = (f64::from(sa), f64::from(ct));
            agrees(sigma1(sa, ct), sigma1(x, y));
            agrees(sigma2(sa, ct), sigma2(x, y));
            agrees(sigma3(sa, ct), sigma3(x, y));
            agrees(sigma4(sa, ct), sigma4(x, y));
            for p in [0.0_f32, 4000.0] {
                let z = f64::from(p);
                agrees(enthalpy(sa, ct, p), enthalpy(x, y, z));
                agrees(internal_energy(sa, ct, p), internal_energy(x, y, z));
                agrees(kappa(sa, ct, p), kappa(x, y, z));
                agrees(alpha_on_beta(sa, ct, p), alpha_on_beta(x, y, z));
            }
        }
    }
}

/// Input errors come in argument order; the zero salinity of `alpha_on_beta` is an `sa` error.
#[test]
fn checks_come_first() {
    let name_of = |r: Result<f64, Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    assert_eq!(name_of(enthalpy(-1.0, f64::NAN, -1.0)), "sa");
    assert_eq!(name_of(internal_energy(35.0, f64::NAN, -1.0)), "ct");
    assert_eq!(name_of(kappa(35.0, 1.0, f64::INFINITY)), "p");
    assert_eq!(name_of(sigma4(-1.0, f64::NAN)), "sa");
    assert_eq!(name_of(alpha_on_beta(0.0, 10.0, 0.0)), "sa");
}
