//! Boundary checks of the freezing inverses for the mutation row 4 (`docs/mutants/4-freezing.md`).
use ricemath_teos10::Float;
use ricemath_teos10::freezing::{ct_freezing, pressure_freezing_ct, sa_freezing_from_ct};

/// Width of the zero band of the inverses: 64 ulp on the absolute-temperature scale.
fn band<T: Float>(limit: T) -> T {
    T::from_f64(64.0) * T::EPSILON * (T::from_f64(273.15) + limit.abs())
}

fn inverses_are_positive_just_past_the_zero_band<T: Float>() {
    for v in [0.0, 100.0, 1000.0, 5000.0, 10_000.0] {
        let p = T::from_f64(v);
        let limit = ct_freezing(T::ZERO, p).unwrap();
        let ct = limit - T::TWO * band(limit);
        let sa = sa_freezing_from_ct(ct, p).unwrap();
        assert!(sa > T::ZERO, "p {v}");
        let sa_in = T::from_f64(v / 300.0);
        let limit = ct_freezing(sa_in, T::ZERO).unwrap();
        let ct = limit - T::TWO * band(limit);
        let pressure = pressure_freezing_ct(sa_in, ct).unwrap();
        assert!(pressure > T::ZERO, "sa {v}");
    }
}

#[test]
fn inverses_are_positive_just_past_the_zero_band_f64() {
    inverses_are_positive_just_past_the_zero_band::<f64>();
}

#[test]
fn inverses_are_positive_just_past_the_zero_band_f32() {
    inverses_are_positive_just_past_the_zero_band::<f32>();
}
