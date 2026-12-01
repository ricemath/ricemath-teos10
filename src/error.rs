//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain (for example a negative
    /// Absolute Salinity, a negative sea pressure, or a derivative order above 2).
    InvalidInput {
        /// The name of the argument (`"sa"`, `"t"`, `"p"`, `"p_ref"`, `"order"`, and the
        /// other argument names of the functions).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example a
    /// salinity that the anomaly makes negative, or a result above the largest value of the
    /// type).
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// The iteration of a function with a root did not meet its stop rule within its step
    /// limit.
    NoConvergence {
        /// Which iteration.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error of an argument `name` with the reason `reason`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks that `v` is finite (a temperature, a salinity anomaly).
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks that `v` is finite and at least 0 (a salinity, a sea pressure).
pub(crate) fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and at least 0"))
    }
}

/// Checks that `v` is finite and greater than 0 (a salinity of a function that uses a
/// derivative with respect to SA, the gravity).
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Checks the state `(sa, t, p)` of the seawater functions: `sa` finite and at least 0,
/// `t` finite, `p` finite and at least 0 (names `"sa"`, `"t"`, `"p"`).
pub(crate) fn check_state<T: Float>(sa: T, t: T, p: T) -> Result<(), Error> {
    check_non_negative("sa", sa)?;
    check_finite("t", t)?;
    check_non_negative("p", p)
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (design point C3: a result above
/// the largest value of the type).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_finite, check_non_negative, check_positive, check_state, invalid, value,
    };

    #[test]
    fn checks_of_sign() {
        assert_eq!(check_finite("t", -1e300_f64), Ok(()));
        assert!(matches!(
            check_finite("t", f32::INFINITY),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert_eq!(check_non_negative("sa", 0.0_f64), Ok(()));
        assert_eq!(check_non_negative("sa", -0.0_f32), Ok(()));
        for bad in [-1e-300, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                check_non_negative("p", bad),
                Err(Error::InvalidInput { name: "p", .. })
            ));
        }
    }

    #[test]
    fn checks_of_state_and_value() {
        assert_eq!(check_positive("grav", 1e-30_f32), Ok(()));
        assert!(matches!(
            check_positive("sa", 0.0_f64),
            Err(Error::InvalidInput { name: "sa", .. })
        ));
        assert_eq!(check_state(35.0_f64, -2.0, 0.0), Ok(()));
        assert!(matches!(
            check_state(35.0_f64, f64::NAN, -1.0),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert!(matches!(
            check_state(35.0_f32, 1.0, -1.0),
            Err(Error::InvalidInput { name: "p", .. })
        ));
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
        assert_eq!(
            invalid("a", "b"),
            Error::InvalidInput {
                name: "a",
                reason: "b"
            }
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "sa",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input sa: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NoConvergence { reason: "r" }.to_string(),
            "no convergence: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
