//! Mutation-testing row 8: the pure-water branch of the freezing derivatives.
use ricemath_teos10::ct_props::{rho, sa_from_rho};
use ricemath_teos10::freezing::ct_freezing_first_derivatives;

#[test]
fn pure_water_derivatives_join_the_saline_branch() {
    // Given pure water and a salinity of 1e-12 g/kg, when both derivatives are taken at
    // pressures from 0 to 5000 dbar, then they agree to a relative 1e-6 (the pressure terms
    // of the pure-water series are then tested, not only the surface).
    for p in [0.0_f64, 10.0, 1000.0, 2500.0, 5000.0] {
        let pure = ct_freezing_first_derivatives(0.0, p).unwrap();
        let near = ct_freezing_first_derivatives(1e-12, p).unwrap();
        for i in 0..2 {
            assert!(
                (pure[i] - near[i]).abs() <= 1e-6 * near[i].abs(),
                "{p} {i}: {pure:?} {near:?}"
            );
        }
    }
}

#[test]
fn density_one_ulp_above_pure_water_gives_a_tiny_positive_salinity() {
    // Given a density one ulp above that of pure water, when the salinity is solved, then it
    // is a positive value below 1e-9 g/kg.
    for (ct, p) in [(-1.0_f64, 0.0_f64), (5.0, 3000.0)] {
        let pure: f64 = rho(0.0, ct, p).unwrap();
        let sa = sa_from_rho(f64::from_bits(pure.to_bits() + 1), ct, p).unwrap();
        assert!(sa > 0.0 && sa < 1e-9, "{sa}");
    }
}
