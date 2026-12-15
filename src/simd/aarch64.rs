//! NEON salinity arithmetic. Each multiply precedes its separate add.

use core::arch::aarch64::{
    vaddq_f32, vaddq_f64, vdivq_f32, vdivq_f64, vdupq_n_f32, vdupq_n_f64, vld1q_f32, vld1q_f64,
    vmulq_f32, vmulq_f64, vst1q_f32, vst1q_f64,
};

use crate::constants::UPS;
use crate::salinity::{sa_from_sp, sp_from_sr, sr_from_sp};
use crate::{Error, Float};

/// Evaluates complete vectors; a partial vector uses scalar functions.
#[target_feature(enable = "neon")]
pub(super) unsafe fn lanes<T: Float>(
    a: &[T],
    b: Option<&[T]>,
    out: &mut [Result<T, Error>],
    divide: bool,
) {
    let width = if T::MANTISSA_DIGITS == 24 { 4 } else { 2 };
    for (offset, (input, output)) in a.chunks(width).zip(out.chunks_mut(width)).enumerate() {
        let extra = b.and_then(|v| v.get(offset * width..offset * width + input.len()));
        let mut result = [T::ZERO; 4];
        if input.len() == width {
            result = if width == 4 {
                // SAFETY: the enclosing function requires NEON.
                unsafe { vector_f32(input, extra, divide) }
            } else {
                // SAFETY: the enclosing function requires NEON.
                unsafe { vector_f64(input, extra, divide) }
            };
        }
        for (i, ((x, dst), value)) in input.iter().zip(output).zip(result).enumerate() {
            let delta = extra.and_then(|v| v.get(i));
            *dst = if input.len() == width
                && x.is_finite()
                && *x >= T::ZERO
                && value.is_finite()
                && value >= T::ZERO
                && delta.is_none_or(|v| v.is_finite())
            {
                Ok(value)
            } else if let Some(y) = delta {
                sa_from_sp(*x, *y)
            } else if divide {
                sp_from_sr(*x)
            } else {
                sr_from_sp(*x)
            };
        }
    }
}

/// Computes one full f32 vector in scalar operation order.
#[target_feature(enable = "neon")]
unsafe fn vector_f32<T: Float>(input: &[T], extra: Option<&[T]>, divide: bool) -> [T; 4] {
    let mut result = [T::ZERO; 4];
    let mut x = [0.0_f32; 4];
    let mut y = [0.0_f32; 4];
    for (dst, src) in x.iter_mut().zip(input) {
        *dst = f32::from_f64(src.to_f64());
    }
    for (dst, src) in y.iter_mut().zip(extra.into_iter().flatten()) {
        *dst = f32::from_f64(src.to_f64());
    }
    // SAFETY: x contains four initialized f32 values; unaligned loads are valid.
    let vx = unsafe { vld1q_f32(x.as_ptr()) };
    let factor = vdupq_n_f32(f32::from_f64(UPS));
    let mut value = if divide {
        vdivq_f32(vx, factor)
    } else {
        vmulq_f32(factor, vx)
    };
    if extra.is_some() {
        // SAFETY: y contains four initialized f32 values.
        let vy = unsafe { vld1q_f32(y.as_ptr()) };
        value = vaddq_f32(value, vy);
    }
    // SAFETY: x has space for four f32 values; no reference aliases this write.
    unsafe { vst1q_f32(x.as_mut_ptr(), value) };
    for (dst, src) in result.iter_mut().zip(x) {
        *dst = T::from_f64(f64::from(src));
    }
    result
}

/// Computes one full f64 vector in scalar operation order.
#[target_feature(enable = "neon")]
unsafe fn vector_f64<T: Float>(input: &[T], extra: Option<&[T]>, divide: bool) -> [T; 4] {
    let mut result = [T::ZERO; 4];
    let mut x = [0.0_f64; 2];
    let mut y = [0.0_f64; 2];
    for (dst, src) in x.iter_mut().zip(input) {
        *dst = src.to_f64();
    }
    for (dst, src) in y.iter_mut().zip(extra.into_iter().flatten()) {
        *dst = src.to_f64();
    }
    // SAFETY: x contains two initialized f64 values; unaligned loads are valid.
    let vx = unsafe { vld1q_f64(x.as_ptr()) };
    let factor = vdupq_n_f64(UPS);
    let mut value = if divide {
        vdivq_f64(vx, factor)
    } else {
        vmulq_f64(factor, vx)
    };
    if extra.is_some() {
        // SAFETY: y contains two initialized f64 values.
        let vy = unsafe { vld1q_f64(y.as_ptr()) };
        value = vaddq_f64(value, vy);
    }
    // SAFETY: x has space for two f64 values; no reference aliases this write.
    unsafe { vst1q_f64(x.as_mut_ptr(), value) };
    for (dst, src) in result.iter_mut().zip(x) {
        *dst = T::from_f64(src);
    }
    result
}
