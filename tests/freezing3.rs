//! CT freezing derivatives, inverses and ice potential enthalpy: fixture replay (O, X) and properties (P).
use ricemath_teos10::freezing::{
    ct_freezing, ct_freezing_first_derivatives, pot_enthalpy_ice_freezing, pressure_freezing_ct,
    sa_freezing_from_ct,
};
use ricemath_teos10::{Error, Float};

const F64: &str = include_str!("data/freezing3.tsv");
const F32: &str = include_str!("data/freezing3_f32.tsv");

/// `n` is the index of the row among the derivative rows: even rows are dCT/dSA, odd rows dCT/dp.
fn call<T: Float>(name: &str, n: usize, a: T, b: T) -> Result<T, Error> {
    match name {
        "ct_freezing_first_derivatives" => ct_freezing_first_derivatives(a, b).map(|v| v[n % 2]),
        "pot_enthalpy_ice_freezing" => pot_enthalpy_ice_freezing(a, b),
        "pressure_freezing_ct" => pressure_freezing_ct(a, b),
        "sa_freezing_from_ct" => sa_freezing_from_ct(a, b),
        _ => panic!("unknown function {name}"),
    }
}

/// Replays a file: route O `|y - o| <= k eps scale`, route X `|y - x| <= k eps scale + |x - o|`.
fn replay<T: Float>(text: &str) -> (usize, usize) {
    let (mut rows, mut errors) = (0, 0);
    let eps = T::EPSILON.to_f64();
    let mut seen = [0_usize; 4];
    let mut nd = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 8, "bad row {line}");
        let num = |s: &str| s.parse::<f64>().unwrap();
        let got = call(f[0], nd, T::from_f64(num(f[1])), T::from_f64(num(f[2])));
        rows += 1;
        nd += usize::from(f[0] == "ct_freezing_first_derivatives");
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
            "ct_freezing_first_derivatives",
            "pot_enthalpy_ice_freezing",
            "sa_freezing_from_ct",
            "pressure_freezing_ct",
        ]
        .iter()
        .position(|n| *n == f[0])
        .unwrap()] += 1;
    }
    assert_eq!(seen, [40, 20, 20, 20], "{seen:?}");
    (rows, errors)
}

#[test]
fn replay_f64() {
    assert_eq!(replay::<f64>(F64), (130, 30));
}

#[test]
fn replay_f32() {
    assert_eq!(replay::<f32>(F32), (130, 30));
}

#[test]
fn inverse_boundaries() {
    fn check<T: Float>() {
        for v in [0.0, 5.0, 20.0, 35.16504, 40.0] {
            let v = T::from_f64(v);
            for salinity_inverse in [true, false] {
                let limit = if salinity_inverse {
                    ct_freezing(T::ZERO, v).unwrap()
                } else {
                    ct_freezing(v, T::ZERO).unwrap()
                };
                let inverse = |ct| {
                    if salinity_inverse {
                        sa_freezing_from_ct(ct, v)
                    } else {
                        pressure_freezing_ct(v, ct)
                    }
                };
                // A CT ulp is smaller than the rounding of the Gibbs equilibrium.
                let rounding = T::EPSILON * limit.abs().max(T::ONE);
                for ct in [limit - rounding, limit, limit + rounding] {
                    assert_eq!(inverse(ct).unwrap(), T::ZERO);
                }
                assert!(matches!(
                    inverse(limit + T::from_f64(0.1)),
                    Err(Error::NoValue { .. })
                ));
            }
        }
    }
    check::<f64>();
    check::<f32>();
}

#[test]
fn round_trips_and_derivatives() {
    for sa in [0.0_f64, 5.0, 20.0, 35.16504, 40.0] {
        for p in [0.0_f64, 500.0, 2000.0, 5000.0] {
            let ct = ct_freezing(sa, p).unwrap();
            let back = sa_freezing_from_ct(ct, p).unwrap();
            assert!((back - sa).abs() <= 1e-8 * sa.max(1.0), "{sa} {p}: {back}");
            let back = pressure_freezing_ct(sa, ct).unwrap();
            assert!((back - p).abs() <= 1e-8 * p.max(1.0), "{sa} {p}: {back}");
            let [ds, dp] = ct_freezing_first_derivatives(sa, p).unwrap();
            assert!(ds < 0.0 && dp < 0.0);
            let h = if sa == 0.0 { 1e-5 } else { 1e-3 };
            let fd = if sa == 0.0 {
                (ct_freezing(h, p).unwrap() - ct) / h
            } else {
                (ct_freezing(sa + h, p).unwrap() - ct_freezing(sa - h, p).unwrap()) / (2.0 * h)
            };
            assert!(
                (ds - fd).abs() < 1e-3 * ds.abs(),
                "{sa} {p}: ds={ds} fd={fd}"
            );
            let fd = if p == 0.0 {
                (ct_freezing(sa, 1.0).unwrap() - ct) / 1e4
            } else {
                (ct_freezing(sa, p + 1.0).unwrap() - ct_freezing(sa, p - 1.0).unwrap()) / 2e4
            };
            assert!((dp - fd).abs() < 1e-4 * dp.abs());
        }
    }
}
