//! Mutation regressions for the freezing derivatives at pure water.
use ricemath_teos10::freezing::{ct_freezing, ct_freezing_first_derivatives};

#[test]
fn pure_water_salinity_derivative_is_the_slope_of_ct_freezing() {
    // Given pure water, when the salinity derivative is taken, then it is the one-sided
    // slope of `ct_freezing` there.
    let h = 1e-6_f64;
    for p in [0.0, 1000.0, 5000.0] {
        let [ds, _] = ct_freezing_first_derivatives(0.0, p).unwrap();
        let slope = (ct_freezing(h, p).unwrap() - ct_freezing(0.0, p).unwrap()) / h;
        assert!((ds - slope).abs() < 1e-4 * slope.abs(), "{p}: {ds} {slope}");
    }
}
