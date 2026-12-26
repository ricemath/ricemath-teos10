//! A `num_core::measured::Measured` goes into a `_u` function with no conversion.

use num_core::measured::Measured;
use ricemath_teos10::uncertain::{Fraction, UncertainError};
use ricemath_teos10::{gibbs, gibbs_u};

#[test]
fn shared_measured_goes_into_a_u_function() {
    let sa: Measured<f64> = Measured::new(35.0, 0.1).unwrap();
    let t: Measured<f64> = Measured::new(10.0, 0.2).unwrap();
    let p: Measured<f64> = Measured::new(1000.0, 5.0).unwrap();
    let r = gibbs_u(0, 0, 0, sa, t, p).unwrap();
    let plain = gibbs(0, 0, 0, 35.0_f64, 10.0, 1000.0).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(r.std_dev > 0.0);
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let third = Fraction::new(1, 3).unwrap();
    let m = Measured::<f64>::from_fraction(third).unwrap();
    assert_eq!(m.std_dev(), 0.0);
}

fn convert(sd: f64) -> Result<Measured<f64>, UncertainError> {
    Ok(Measured::new(1.0, sd)?)
}

#[test]
fn bad_std_dev_text_is_the_same_as_before() {
    let e = convert(-1.0).unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
