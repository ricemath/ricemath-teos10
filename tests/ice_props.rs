//! Ice Ih properties: fixture replay (routes O and X, error rows) and properties (route P).
use ricemath_teos10::ice::{
    alpha_wrt_t_ice, cp_ice, enthalpy_ice, entropy_ice, internal_energy_ice, kappa_t_ice,
    pt0_from_t_ice, rho_ice, specvol_ice,
};
use ricemath_teos10::{Error, Float};

const F64: &str = include_str!("data/ice_props.tsv");
const F32: &str = include_str!("data/ice_props_f32.tsv");

const NAMES: [&str; 8] = [
    "entropy_ice",
    "enthalpy_ice",
    "internal_energy_ice",
    "cp_ice",
    "specvol_ice",
    "alpha_wrt_t_ice",
    "kappa_t_ice",
    "pt0_from_t_ice",
];

fn call<T: Float>(name: &str, t: T, p: T) -> Result<T, Error> {
    match name {
        "entropy_ice" => entropy_ice(t, p),
        "enthalpy_ice" => enthalpy_ice(t, p),
        "internal_energy_ice" => internal_energy_ice(t, p),
        "cp_ice" => cp_ice(t, p),
        "specvol_ice" => specvol_ice(t, p),
        "alpha_wrt_t_ice" => alpha_wrt_t_ice(t, p),
        "kappa_t_ice" => kappa_t_ice(t, p),
        "pt0_from_t_ice" => pt0_from_t_ice(t, p),
        _ => panic!("unknown function {name}"),
    }
}

/// Replays a file: route O `|y - o| <= k eps scale`, route X `|y - x| <= k eps scale + |x - o|`.
fn replay<T: Float>(text: &str) {
    let eps = T::EPSILON.to_f64();
    let mut values = [0_usize; 8];
    let mut errors = [0_usize; 8];
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 8, "bad row {line}");
        let num = |s: &str| s.parse::<f64>().unwrap();
        let got = call(f[0], T::from_f64(num(f[1])), T::from_f64(num(f[2])));
        let index = NAMES.iter().position(|n| *n == f[0]).unwrap();
        if f[3] != "-" {
            errors[index] += 1;
            let want = f[3].strip_prefix("InvalidInput:").unwrap();
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{line}: got {got:?}"
            );
            continue;
        }
        values[index] += 1;
        let y = got.unwrap_or_else(|e| panic!("{line}: {e:?}")).to_f64();
        let (o, scale, k, x) = (num(f[4]), num(f[5]), num(f[6]), num(f[7]));
        let bound = k * eps * scale;
        assert!((y - o).abs() <= bound, "{line}: route O got {y:e}");
        assert!(
            (y - x).abs() <= bound + (x - o).abs(),
            "{line}: route X got {y:e}"
        );
    }
    assert_eq!(values, [24; 8]);
    assert_eq!(errors, [5; 8]);
}

#[test]
fn replay_f64() {
    replay::<f64>(F64);
}

#[test]
fn replay_f32() {
    replay::<f32>(F32);
}

#[test]
fn signs_and_identities() {
    for t in [-40.0_f64, -30.0, -20.0, -10.0, -2.0, 0.0] {
        for p in [0.0, 1000.0, 5000.0, 10000.0] {
            assert!(cp_ice(t, p).unwrap() > 0.0, "{t} {p}");
            assert!(kappa_t_ice(t, p).unwrap() > 0.0, "{t} {p}");
            let one = specvol_ice(t, p).unwrap() * rho_ice(t, p).unwrap();
            assert!((one - 1.0).abs() <= 4.0 * f64::EPSILON, "{t} {p}: {one}");
        }
        let back = pt0_from_t_ice(t, 0.0).unwrap();
        assert!((back - t).abs() <= 1e-12, "{t}: {back}");
    }
}

#[test]
fn f32_is_near_f64() {
    for t in [-40.0_f32, -10.0, 0.0] {
        for p in [0.0_f32, 5000.0, 10000.0] {
            for name in NAMES {
                let a = f64::from(call(name, t, p).unwrap());
                let b = call(name, f64::from(t), f64::from(p)).unwrap();
                // The absolute term covers values that cross zero (near t = 0).
                assert!(
                    (a - b).abs() <= 1e-4 * b.abs() + 1e-4,
                    "{name} {t} {p}: {a} {b}"
                );
            }
        }
    }
}

#[test]
fn checks_come_first() {
    for name in NAMES {
        assert!(matches!(
            call(name, f64::NAN, -1.0),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert!(matches!(
            call(name, -1.0_f32, f32::INFINITY),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
}
