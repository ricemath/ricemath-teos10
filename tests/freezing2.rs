//! Freezing derivatives, latent heat and SA at freezing: fixture replay (O, X) and properties (P).
use ricemath_teos10::freezing::{
    latentheat_melting, sa_freezing_from_t, t_freezing, t_freezing_dp, t_freezing_dsa,
};
use ricemath_teos10::{Error, Float};

const F64: &str = include_str!("data/freezing2.tsv");
const F32: &str = include_str!("data/freezing2_f32.tsv");

fn call<T: Float>(name: &str, a: T, b: T) -> Result<T, Error> {
    match name {
        "t_freezing_dsa" => t_freezing_dsa(a, b),
        "t_freezing_dp" => t_freezing_dp(a, b),
        "latentheat_melting" => latentheat_melting(a, b),
        "sa_freezing_from_t" => sa_freezing_from_t(a, b),
        _ => panic!("unknown function {name}"),
    }
}

/// Replays a file: route O `|y - o| <= k eps scale`, route X `|y - x| <= k eps scale + |x - o|`.
fn replay<T: Float>(text: &str) -> (usize, usize) {
    let (mut rows, mut errors) = (0, 0);
    let eps = T::EPSILON.to_f64();
    let mut seen = [0_usize; 4];
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 8, "bad row {line}");
        let num = |s: &str| s.parse::<f64>().unwrap();
        let got = call(f[0], T::from_f64(num(f[1])), T::from_f64(num(f[2])));
        rows += 1;
        if f[3] != "-" {
            errors += 1;
            let ok = match f[3].strip_prefix("InvalidInput:") {
                Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                None => matches!(got, Err(Error::NoValue { .. })),
            };
            assert!(ok, "{line}: expected {}, got {got:?}", f[3]);
            continue;
        }
        let y = got.unwrap_or_else(|e| panic!("{line}: {e:?}")).to_f64();
        let (o, scale, k) = (num(f[4]), num(f[5]), num(f[6]));
        let bound = k * eps * scale;
        assert!((y - o).abs() <= bound, "{line}: route O got {y:e}");
        if f[7] != "-" {
            let x = num(f[7]);
            assert!(
                (y - x).abs() <= bound + (x - o).abs(),
                "{line}: route X got {y:e}"
            );
        }
        seen[[
            "t_freezing_dsa",
            "t_freezing_dp",
            "latentheat_melting",
            "sa_freezing_from_t",
        ]
        .iter()
        .position(|n| *n == f[0])
        .unwrap()] += 1;
    }
    assert!(seen.iter().all(|&n| n == 16), "{seen:?}");
    (rows, errors)
}

#[test]
fn replay_f64() {
    assert_eq!(replay::<f64>(F64), (79, 15));
}

#[test]
fn replay_f32() {
    assert_eq!(replay::<f32>(F32), (79, 15));
}

#[test]
fn derivatives_are_negative_and_match_differences() {
    for sa in [1.0_f64, 10.0, 35.16504, 42.0] {
        for p in [0.0, 1000.0, 5000.0, 1e4] {
            let dsa = t_freezing_dsa(sa, p).unwrap();
            let dp = t_freezing_dp(sa, p).unwrap();
            assert!(dsa < 0.0 && dp < 0.0, "{sa} {p}");
            let h = 1e-4 * sa;
            let fd = (t_freezing(sa + h, p).unwrap() - t_freezing(sa - h, p).unwrap()) / (2.0 * h);
            assert!((dsa - fd).abs() <= 1e-6 * dsa.abs(), "{sa} {p}: {dsa} {fd}");
            let h = 10.0;
            let f = |q: f64| t_freezing(sa, q).unwrap();
            // per dbar from central (or, at p = 0, three-point forward) differences; 1e4 Pa/dbar
            let fd = if p == 0.0 {
                (-3.0 * f(0.0) + 4.0 * f(h) - f(2.0 * h)) / (2.0 * h)
            } else {
                (f(p + h) - f(p - h)) / (2.0 * h)
            } / 1e4;
            assert!((dp - fd).abs() <= 1e-5 * dp.abs(), "{sa} {p}: {dp} {fd}");
        }
    }
}

#[test]
fn inverse_returns_the_salinity() {
    for sa in [1.0_f64, 10.0, 35.16504, 42.0] {
        for p in [0.0, 1000.0, 5000.0, 1e4] {
            let t = t_freezing(sa, p).unwrap();
            let back = sa_freezing_from_t(t, p).unwrap();
            assert!((back - sa).abs() <= 1e-9 * sa, "{sa} {p}: {back}");
        }
    }
}

#[test]
fn latent_heat_is_near_330_kj_per_kg() {
    let l = latentheat_melting(35.16504_f64, 0.0).unwrap();
    assert!(l > 3.2e5 && l < 3.4e5, "{l}");
}

#[test]
fn checks_come_first() {
    assert!(matches!(
        t_freezing_dsa(0.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
    assert!(matches!(
        sa_freezing_from_t(f64::NAN, -1.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(matches!(
        sa_freezing_from_t(1.0_f64, 0.0),
        Err(Error::NoValue { .. })
    ));
}
