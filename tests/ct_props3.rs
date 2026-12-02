//! Exact CT properties: oracle replay and round-trip, reference and maximum properties.
#![cfg(test)]
use ricemath_teos10::ct_props::{
    ct_maxdensity, dynamic_enthalpy, rho, sa_from_rho, specvol_anom_standard,
};
use ricemath_teos10::{Error, Float};
const F64_ROWS: &str = include_str!("data/ct_props3.tsv");
const F32_ROWS: &str = include_str!("data/ct_props3_f32.tsv");
const NAMES: [&str; 4] = [
    "specvol_anom_standard",
    "dynamic_enthalpy",
    "sa_from_rho",
    "ct_maxdensity",
];
fn call<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match (name, a) {
        ("specvol_anom_standard", &[sa, ct, p]) => specvol_anom_standard(sa, ct, p),
        ("dynamic_enthalpy", &[sa, ct, p]) => dynamic_enthalpy(sa, ct, p),
        ("sa_from_rho", &[r, ct, p]) => sa_from_rho(r, ct, p),
        ("ct_maxdensity", &[sa, p]) => ct_maxdensity(sa, p),
        _ => panic!("unknown row {name}"),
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
        let ok = if error == "NoValue" {
            matches!(got, Err(Error::NoValue { .. }))
        } else {
            let want = error.strip_prefix("InvalidInput:").unwrap();
            matches!(got, Err(Error::InvalidInput { name, .. }) if name == want)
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
            of_name.partition(|l| l.contains("InvalidInput:"));
        assert!(values.len() >= 9, "{name}: {} value rows", values.len());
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

/// Route P: density inversion includes the pure-water boundary.
#[test]
fn density_round_trip() {
    for sa in [0.0, 1e-6, 10.0, 35.165_04, 40.0] {
        for ct in [-1.0, 5.0, 20.0] {
            for p in [0.0, 1000.0, 4000.0] {
                let back = sa_from_rho(rho(sa, ct, p).unwrap(), ct, p).unwrap();
                assert!((back - sa).abs() < 1e-9, "{sa} {ct} {p}: {back}");
            }
        }
    }
}
/// Route P: reference anomaly and surface dynamic enthalpy vanish.
#[test]
fn reference_identities() {
    for p in [0.0, 1000.0, 4000.0] {
        assert_eq!(specvol_anom_standard(35.165_04_f64, 0.0, p).unwrap(), 0.0);
        assert_eq!(
            specvol_anom_standard(35.165_04_f32, 0.0, f32::from_f64(p)).unwrap(),
            0.0
        );
    }
    for sa in [0.0, 10.0, 35.165_04, 40.0] {
        for ct in [-1.0, 5.0, 20.0] {
            assert!(dynamic_enthalpy(sa, ct, 0.0).unwrap().abs() < 1e-8);
            assert!(
                dynamic_enthalpy(f32::from_f64(sa), f32::from_f64(ct), 0.0)
                    .unwrap()
                    .abs()
                    < 0.1
            );
        }
    }
}
/// Route P: a stationary density is a maximum; missing brackets have no value.
#[test]
fn maximum_and_domain_errors() {
    for sa in [0.0, 20.0, 35.0] {
        for p in [0.0, 1000.0, 4000.0] {
            match ct_maxdensity(sa, p) {
                Ok(ct) => {
                    let peak = rho(sa, ct, p).unwrap();
                    assert!(peak > rho(sa, ct - 0.5, p).unwrap());
                    assert!(peak > rho(sa, ct + 0.5, p).unwrap());
                }
                Err(e) => assert!(matches!(e, Error::NoValue { .. })),
            }
        }
    }
    assert!(matches!(
        ct_maxdensity(120.0_f64, 0.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        sa_from_rho(900.0_f64, 10.0, 0.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        sa_from_rho(0.0_f64, 5.0, 0.0),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        sa_from_rho(-1.0_f64, f64::NAN, -1.0),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        ct_maxdensity(-1.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
}
