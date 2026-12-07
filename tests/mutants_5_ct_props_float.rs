//! Mutation regressions for `sa_from_rho`, `ct_maxdensity` and `<f32 as Float>::from_f64`.
use ricemath_teos10::Float;
use ricemath_teos10::ct_props::{alpha, ct_maxdensity, rho, sa_from_rho};

/// Next f64 above `x` for finite `x`.
fn up(x: f64) -> f64 {
    if x == 0.0 {
        f64::from_bits(1)
    } else if x > 0.0 {
        f64::from_bits(x.to_bits() + 1)
    } else {
        f64::from_bits(x.to_bits() - 1)
    }
}

/// Next f64 below `x` for finite `x`.
fn down(x: f64) -> f64 {
    -up(-x)
}

#[test]
fn sa_from_rho_density_equal_to_pure_water_is_zero_salinity() {
    // At rho == rho(0, ct, p) exactly the result is +0, not an error.
    for ct in [-1.5_f64, 3.0, 25.0] {
        for p in [0.0, 500.0, 4000.0] {
            let pure = rho(0.0, ct, p).unwrap();
            let sa = sa_from_rho(pure, ct, p).unwrap();
            assert_eq!(sa.to_bits(), 0.0_f64.to_bits(), "ct {ct} p {p}");
            // One ulp above pure water gives a small nonnegative salinity.
            let above = sa_from_rho(up(pure), ct, p).unwrap();
            assert!((0.0..1e-6).contains(&above), "ct {ct} p {p}: {above}");
        }
    }
}

#[test]
fn ct_maxdensity_result_is_at_the_sign_change_of_alpha() {
    for sa in [0.0_f64, 10.0, 20.0] {
        for p in [0.0, 100.0, 500.0] {
            let ct = ct_maxdensity(sa, p).unwrap();
            assert!((-5.0..=10.0).contains(&ct), "sa {sa} p {p}: {ct}");
            let at = alpha(sa, ct, p).unwrap();
            if at != 0.0 {
                let lo = alpha(sa, down(ct), p).unwrap();
                let hi = alpha(sa, up(ct), p).unwrap();
                // alpha increases with ct through its zero; the root is within one ulp.
                assert!(lo <= 0.0 || at <= 0.0, "sa {sa} p {p}: {lo} {at}");
                assert!(hi >= 0.0 || at >= 0.0, "sa {sa} p {p}: {at} {hi}");
            }
        }
    }
    // The f32 result is the f64 result rounded once.
    let wide = ct_maxdensity(0.0_f64, 0.0).unwrap();
    let narrow = ct_maxdensity(0.0_f32, 0.0).unwrap();
    assert_eq!(narrow.to_bits(), <f32 as Float>::from_f64(wide).to_bits());
    assert!((f64::from(narrow) - wide).abs() <= wide.abs() * f64::from(f32::EPSILON));
}

#[test]
fn f32_from_f64_rounds_to_nearest_even_at_field_limits() {
    // Expected values follow from exact binary arithmetic: round to nearest, ties to even.
    let min_normal = f64::from(f32::MIN_POSITIVE);
    let max = f64::from(f32::MAX);
    let tiny = f64::from(f32::from_bits(1)); // 2^-149, least subnormal
    let half_ulp_of_max = 2.0_f64.powi(103);
    let cases: [(f64, u32); 24] = [
        (min_normal, f32::MIN_POSITIVE.to_bits()),
        (down(min_normal), f32::MIN_POSITIVE.to_bits()),
        (up(min_normal), f32::MIN_POSITIVE.to_bits()),
        (-min_normal, (-f32::MIN_POSITIVE).to_bits()),
        (max, f32::MAX.to_bits()),
        (up(max), f32::MAX.to_bits()),
        // A tie above f32::MAX: the odd significand rounds up to infinity.
        (max + half_ulp_of_max, f32::INFINITY.to_bits()),
        (-(max + half_ulp_of_max), f32::NEG_INFINITY.to_bits()),
        (down(max + half_ulp_of_max), f32::MAX.to_bits()),
        (f64::MAX, f32::INFINITY.to_bits()),
        (-f64::MAX, f32::NEG_INFINITY.to_bits()),
        (f64::INFINITY, f32::INFINITY.to_bits()),
        (f64::NEG_INFINITY, f32::NEG_INFINITY.to_bits()),
        (1.0, 1.0_f32.to_bits()),
        (1.0 + f64::EPSILON, 1.0_f32.to_bits()),
        // 1 + 2^-24 is a tie with an even lower neighbour; 1 + 3 * 2^-24 ties to 1 + 2^-22.
        (-(1.0 + 2.0_f64.powi(-24)), (-1.0_f32).to_bits()),
        (1.0 + 3.0 * 2.0_f64.powi(-24), 0x3f80_0002),
        (1.0 + 2.0_f64.powi(-24) + 2.0_f64.powi(-40), 0x3f80_0001),
        (tiny, 1),
        // 2^-150 is a tie between 0 and the least subnormal: it rounds to even zero.
        (-tiny * 0.5, 0x8000_0000),
        (tiny * 0.75, 1),
        (-0.0, 0x8000_0000),
        (f64::MIN_POSITIVE, 0),
        (-f64::MIN_POSITIVE, 0x8000_0000),
    ];
    for (v, bits) in cases {
        let got = <f32 as Float>::from_f64(v);
        assert_eq!(got.to_bits(), bits, "{v:e}");
    }
}

#[test]
fn f32_from_f64_keeps_nan_sign_and_high_payload() {
    // Quiet NaN with payload: the top 23 fraction bits are kept.
    let quiet = f64::from_bits(0x7ff8_0000_2000_0000 | (0x0001_2345_u64 << 29));
    let got = <f32 as Float>::from_f64(quiet).to_bits();
    assert_eq!(got, 0x7fc0_0001 | 0x0001_2345);
    // Signalling NaN is made quiet; the sign bit is kept.
    let signalling = f64::from_bits(0xfff0_0000_2000_0000);
    let got = <f32 as Float>::from_f64(signalling).to_bits();
    assert_eq!(got, 0xffc0_0001);
}
