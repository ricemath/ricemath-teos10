//! Stability ratio forms preserve scalar outputs and reject invalid exact inputs.
use ricemath_teos10::{
    Error, grav_ratio, n_squared_ratio, stability_ratio_ratio, turner_angle_ratio,
};

#[test]
fn scalar_ratio_mixes_integer_widths_and_fractions_without_changing_bits() {
    let got = n_squared_ratio(
        35_i32,
        10_u32,
        0_i64,
        35_u64,
        5_i32,
        1000_i64,
        ricemath_teos10::Fraction::new(981, 100).unwrap(),
    )
    .unwrap();
    let plain = ricemath_teos10::n_squared(35.0_f64, 10.0, 0.0, 35.0, 5.0, 1000.0, 9.81).unwrap();
    assert_eq!(got.to_bits(), plain.to_bits());
    assert_eq!(
        grav_ratio(0_i32, 0_i64).unwrap().to_bits(),
        ricemath_teos10::stability::grav(0.0_f64, 0.0)
            .unwrap()
            .to_bits()
    );
    let angle = turner_angle_ratio(35_i32, 15_i64, 0_u32, (3497, 100), (74, 5), 10_u64).unwrap();
    let ratio = stability_ratio_ratio(35_i32, 15_i64, 0_u32, (3497, 100), (74, 5), 10_u64).unwrap();
    assert_eq!(
        angle.to_bits(),
        ricemath_teos10::stability::turner_angle(35.0_f64, 15.0, 0.0, 34.97, 14.8, 10.0)
            .unwrap()
            .to_bits()
    );
    assert_eq!(
        ratio.to_bits(),
        ricemath_teos10::stability::stability_ratio(35.0_f64, 15.0, 0.0, 34.97, 14.8, 10.0)
            .unwrap()
            .to_bits()
    );
}

#[test]
fn scalar_ratio_rejects_zero_denominator_and_unrepresentable_integer() {
    for result in [
        n_squared_ratio(
            (35_i64, 0_i64),
            10_i64,
            0_i32,
            35_i32,
            5_i64,
            1000_i64,
            (981, 100),
        ),
        n_squared_ratio(
            9_007_199_254_740_993_i64,
            10_i32,
            0_i64,
            35_i64,
            5_i32,
            1000_i32,
            (981, 100),
        ),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput { name: "sa1", .. })
        ));
    }
}
