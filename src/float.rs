//! The float trait of the crate: the operations that the relations need, for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
    + num_core::measured::MeasuredFloat
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is NaN).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is NaN).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for a small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// The angle of the point `(other, self)` in radians, in `[-pi, pi]` (libm `atan2`).
    #[must_use]
    fn atan2(self, other: Self) -> Self;
    /// `sqrt(self^2 + other^2)` without overflow or underflow on the way (libm).
    #[must_use]
    fn hypot(self, other: Self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

impl Float for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const TWO: Self = 2.0;
    const HALF: Self = 0.5;
    const NAN: Self = f64::NAN;
    const EPSILON: Self = f64::EPSILON;
    const MAX: Self = f64::MAX;
    const MANTISSA_DIGITS: u32 = f64::MANTISSA_DIGITS;

    #[inline]
    fn from_f64(v: f64) -> Self {
        v
    }
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }
    #[inline]
    fn abs(self) -> Self {
        f64::from_bits(self.to_bits() & !(1_u64 << 63))
    }
    #[inline]
    fn min(self, other: Self) -> Self {
        if self < other { self } else { other }
    }
    #[inline]
    fn max(self, other: Self) -> Self {
        if self > other { self } else { other }
    }
    #[inline]
    fn sqrt(self) -> Self {
        libm::sqrt(self)
    }
    #[inline]
    fn exp(self) -> Self {
        libm::exp(self)
    }
    #[inline]
    fn ln(self) -> Self {
        libm::log(self)
    }
    #[inline]
    fn ln_1p(self) -> Self {
        libm::log1p(self)
    }
    #[inline]
    fn atan2(self, other: Self) -> Self {
        libm::atan2(self, other)
    }
    #[inline]
    fn hypot(self, other: Self) -> Self {
        libm::hypot(self, other)
    }
    #[inline]
    fn is_nan(self) -> bool {
        f64::is_nan(self)
    }
    #[inline]
    fn is_finite(self) -> bool {
        f64::is_finite(self)
    }
}

impl Float for f32 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const TWO: Self = 2.0;
    const HALF: Self = 0.5;
    const NAN: Self = f32::NAN;
    const EPSILON: Self = f32::EPSILON;
    const MAX: Self = f32::MAX;
    const MANTISSA_DIGITS: u32 = f32::MANTISSA_DIGITS;

    #[inline]
    fn from_f64(v: f64) -> Self {
        let bits = v.to_bits();
        let sign = (bits >> 32) & 0x8000_0000;
        let exponent = (bits >> 52) & 0x7ff;
        let fraction = bits & 0x000f_ffff_ffff_ffff;
        let magnitude = if exponent == 0x7ff {
            // Preserve infinity, or the high NaN payload bits and quiet a signalling NaN.
            let quiet = if fraction == 0 { 0 } else { 0x0040_0000 };
            0x7f80_0000 | (fraction >> 29) | quiet
        } else if exponent > 1150 {
            0x7f80_0000
        } else if exponent < 873 {
            // Values smaller than half the least subnormal round to signed zero.
            0
        } else {
            let significand = fraction | (1_u64 << 52);
            // Binary32 has 24 significant bits. Subnormals need additional shifts.
            let shift = if exponent < 897 { 926 - exponent } else { 29 };
            let retained = significand >> shift;
            let discarded = significand & ((1_u64 << shift) - 1);
            let halfway = 1_u64 << (shift - 1);
            let increment = discarded > halfway || (discarded == halfway && retained & 1 != 0);
            let rounded = retained + u64::from(increment);
            // Addition carries into the exponent at binade boundaries and overflow.
            let biased = exponent.saturating_sub(897) << 23;
            biased + rounded
        };
        // Both fields occupy only binary32 bits; the checked conversion is exact.
        Self::from_bits(u32::try_from(sign | magnitude).unwrap_or(0))
    }
    #[inline]
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
    #[inline]
    fn abs(self) -> Self {
        f32::from_bits(self.to_bits() & !(1_u32 << 31))
    }
    #[inline]
    fn min(self, other: Self) -> Self {
        if self < other { self } else { other }
    }
    #[inline]
    fn max(self, other: Self) -> Self {
        if self > other { self } else { other }
    }
    #[inline]
    fn sqrt(self) -> Self {
        libm::sqrtf(self)
    }
    #[inline]
    fn exp(self) -> Self {
        libm::expf(self)
    }
    #[inline]
    fn ln(self) -> Self {
        libm::logf(self)
    }
    #[inline]
    fn ln_1p(self) -> Self {
        libm::log1pf(self)
    }
    #[inline]
    fn atan2(self, other: Self) -> Self {
        libm::atan2f(self, other)
    }
    #[inline]
    fn hypot(self, other: Self) -> Self {
        libm::hypotf(self, other)
    }
    #[inline]
    fn is_nan(self) -> bool {
        f32::is_nan(self)
    }
    #[inline]
    fn is_finite(self) -> bool {
        f32::is_finite(self)
    }
}

/// `v` raised to the integer power `m` by `m` multiplications (`1` for `m = 0`).
pub(crate) fn powu<T: Float>(v: T, m: u32) -> T {
    let mut r = T::ONE;
    for _ in 0..m {
        r = r * v;
    }
    r
}

/// The integer `n` as `T` (exact for `n < 2^24`).
pub(crate) fn from_u32<T: Float>(n: u32) -> T {
    T::from_f64(f64::from(n))
}

#[cfg(test)]
mod tests {
    use super::{Float, from_u32, powu};

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64).to_bits(), 2.0_f64.to_bits());
        assert_eq!(Float::sqrt(9.0_f32).to_bits(), 3.0_f32.to_bits());
        assert_eq!(Float::ln(1.0_f64).to_bits(), 0);
        assert_eq!(Float::exp(0.0_f32).to_bits(), 1.0_f32.to_bits());
        assert_eq!(Float::ln_1p(0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32).to_bits(), 2.5_f32.to_bits());
        assert_eq!(Float::atan2(0.0_f64, 1.0).to_bits(), 0);
        assert_eq!(Float::hypot(3.0_f32, 4.0).to_bits(), 5.0_f32.to_bits());
    }

    #[test]
    fn narrowing_rounds_boundaries_to_nearest_even() {
        // Given adjacent binary32 values, when their exact midpoint is narrowed,
        // then ties select the even significand and either side selects its neighbor.
        for lower_bits in [
            0,
            1,
            2,
            0x007f_fffe,
            0x007f_ffff,
            0x0080_0000,
            0x3f7f_ffff,
            0x3f80_0000,
            0x3f80_0001,
            0x7f7f_fffe,
        ] {
            let lower = f64::from(f32::from_bits(lower_bits));
            let upper = f64::from(f32::from_bits(lower_bits + 1));
            let midpoint = lower.midpoint(upper);
            for sign in [0_u32, 0x8000_0000] {
                let signed = |v: f64| if sign == 0 { v } else { -v };
                let even = lower_bits + (lower_bits & 1);
                for (input, expected) in [
                    (lower, lower_bits),
                    (upper, lower_bits + 1),
                    (midpoint, even),
                    (f64::from_bits(midpoint.to_bits() - 1), lower_bits),
                    (f64::from_bits(midpoint.to_bits() + 1), lower_bits + 1),
                ] {
                    assert_eq!(
                        <f32 as Float>::from_f64(signed(input)).to_bits(),
                        sign | expected
                    );
                }
            }
        }
    }

    #[test]
    fn narrowing_preserves_special_values_and_overflow() {
        // Given extreme values and NaNs, when narrowed, then signs, payloads,
        // underflow and the overflow midpoint retain the cast's behavior.
        let overflow = f64::from(f32::MAX) + f64::from_bits((1023 + 103) << 52);
        for sign in [0_u64, 1_u64 << 63] {
            for (input, expected) in [
                (0.0, 0),
                (f64::MIN_POSITIVE, 0),
                (f64::from_bits(1), 0),
                (f64::from_bits(overflow.to_bits() - 1), f32::MAX.to_bits()),
                (overflow, f32::INFINITY.to_bits()),
                (f64::MAX, f32::INFINITY.to_bits()),
                (f64::INFINITY, f32::INFINITY.to_bits()),
                (f64::from_bits(0x7ff0_0000_0000_0001), 0x7fc0_0000),
                (f64::from_bits(0x7ff8_abcd_e000_0000), 0x7fc5_5e6f),
            ] {
                let input = f64::from_bits(input.to_bits() | sign);
                let sign32 = u32::try_from(sign >> 32).unwrap();
                assert_eq!(<f32 as Float>::from_f64(input).to_bits(), sign32 | expected);
            }
        }
    }

    #[test]
    fn conversions_constants_and_helpers() {
        assert_eq!(<f32 as Float>::from_f64(0.1).to_bits(), 0.1_f32.to_bits());
        assert_eq!(Float::to_f64(0.5_f32).to_bits(), 0.5_f64.to_bits());
        assert!(Float::is_nan(<f64 as Float>::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(<f32 as Float>::MAX * 2.0));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(
            (<f64 as Float>::TWO * <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(Float::min(1.0_f64, 2.0).to_bits(), 1.0_f64.to_bits());
        assert_eq!(Float::max(1.0_f32, 2.0).to_bits(), 2.0_f32.to_bits());
        assert_eq!(powu(3.0_f64, 0).to_bits(), 1.0_f64.to_bits());
        assert_eq!(powu(3.0_f64, 4).to_bits(), 81.0_f64.to_bits());
        assert_eq!(from_u32::<f32>(7).to_bits(), 7.0_f32.to_bits());
        assert_eq!(<f64 as Float>::EPSILON.to_bits(), f64::EPSILON.to_bits());
        assert_eq!(<f32 as Float>::EPSILON.to_bits(), f32::EPSILON.to_bits());
    }
}
