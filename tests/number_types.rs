//! The exact input numbers: an integer that `f64` cannot hold is refused, and a pair equals its fraction.

use ricemath_teos10::{ExactNumber, Fraction};

#[test]
fn an_integer_past_the_limit_of_f64_is_refused() {
    assert_eq!(
        9_007_199_254_740_992_i64.to_f64(),
        Some(9_007_199_254_740_992.0)
    );
    assert_eq!((9_007_199_254_740_992_i64 + 1).to_f64(), None);
}

#[test]
fn a_pair_and_a_fraction_are_equal() {
    assert_eq!(
        (1_i64, 3_i64).to_fraction(),
        Some(Fraction::new(1, 3).unwrap())
    );
    assert_eq!((1_i64, 3_i64).to_fraction(), Fraction::new(1, 3));
}
