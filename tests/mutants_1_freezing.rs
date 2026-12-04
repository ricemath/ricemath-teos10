//! Regression properties for freezing mutations and inverse boundary contracts.
use ricemath_teos10::freezing::{
    ct_freezing, ct_freezing_first_derivatives, pressure_freezing_ct, sa_freezing_from_ct,
    sa_freezing_from_t, t_freezing,
};
use ricemath_teos10::{Error, Float};

fn ct_boundary<T: Float>() {
    for v in [0.0, 5.0, 35.0, 1000.0] {
        let v = T::from_f64(v);
        for pressure_inverse in [false, true] {
            let limit = if pressure_inverse {
                ct_freezing(v, T::ZERO).unwrap()
            } else {
                ct_freezing(T::ZERO, v).unwrap()
            };
            let inverse = |ct| {
                if pressure_inverse {
                    pressure_freezing_ct(v, ct)
                } else {
                    sa_freezing_from_ct(ct, v)
                }
            };
            // The documented tolerance uses the absolute temperature scale.
            let slack = T::from_f64(64.0) * T::EPSILON * (T::from_f64(273.15) + limit.abs());
            for ct in [limit - slack, limit, limit + slack] {
                assert_eq!(inverse(ct).unwrap(), T::ZERO);
            }
            assert!(matches!(
                inverse(limit + slack * T::TWO),
                Err(Error::NoValue { .. })
            ));
            let below = inverse(limit - slack * T::from_f64(4.0)).unwrap();
            assert!(below > T::ZERO, "{v:?}: {below:?}");
        }
    }
}

#[test]
fn ct_tolerance_edges_f64() {
    ct_boundary::<f64>();
}

#[test]
fn ct_tolerance_edges_f32() {
    ct_boundary::<f32>();
}

#[test]
fn dilute_salinity_derivative_is_continuous() {
    // The analytic pure-water limit must join the positive-salinity formula.
    for p in [0.0_f64, 500.0, 5000.0, 10000.0] {
        let [limit, _] = ct_freezing_first_derivatives(0.0, p).unwrap();
        let [dilute, _] = ct_freezing_first_derivatives(1e-12, p).unwrap();
        assert!((limit - dilute).abs() < 1e-7, "{p}: {limit} {dilute}");
    }
}

#[test]
fn pure_water_temperature_inverse_boundary() {
    for p in [0.0_f64, 1.0, 500.0, 10000.0] {
        let limit = t_freezing(0.0, p).unwrap();
        let got = sa_freezing_from_t(limit, p);
        assert!(
            !matches!(
                got,
                Err(Error::NoValue {
                    reason: "t is above the freezing point of pure water"
                })
            ),
            "{p}: {got:?}"
        );
    }
}

fn freezing_round_trip<T: Float>() {
    for sa in [1.0, 80.0, 120.0] {
        let sa = T::from_f64(sa);
        for p in [0.0, 10000.0] {
            let p = T::from_f64(p);
            let t = t_freezing(sa, p).unwrap();
            let back = sa_freezing_from_t(t, p).unwrap_or_else(|e| panic!("{sa:?} {p:?}: {e:?}"));
            let tolerance = T::EPSILON.sqrt() * T::from_f64(16.0) * sa.max(T::ONE);
            assert!((back - sa).abs() < tolerance, "{sa:?} {p:?}: {back:?}");
        }
    }
}

#[test]
fn extended_salinity_round_trip_f64() {
    freezing_round_trip::<f64>();
}

#[test]
fn extended_salinity_round_trip_f32() {
    freezing_round_trip::<f32>();
}

#[test]
fn concentrated_water_has_a_freezing_temperature() {
    for sa in [150.0_f64, 200.0, 300.0, 500.0] {
        for p in [0.0, 10000.0] {
            assert!(t_freezing(sa, p).is_ok(), "{sa} {p}");
        }
    }
}

fn pure_water_salinity_is_never_negative<T: Float>() {
    for i in 0..1024 {
        let p = T::from_f64(f64::from((i * 7919) % 100_003) / 10.0);
        let t = t_freezing(T::ZERO, p).unwrap();
        if let Ok(sa) = sa_freezing_from_t(t, p) {
            assert!(sa >= T::ZERO, "{p:?}: {sa:?}");
        }
    }
}

#[test]
fn in_situ_pure_water_root_sign_f64() {
    pure_water_salinity_is_never_negative::<f64>();
}

#[test]
fn in_situ_pure_water_root_sign_f32() {
    pure_water_salinity_is_never_negative::<f32>();
}

#[test]
fn pressure_inverse_at_depth() {
    for sa in [0.0_f64, 35.0, 120.0] {
        for p in [10000.0, 20000.0] {
            let ct = ct_freezing(sa, p).unwrap();
            let back = pressure_freezing_ct(sa, ct).unwrap();
            assert!((back - p).abs() < 1e-5, "{sa} {p}: {back}");
        }
    }
}

#[test]
fn negative_pressure_root_is_rejected() {
    for sa in [300.0_f64, 350.0, 400.0] {
        let limit = ct_freezing(sa, 0.0).unwrap();
        assert_eq!(
            pressure_freezing_ct(sa, limit - 1.0),
            Err(Error::NoValue {
                reason: "negative freezing pressure"
            })
        );
    }
}

#[test]
fn salinity_inverses_never_return_negative_values() {
    for p in [0.0_f64, 10000.0, 20000.0, 50000.0, 100_000.0, 1_000_000.0] {
        if let Ok(limit) = ct_freezing(0.0, p) {
            for offset in [1e-8, 0.01, 1.0, 10.0] {
                if let Ok(sa) = sa_freezing_from_ct(limit - offset, p) {
                    assert!(sa >= 0.0, "CT: {p} {offset}: {sa}");
                }
            }
        }
        if let Ok(limit) = t_freezing(0.0, p) {
            for offset in [0.0, 1e-8, 0.01, 1.0, 10.0] {
                if let Ok(sa) = sa_freezing_from_t(limit - offset, p) {
                    assert!(sa >= 0.0, "t: {p} {offset}: {sa}");
                }
            }
        }
    }
}

#[test]
fn ct_salinity_inverse_root_sign_at_high_pressure() {
    for i in 0..64 {
        let p = 60000.0 + f64::from(i) * 1000.0;
        if let Ok(limit) = ct_freezing(0.0, p) {
            for offset in [0.01, 1.0] {
                if let Ok(sa) = sa_freezing_from_ct(limit - offset, p) {
                    assert!(sa >= 0.0, "{p} {offset}: {sa}");
                }
            }
        }
    }
}

#[test]
fn probe_exact_pressure_endpoint() {
    for n in 1..33 {
        let delta = f64::from((n * 7919) % 100_003) * 4e-15;
        let (mut low, mut high) = (285.0_f64, 350.0_f64);
        for _ in 0..48 {
            let sa = (low + high) / 2.0;
            let limit = ct_freezing(sa, 0.0).unwrap();
            let ct = limit - delta;
            let dp = ct_freezing_first_derivatives(sa, 0.0).unwrap()[1];
            let root = (-(limit - ct) / (dp * 1e8)) * 1e4;
            if root < -1e-6 {
                low = sa;
            } else {
                high = sa;
            }
        }
        for bits in (low.to_bits() - 8)..=(high.to_bits() + 8) {
            let sa = f64::from_bits(bits);
            let limit = ct_freezing(sa, 0.0).unwrap();
            let ct = limit - delta;
            let dp = ct_freezing_first_derivatives(sa, 0.0).unwrap()[1];
            let root = (-(limit - ct) / (dp * 1e8)) * 1e4;
            if root.to_bits() == (-1e-6_f64).to_bits() {
                println!(
                    "threshold sa bits={bits}, ct bits={}, result={:?}",
                    ct.to_bits(),
                    pressure_freezing_ct(sa, ct)
                );
                return;
            }
        }
    }
}
