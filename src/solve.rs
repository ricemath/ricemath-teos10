//! The private Newton iteration of the functions with a root.
//!
//! Design point C6 (`PLAN.md`). [`newton`] finds `x` with `r(x) = 0` from a start `x0`, for
//! a function `f` that gives the residual `r(x)` and its slope `r'(x)` together. Its rule:
//!
//! 1. At most 50 steps; then [`Error::NoConvergence`]. An error of `f` passes through.
//! 2. A step is `dx = r / r'` and `x = x - dx`. A slope of 0, or a `dx` that is not finite,
//!    gives [`Error::NoConvergence`] at once.
//! 3. The iteration stops after a step with `|dx| <= 2 EPSILON max(|x|, 1)` (the new `x` is
//!    the result), or after a step with `|dx| <= sqrt(EPSILON) max(|x|, 1)` that is not
//!    smaller than half of the step before (the rounding of `r` stops the progress; the new
//!    `x` is the result).
//!
//! The unit of `x` in the rule is the unit of the variable (degrees C for a temperature), so
//! the absolute stop near 0 is `2 EPSILON`. The error of the result is the rounding error of
//! `r` divided by the slope: the scale of a fixture row of a function with a root holds it
//! (design point C9).

use crate::error::Error;
use crate::float::Float;

const STEPS: usize = 50;

fn stuck() -> Error {
    Error::NoConvergence {
        reason: "the Newton iteration did not meet its stop rule",
    }
}

/// Returns `x` with `r(x) = 0`, where `f(x) = (r(x), r'(x))`, by Newton steps from `x0`.
/// The rule is in the module doc.
pub(crate) fn newton<T: Float, F: Fn(T) -> Result<(T, T), Error>>(f: F, x0: T) -> Result<T, Error> {
    let mut x = x0;
    let mut last = T::MAX;
    let near = T::EPSILON.sqrt();
    for _ in 0..STEPS {
        let (r, slope) = f(x)?;
        if r == T::ZERO {
            return Ok(x);
        }
        if slope == T::ZERO {
            return Err(stuck());
        }
        let dx = r / slope;
        if !dx.is_finite() {
            return Err(stuck());
        }
        x = x - dx;
        let size = dx.abs();
        let unit = x.abs().max(T::ONE);
        if size <= T::TWO * T::EPSILON * unit || (size <= near * unit && size > last * T::HALF) {
            return Ok(x);
        }
        last = size;
    }
    Err(stuck())
}

#[cfg(test)]
mod tests {
    use super::newton;
    use crate::error::Error;
    use crate::float::Float;
    use core::cell::Cell;

    #[test]
    fn stop_rule_counts_steps_at_tolerance_and_half_previous_step() {
        // Exactly 2 epsilon at unit scale stops after the first evaluation.
        let calls = Cell::new(0);
        let step = 2.0 * f64::EPSILON;
        let x = newton(
            |_: f64| {
                calls.set(calls.get() + 1);
                Ok((step, 1.0))
            },
            0.0,
        )
        .unwrap();
        assert_eq!(calls.get(), 1);
        assert_eq!(x.to_bits(), (-step).to_bits());

        // Equality with half the preceding step continues; a repeated step stops.
        let calls = Cell::new(0);
        let small = Float::sqrt(f64::EPSILON);
        let x = newton(
            |_: f64| {
                let n = calls.get();
                calls.set(n + 1);
                Ok((if n == 0 { small * 2.0 } else { small }, 1.0))
            },
            0.0,
        )
        .unwrap();
        assert_eq!(calls.get(), 3);
        assert_eq!(x.to_bits(), (-4.0 * small).to_bits());
    }

    #[test]
    fn stop_tolerance_scales_with_the_new_iterate() {
        let calls = Cell::new(0);
        let x = newton(
            |_: f64| {
                calls.set(calls.get() + 1);
                Ok((2.0 * f64::EPSILON, 1.0))
            },
            4.0,
        )
        .unwrap();
        assert_eq!(calls.get(), 1);
        assert_eq!(x.to_bits(), 4.0_f64.to_bits() - 1);
    }

    fn close(a: f64, b: f64, tol: f64) -> bool {
        Float::abs(a - b) <= tol
    }

    #[test]
    fn square_root_and_cube_root() {
        let x = newton(|x: f64| Ok((x * x - 2.0, 2.0 * x)), 1.0).unwrap();
        assert!(close(x, Float::sqrt(2.0), 4.0 * f64::EPSILON), "{x}");
        let x = newton(|x: f32| Ok((x * x * x - 27.0, 3.0 * x * x)), 2.0).unwrap();
        assert!(
            close(f64::from(x), 3.0, 8.0 * f64::from(f32::EPSILON)),
            "{x}"
        );
    }

    #[test]
    fn root_at_zero_and_exact_start() {
        let x = newton(|x: f64| Ok((x + x * x * x, 1.0 + 3.0 * x * x)), 0.5).unwrap();
        assert!(close(x, 0.0, 4.0 * f64::EPSILON), "{x}");
        let x = newton(|x: f64| Ok((x - 4.0, 1.0)), 4.0).unwrap();
        assert_eq!(x.to_bits(), 4.0_f64.to_bits());
    }

    #[test]
    fn a_noisy_residual_stops_near_the_root() {
        // The residual jumps by 2e-12 at the root: the steps stop shrinking there.
        let x = newton(
            |x: f64| Ok((x - 1.0 + if x > 1.0 { 1e-12 } else { -1e-12 }, 1.0)),
            3.0,
        );
        let x = x.unwrap();
        assert!(close(x, 1.0, 4e-12), "{x}");
    }

    #[test]
    fn errors() {
        assert!(matches!(
            newton(|_: f64| Ok((1.0, 0.0)), 1.0),
            Err(Error::NoConvergence { .. })
        ));
        assert!(matches!(
            newton(|x: f64| Ok((x * x + 1.0, 2.0 * x)), 0.5),
            Err(Error::NoConvergence { .. })
        ));
        assert_eq!(
            newton(|_: f32| Err(Error::NoValue { reason: "t" }), 1.0),
            Err(Error::NoValue { reason: "t" })
        );
        assert!(matches!(
            newton(|x: f64| Ok((x, f64::MIN_POSITIVE * 1e-10)), 1e300),
            Err(Error::NoConvergence { .. })
        ));
    }
}
