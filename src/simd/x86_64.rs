//! AVX2 salinity arithmetic. Each multiply precedes its separate add.

use core::arch::x86_64::{
    _mm256_add_pd, _mm256_add_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_storeu_pd,
    _mm256_storeu_ps,
};

use crate::constants::UPS;
use crate::salinity::{sa_from_sp, sp_from_sr, sr_from_sp};
use crate::{Error, Float};

/// Evaluates complete vectors; a partial vector uses scalar functions.
#[target_feature(enable = "avx2")]
pub(super) unsafe fn lanes<T: Float>(
    a: &[T],
    b: Option<&[T]>,
    out: &mut [Result<T, Error>],
    divide: bool,
) {
    let width = if T::MANTISSA_DIGITS == 24 { 8 } else { 4 };
    for (offset, (input, output)) in a.chunks(width).zip(out.chunks_mut(width)).enumerate() {
        let extra = b.and_then(|v| v.get(offset * width..offset * width + input.len()));
        let mut result = [T::ZERO; 8];
        if input.len() == width {
            // SAFETY: this function requires AVX2; the arrays in each helper bound the accesses.
            result = if width == 8 {
                unsafe { vector_f32(input, extra, divide) }
            } else {
                // SAFETY: the enclosing function requires AVX2.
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
#[target_feature(enable = "avx2")]
unsafe fn vector_f32<T: Float>(input: &[T], extra: Option<&[T]>, divide: bool) -> [T; 8] {
    let mut result = [T::ZERO; 8];
    let mut x = [0.0_f32; 8];
    let mut y = [0.0_f32; 8];
    for (dst, src) in x.iter_mut().zip(input) {
        *dst = f32::from_f64(src.to_f64());
    }
    for (dst, src) in y.iter_mut().zip(extra.into_iter().flatten()) {
        *dst = f32::from_f64(src.to_f64());
    }
    // SAFETY: x contains eight initialized f32 values; unaligned loads are valid.
    let vx = unsafe { _mm256_loadu_ps(x.as_ptr()) };
    let factor = _mm256_set1_ps(f32::from_f64(UPS));
    let mut value = if divide {
        _mm256_div_ps(vx, factor)
    } else {
        _mm256_mul_ps(factor, vx)
    };
    if extra.is_some() {
        // SAFETY: y contains eight initialized f32 values.
        let vy = unsafe { _mm256_loadu_ps(y.as_ptr()) };
        value = _mm256_add_ps(value, vy);
    }
    // SAFETY: x has space for eight f32 values; no reference aliases this write.
    unsafe { _mm256_storeu_ps(x.as_mut_ptr(), value) };
    for (dst, src) in result.iter_mut().zip(x) {
        *dst = T::from_f64(f64::from(src));
    }
    result
}

/// Computes one full f64 vector in scalar operation order.
#[target_feature(enable = "avx2")]
unsafe fn vector_f64<T: Float>(input: &[T], extra: Option<&[T]>, divide: bool) -> [T; 8] {
    let mut result = [T::ZERO; 8];
    let mut x = [0.0_f64; 4];
    let mut y = [0.0_f64; 4];
    for (dst, src) in x.iter_mut().zip(input) {
        *dst = src.to_f64();
    }
    for (dst, src) in y.iter_mut().zip(extra.into_iter().flatten()) {
        *dst = src.to_f64();
    }
    // SAFETY: x contains four initialized f64 values; unaligned loads are valid.
    let vx = unsafe { _mm256_loadu_pd(x.as_ptr()) };
    let factor = _mm256_set1_pd(UPS);
    let mut value = if divide {
        _mm256_div_pd(vx, factor)
    } else {
        _mm256_mul_pd(factor, vx)
    };
    if extra.is_some() {
        // SAFETY: y contains four initialized f64 values.
        let vy = unsafe { _mm256_loadu_pd(y.as_ptr()) };
        value = _mm256_add_pd(value, vy);
    }
    // SAFETY: x has space for four f64 values; no reference aliases this write.
    unsafe { _mm256_storeu_pd(x.as_mut_ptr(), value) };
    for (dst, src) in result.iter_mut().zip(x) {
        *dst = T::from_f64(src);
    }
    result
}
