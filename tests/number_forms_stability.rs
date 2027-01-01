//! Stability ratio forms preserve profile outputs and reject invalid exact inputs.
use ricemath_teos10::{Error, n_squared_profile_ratio, n_squared_ratio};

#[test]
fn profile_ratio_checks_workspace_before_writing_outputs() {
    let mut n2 = [123.0];
    let mut mid = [456.0];
    let result = n_squared_profile_ratio(
        &[35_i32, 35],
        &[10_i64, 5],
        &[0_i32, 1000],
        (981, 100),
        &mut n2,
        &mut mid,
        &mut [0.0; 5],
    );
    assert!(result.is_err());
    assert_eq!(n2, [123.0]);
    assert_eq!(mid, [456.0]);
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
