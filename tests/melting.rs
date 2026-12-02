//! Melting ice into seawater: fixture replay (routes O, X) and properties (route P).
use ricemath_teos10::freezing::{
    melting_ice_equilibrium_sa_ct_ratio, melting_ice_into_seawater, melting_ice_sa_ct_ratio,
};
use ricemath_teos10::{Error, Float};

const F64: &str = include_str!("data/melting.tsv");
const F32: &str = include_str!("data/melting_f32.tsv");

fn call<T: Float>(f: &[&str]) -> Result<T, Error> {
    let a: Vec<T> = f[2..7]
        .iter()
        .map(|s| T::from_f64(s.parse::<f64>().unwrap_or(0.0)))
        .collect();
    match (f[0], f[1]) {
        ("melting_ice_sa_ct_ratio", _) => melting_ice_sa_ct_ratio(a[0], a[1], a[2], a[3]),
        ("melting_ice_equilibrium_sa_ct_ratio", _) => {
            melting_ice_equilibrium_sa_ct_ratio(a[0], a[1])
        }
        ("melting_ice_into_seawater", v) => melting_ice_into_seawater(a[0], a[1], a[2], a[3], a[4])
            .map(|r| if v == "sa" { r.0 } else { r.1 }),
        _ => panic!("unknown function {}", f[0]),
    }
}

/// Replays a file: route O `|y - o| <= k eps scale`, route X `|y - x| <= k eps scale + |x - o|`.
fn replay<T: Float>(text: &str) -> (usize, usize) {
    let (mut rows, mut errors) = (0, 0);
    let eps = T::EPSILON.to_f64();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 12, "bad row {line}");
        let got = call::<T>(&f);
        rows += 1;
        if f[7] != "-" {
            errors += 1;
            let want = f[7].strip_prefix("InvalidInput:").unwrap();
            let ok = matches!(got, Err(Error::InvalidInput { name, .. }) if name == want);
            assert!(ok, "{line}: expected {}, got {got:?}", f[7]);
            continue;
        }
        let y = got.unwrap_or_else(|e| panic!("{line}: {e:?}")).to_f64();
        let num = |s: &str| s.parse::<f64>().unwrap();
        let (o, scale, k) = (num(f[8]), num(f[9]), num(f[10]));
        let bound = k * eps * scale;
        assert!((y - o).abs() <= bound, "{line}: route O got {y:e}");
        if f[11] != "-" {
            let x = num(f[11]);
            assert!(
                (y - x).abs() <= bound + (x - o).abs(),
                "{line}: route X got {y:e}"
            );
        }
    }
    (rows, errors)
}

#[test]
fn replay_f64() {
    let (rows, errors) = replay::<f64>(F64);
    assert!(rows >= 100 && errors == 20, "{rows} {errors}");
}

#[test]
fn replay_f32() {
    let (rows, errors) = replay::<f32>(F32);
    assert!(rows >= 100 && errors == 20, "{rows} {errors}");
}

#[test]
fn no_ice_gives_the_same_state() {
    for (sa, ct, p) in [
        (35.0_f64, 5.0, 0.0),
        (10.0, -1.0, 2000.0),
        (40.0, 20.0, 4000.0),
    ] {
        let (s, c) = melting_ice_into_seawater(sa, ct, p, 0.0, -10.0).unwrap();
        assert!(
            (s - sa).abs() <= 1e-13 * sa && (c - ct).abs() <= 1e-9,
            "{sa} {ct} {p}: {s} {c}"
        );
    }
}

#[test]
fn result_conserves_enthalpy() {
    use ricemath_teos10::ct_props::enthalpy;
    use ricemath_teos10::ice::enthalpy_ice;
    for (sa, ct, p, w, t_ih) in [
        (35.0_f64, 5.0, 0.0, 0.05, -10.0),
        (20.0, 12.0, 3000.0, 0.1, -3.0),
    ] {
        let (s, c) = melting_ice_into_seawater(sa, ct, p, w, t_ih).unwrap();
        let want = (1.0 - w) * enthalpy(sa, ct, p).unwrap() + w * enthalpy_ice(t_ih, p).unwrap();
        assert!((s - (1.0 - w) * sa).abs() <= 1e-12 * sa);
        assert!(
            (enthalpy(s, c, p).unwrap() - want).abs() <= 1e-6,
            "{sa} {ct}"
        );
        assert!(c < ct, "melting cools the water");
    }
}

#[test]
fn ratio_matches_a_small_melt_and_the_equilibrium_form() {
    use ricemath_teos10::freezing::{ct_freezing, t_freezing};
    let (sa, ct, p, t_ih) = (35.0_f64, 3.0, 500.0, -8.0);
    let w = 1e-6;
    let (s, c) = melting_ice_into_seawater(sa, ct, p, w, t_ih).unwrap();
    let r = melting_ice_sa_ct_ratio(sa, ct, p, t_ih).unwrap();
    assert!(
        r > 0.0 && ((s - sa) / (c - ct) - r).abs() <= 1e-4 * r,
        "{r}"
    );
    let eq = melting_ice_equilibrium_sa_ct_ratio(sa, p).unwrap();
    let t_f = t_freezing(sa, p).unwrap();
    let direct = melting_ice_sa_ct_ratio(sa, ct_freezing(sa, p).unwrap(), p, t_f).unwrap();
    assert_eq!(eq, direct);
}

#[test]
fn f32_is_near_f64() {
    let a = melting_ice_into_seawater(35.0_f64, 5.0, 1000.0, 0.05, -10.0).unwrap();
    let b = melting_ice_into_seawater(35.0_f32, 5.0, 1000.0, 0.05, -10.0).unwrap();
    assert!((f64::from(b.0) - a.0).abs() < 1e-4 && (f64::from(b.1) - a.1).abs() < 1e-3);
    let r64 = melting_ice_equilibrium_sa_ct_ratio(35.0_f64, 1000.0).unwrap();
    let r32 = melting_ice_equilibrium_sa_ct_ratio(35.0_f32, 1000.0).unwrap();
    assert!((f64::from(r32) - r64).abs() < 1e-3 * r64);
}
