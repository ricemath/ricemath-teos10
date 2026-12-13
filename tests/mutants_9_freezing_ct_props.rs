//! Mutation-testing row 9: the zero-salinity root of the density inverse.
use ricemath_teos10::ct_props::{rho, sa_from_rho};

#[test]
fn pure_water_density_gives_exactly_zero_salinity() {
    // Given the density of pure water at a point, when the salinity is solved, then the
    // result is Ok(0.0), not an error for a root that equals zero.
    for (ct, p) in [
        (-1.0_f64, 0.0_f64),
        (5.0, 3000.0),
        (10.0, 0.0),
        (0.0, 100.0),
    ] {
        let r: f64 = rho(0.0, ct, p).unwrap();
        assert_eq!(sa_from_rho(r, ct, p), Ok(0.0), "{ct} {p}");
    }
}
