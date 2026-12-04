//! Mutation regressions for floating-point semantics and thermodynamic inverses.
use ricemath_teos10::conservative::ct_from_enthalpy;
use ricemath_teos10::ct_props::{enthalpy, rho, sa_from_rho};
use ricemath_teos10::{Error, Float, ct_from_pt, gibbs, pt_from_ct};

#[test]
fn float_equal_operands_keep_the_second_zero() {
    for (a, b) in [(0.0_f64, -0.0_f64), (-0.0, 0.0)] {
        assert_eq!(Float::min(a, b).to_bits(), b.to_bits());
        assert_eq!(Float::max(a, b).to_bits(), b.to_bits());
    }
    for (a, b) in [(0.0_f32, -0.0_f32), (-0.0, 0.0)] {
        assert_eq!(Float::min(a, b).to_bits(), b.to_bits());
        assert_eq!(Float::max(a, b).to_bits(), b.to_bits());
    }
}

#[test]
fn float_nonzero_values_and_nan_classification() {
    assert_eq!(Float::exp(0.0_f64).to_bits(), 1.0_f64.to_bits());
    // log1p(-1) = -infinity exactly, independently of rounding.
    assert_eq!(
        Float::ln_1p(-1.0_f64).to_bits(),
        f64::NEG_INFINITY.to_bits()
    );
    assert_eq!(
        Float::ln_1p(-1.0_f32).to_bits(),
        f32::NEG_INFINITY.to_bits()
    );
    for (a, b) in [(1.0_f32, 2.0_f32), (2.0, 1.0), (-2.0, -1.0)] {
        assert_eq!(Float::min(a, b).to_bits(), a.min(b).to_bits());
    }
    for x in [0.0_f64, -0.0, 1.0, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(!Float::is_nan(x));
    }
    for x in [0.0_f32, -0.0, 1.0, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(!Float::is_nan(x));
    }
    assert!(Float::is_nan(f64::NAN));
    assert!(Float::is_nan(f32::NAN));
}

#[test]
fn gibbs_rejects_orders_before_their_sum_can_overflow() {
    for (ns, nt, np) in [(u32::MAX, 0, 1), (0, u32::MAX, 1)] {
        assert!(matches!(
            gibbs(ns, nt, np, 35.0_f64, 10.0, 0.0),
            Err(Error::InvalidInput { name: "order", .. })
        ));
    }
}

#[test]
fn salinity_inversion_at_and_just_above_pure_water() {
    for ct in [-2.0_f64, 0.0, 10.0, 40.0] {
        for p in [0.0, 1000.0, 10000.0] {
            let pure = rho(0.0, ct, p).unwrap();
            assert_eq!(sa_from_rho(pure, ct, p).unwrap().to_bits(), 0);
            assert!(matches!(
                sa_from_rho(f64::from_bits(pure.to_bits() - 1), ct, p),
                Err(Error::NoValue { .. })
            ));
            for sa in [1e-10, 1e-8, 1e-4, 0.1] {
                let back = sa_from_rho(rho(sa, ct, p).unwrap(), ct, p).unwrap();
                assert!((back - sa).abs() < 2e-10, "{sa} {ct} {p}: {back}");
            }
        }
    }
}

#[test]
fn dilute_density_inverse_recovers_the_input_density_bits() {
    for (sa, p) in [
        (1e-10_f64, 0.0),
        (1e-8, 0.0),
        (1e-4, 0.0),
        (0.1, 0.0),
        (1e-10, 1000.0),
        (1e-8, 1000.0),
    ] {
        let density = rho(sa, -2.0, p).unwrap();
        let back = sa_from_rho(density, -2.0, p).unwrap();
        assert_eq!(rho(back, -2.0, p).unwrap().to_bits(), density.to_bits());
    }
    for (ct, p) in [
        (-2.0_f64, 10_000.0),
        (10.0, 10_000.0),
        (40.0, 10_000.0),
        (0.0, 0.0),
        (40.0, 0.0),
    ] {
        for sa in [1e-10, 1e-8, 1e-4, 0.1] {
            let density = rho(sa, ct, p).unwrap();
            let back = sa_from_rho(density, ct, p).unwrap();
            assert_eq!(rho(back, ct, p).unwrap().to_bits(), density.to_bits());
        }
    }
}

#[test]
fn adjacent_density_rejects_negative_salinity_rounding() {
    for (ct, p, increment) in [
        (5.625_f64, 0.0, 1),
        (23.125, 1000.0, 1),
        (25.25, 1000.0, 1),
        (26.25, 1000.0, 1),
        (27.0, 1000.0, 1),
        (27.625, 10_000.0, 1),
        (28.25, 10_000.0, 1),
        (28.25, 10_000.0, 2),
    ] {
        let pure = rho(0.0, ct, p).unwrap();
        let density = f64::from_bits(pure.to_bits() + increment);
        assert!(matches!(
            sa_from_rho(density, ct, p),
            Err(Error::NoValue { .. })
        ));
    }
}

#[test]
fn adjacent_temperature_density_roots_are_positive_when_returned() {
    for ct in [-2.0_f64, 0.0, 10.0, 40.0] {
        for p in [10_000.0, 50_000.0, 100_000.0, 500_000.0, 1e6] {
            let Ok(pure) = rho(0.0, ct, p) else {
                continue;
            };
            if pure <= 0.0 {
                continue;
            }
            for increment in 1..=2 {
                let density = f64::from_bits(pure.to_bits() + increment);
                if let Ok(sa) = sa_from_rho(density, ct, p) {
                    assert!(sa > 0.0, "CT {ct}, p {p}, increment {increment}: {sa}");
                }
            }
        }
    }
}

#[test]
fn density_stationary_point_handles_a_reversed_bracket() {
    use ricemath_teos10::ct_props::{alpha, ct_maxdensity};
    for sa in [120.0_f64, 200.0] {
        let p = 50_000.0;
        assert!(alpha(sa, -5.0, p).unwrap() > 0.0);
        assert!(alpha(sa, 10.0, p).unwrap() < 0.0);
        let ct = ct_maxdensity(sa, p).unwrap();
        assert!((-5.0..10.0).contains(&ct));
        assert!(alpha(sa, ct, p).unwrap().abs() < 1e-12);
    }
}

#[test]
fn conservative_inverses_at_extended_temperatures() {
    for sa in [0.0_f64, 35.0, 120.0] {
        for pt in [-2.0_f64, 5.0, 20.0, 40.0, 60.0, 80.0] {
            let ct = ct_from_pt(sa, pt).unwrap();
            let back = pt_from_ct(sa, ct).unwrap_or_else(|e| panic!("{sa} {pt}: {e}"));
            assert!((back - pt).abs() < 1e-9, "{sa} {pt}: {back}");
            for p in [1000.0, 10000.0] {
                let h =
                    enthalpy(sa, ct, p).unwrap_or_else(|e| panic!("enthalpy {sa} {pt} {p}: {e}"));
                if (sa.to_bits(), pt.to_bits(), p.to_bits())
                    == (
                        120.0_f64.to_bits(),
                        80.0_f64.to_bits(),
                        10_000.0_f64.to_bits(),
                    )
                {
                    assert!(matches!(
                        ct_from_enthalpy(sa, h, p),
                        Err(Error::NoConvergence { .. })
                    ));
                    continue;
                }
                let back =
                    ct_from_enthalpy(sa, h, p).unwrap_or_else(|e| panic!("{sa} {pt} {p}: {e}"));
                assert!((back - ct).abs() < 1e-9, "{sa} {pt} {p}: {back}");
            }
        }
    }
}

#[test]
fn zero_salinity_newton_trial_preserves_the_derivative_error() {
    use ricemath_teos10::ct_props::beta;
    // This tangent intercept makes the first Newton trial exactly zero.
    // Preserve the current error status; the report records the domain issue.
    let sa = 35.165_04_f64;
    let ct = -2.0;
    let p = 1000.0;
    let density = rho(sa, ct, p).unwrap();
    let target = density - sa * (density * beta(sa, ct, p).unwrap());
    assert!(matches!(
        sa_from_rho(target, ct, p),
        Err(Error::InvalidInput { name: "sa", .. })
    ));
}

#[test]
fn potential_temperature_inverse_at_cold_states() {
    for sa in [0.0_f64, 35.0, 120.0] {
        for pt in [-100.0_f64, -50.0] {
            let ct = ct_from_pt(sa, pt).unwrap();
            let back = pt_from_ct(sa, ct).unwrap();
            assert!((back - pt).abs() < 1e-9, "{sa} {pt}: {back}");
        }
    }
}

#[test]
fn enthalpy_inverse_at_high_pressure() {
    for p in [20_000.0_f64, 50_000.0, 100_000.0] {
        let h = enthalpy(35.0, 10.0, p).unwrap();
        if p >= 50_000.0 {
            assert!(matches!(
                ct_from_enthalpy(35.0, h, p),
                Err(Error::NoConvergence { .. })
            ));
            continue;
        }
        let back = ct_from_enthalpy(35.0, h, p).unwrap_or_else(|e| panic!("{p}: {e}"));
        assert!((back - 10.0).abs() < 1e-9, "{p}: {back}");
    }
}

#[test]
fn enthalpy_inverse_recovers_exact_integer_temperatures() {
    // Exact inverse identities at representable integer temperatures also check
    // rounding: a converged answer one ULP away is observable by the caller.
    for (sa, ct, p) in [
        (0.0_f64, -2.0_f64, 1.0),
        (0.0, 5.0, 1.0),
        (0.0, 10.0, 1000.0),
        (0.0, 40.0, 1000.0),
        (1.0, -2.0, 1000.0),
        (1.0, 20.0, 10_000.0),
        (1.0, 40.0, 10_000.0),
        (35.0, -2.0, 1000.0),
        (35.0, 5.0, 1.0),
        (35.0, 20.0, 1000.0),
        (35.0, 40.0, 1000.0),
        (120.0, 1.0, 10_000.0),
        (120.0, 5.0, 1000.0),
        (120.0, 10.0, 1.0),
        (120.0, 40.0, 10_000.0),
    ] {
        let h = enthalpy(sa, ct, p).unwrap();
        let back = ct_from_enthalpy(sa, h, p).unwrap();
        assert_eq!(back.to_bits(), ct.to_bits(), "{sa} {ct} {p}");
    }
}
