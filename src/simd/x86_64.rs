//! AVX2 salinity arithmetic. Each multiply precedes its separate add.

use core::arch::x86_64::{
    _CMP_GE_OQ, _CMP_LE_OQ, _mm256_add_pd, _mm256_add_ps, _mm256_and_pd, _mm256_and_ps,
    _mm256_cmp_pd, _mm256_cmp_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_movemask_pd, _mm256_movemask_ps, _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd,
    _mm256_set1_ps, _mm256_setzero_pd, _mm256_setzero_ps, _mm256_storeu_pd, _mm256_storeu_ps,
};

use crate::constants::UPS;
use crate::salinity::{sa_from_sp, sp_from_sr, sr_from_sp};
use crate::{Error, Float};

/// Evaluates complete vectors; a group with an invalid lane and the tail use scalar functions.
///
/// # Safety
/// The processor must support AVX2. `T` must be `f32` or `f64`.
#[target_feature(enable = "avx2")]
pub(super) unsafe fn lanes<T: Float>(
    a: &[T],
    b: Option<&[T]>,
    out: &mut [Result<T, Error>],
    divide: bool,
) {
    if T::MANTISSA_DIGITS == 24 {
        // SAFETY: Float is implemented for f32 and f64 only; 24 mantissa digits means f32,
        // so the slices have the layout of f32 and Result<T, Error> is Result<f32, Error>.
        unsafe {
            let a = core::slice::from_raw_parts(a.as_ptr().cast::<f32>(), a.len());
            let b = b.map(|v| core::slice::from_raw_parts(v.as_ptr().cast::<f32>(), v.len()));
            let out = core::slice::from_raw_parts_mut(
                out.as_mut_ptr().cast::<Result<f32, Error>>(),
                out.len(),
            );
            kernel_f32(a, b, out, divide);
        }
    } else {
        // SAFETY: as above for f64.
        unsafe {
            let a = core::slice::from_raw_parts(a.as_ptr().cast::<f64>(), a.len());
            let b = b.map(|v| core::slice::from_raw_parts(v.as_ptr().cast::<f64>(), v.len()));
            let out = core::slice::from_raw_parts_mut(
                out.as_mut_ptr().cast::<Result<f64, Error>>(),
                out.len(),
            );
            kernel_f64(a, b, out, divide);
        }
    }
}

/// Scalar result of one lane.
fn one<T: Float>(x: T, y: Option<T>, divide: bool) -> Result<T, Error> {
    if let Some(y) = y {
        sa_from_sp(x, y)
    } else if divide {
        sp_from_sr(x)
    } else {
        sr_from_sp(x)
    }
}

/// Full f32 loop in one function: vector arithmetic and one mask check for each group of eight.
#[target_feature(enable = "avx2")]
unsafe fn kernel_f32(a: &[f32], b: Option<&[f32]>, out: &mut [Result<f32, Error>], divide: bool) {
    let factor = _mm256_set1_ps(UPS as f32);
    let zero = _mm256_setzero_ps();
    let max = _mm256_set1_ps(f32::MAX);
    let mut i = 0;
    while i + 8 <= a.len() {
        // SAFETY: i + 8 <= a.len(); unaligned loads are valid.
        let vx = unsafe { _mm256_loadu_ps(a.as_ptr().add(i)) };
        let mut v = if divide {
            _mm256_div_ps(vx, factor)
        } else {
            _mm256_mul_ps(factor, vx)
        };
        let mut ok = _mm256_and_ps(
            _mm256_cmp_ps::<_CMP_GE_OQ>(vx, zero),
            _mm256_cmp_ps::<_CMP_LE_OQ>(vx, max),
        );
        if let Some(b) = b {
            // SAFETY: b has the length of a, so i + 8 <= b.len().
            let vy = unsafe { _mm256_loadu_ps(b.as_ptr().add(i)) };
            let yabs = _mm256_and_ps(vy, _mm256_set1_ps(f32::from_bits(0x7fff_ffff)));
            ok = _mm256_and_ps(ok, _mm256_cmp_ps::<_CMP_LE_OQ>(yabs, max));
            v = _mm256_add_ps(v, vy);
        }
        ok = _mm256_and_ps(
            ok,
            _mm256_and_ps(
                _mm256_cmp_ps::<_CMP_GE_OQ>(v, zero),
                _mm256_cmp_ps::<_CMP_LE_OQ>(v, max),
            ),
        );
        if _mm256_movemask_ps(ok) == 0xff {
            let mut r = [0.0_f32; 8];
            // SAFETY: r has space for eight f32 values.
            unsafe { _mm256_storeu_ps(r.as_mut_ptr(), v) };
            for (dst, value) in out[i..i + 8].iter_mut().zip(r) {
                *dst = Ok(value);
            }
        } else {
            for j in i..i + 8 {
                out[j] = one(a[j], b.map(|v| v[j]), divide);
            }
        }
        i += 8;
    }
    for j in i..a.len() {
        out[j] = one(a[j], b.map(|v| v[j]), divide);
    }
}

/// Full f64 loop in one function: vector arithmetic and one mask check for each group of four.
#[target_feature(enable = "avx2")]
unsafe fn kernel_f64(a: &[f64], b: Option<&[f64]>, out: &mut [Result<f64, Error>], divide: bool) {
    let factor = _mm256_set1_pd(UPS);
    let zero = _mm256_setzero_pd();
    let max = _mm256_set1_pd(f64::MAX);
    let mut i = 0;
    while i + 4 <= a.len() {
        // SAFETY: i + 4 <= a.len(); unaligned loads are valid.
        let vx = unsafe { _mm256_loadu_pd(a.as_ptr().add(i)) };
        let mut v = if divide {
            _mm256_div_pd(vx, factor)
        } else {
            _mm256_mul_pd(factor, vx)
        };
        let mut ok = _mm256_and_pd(
            _mm256_cmp_pd::<_CMP_GE_OQ>(vx, zero),
            _mm256_cmp_pd::<_CMP_LE_OQ>(vx, max),
        );
        if let Some(b) = b {
            // SAFETY: b has the length of a, so i + 4 <= b.len().
            let vy = unsafe { _mm256_loadu_pd(b.as_ptr().add(i)) };
            let yabs = _mm256_and_pd(vy, _mm256_set1_pd(f64::from_bits(0x7fff_ffff_ffff_ffff)));
            ok = _mm256_and_pd(ok, _mm256_cmp_pd::<_CMP_LE_OQ>(yabs, max));
            v = _mm256_add_pd(v, vy);
        }
        ok = _mm256_and_pd(
            ok,
            _mm256_and_pd(
                _mm256_cmp_pd::<_CMP_GE_OQ>(v, zero),
                _mm256_cmp_pd::<_CMP_LE_OQ>(v, max),
            ),
        );
        if _mm256_movemask_pd(ok) == 0xf {
            let mut r = [0.0_f64; 4];
            // SAFETY: r has space for four f64 values.
            unsafe { _mm256_storeu_pd(r.as_mut_ptr(), v) };
            for (dst, value) in out[i..i + 4].iter_mut().zip(r) {
                *dst = Ok(value);
            }
        } else {
            for j in i..i + 4 {
                out[j] = one(a[j], b.map(|v| v[j]), divide);
            }
        }
        i += 4;
    }
    for j in i..a.len() {
        out[j] = one(a[j], b.map(|v| v[j]), divide);
    }
}
