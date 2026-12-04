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
