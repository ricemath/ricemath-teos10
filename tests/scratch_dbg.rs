//! The gradient of the frazil ratios is finite for every output and input.

use ricemath_teos10::frazil as fz;

#[test]
fn ratio_gradients_are_finite() {
    let all =
        fz::frazil_ratios_adiabatic_propagate([35.0_f64, 500.0, 0.1], [0.01, 0.0, 0.01], None)
            .unwrap();
    for out in all {
        assert!(out.unwrap().gradient.iter().all(|g| g.is_finite()));
    }
}
