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
        let (a, b, out) = (
            view::<T, f32>(a),
            b.map(view::<T, f32>),
            view_mut::<_, f32>(out),
        );
        // SAFETY: the enclosing function requires AVX2 and the slices have one length.
        unsafe { kernel_f32(a, b, out, divide) };
    } else {
        let (a, b, out) = (
            view::<T, f64>(a),
            b.map(view::<T, f64>),
            view_mut::<_, f64>(out),
        );
        // SAFETY: the enclosing function requires AVX2 and the slices have one length.
        unsafe { kernel_f64(a, b, out, divide) };
    }
}

/// Views a slice of `T` as a slice of `U`; `T` and `U` are the same float type.
fn view<T: Float, U: Float>(v: &[T]) -> &[U] {
    debug_assert_eq!(T::MANTISSA_DIGITS, U::MANTISSA_DIGITS);
    // SAFETY: Float is sealed to f32 and f64; equal mantissa digits mean the same type.
    unsafe { core::slice::from_raw_parts(v.as_ptr().cast::<U>(), v.len()) }
}

/// Views results of `T` as results of `U`; `T` and `U` are the same float type.
fn view_mut<T: Float, U: Float>(v: &mut [Result<T, Error>]) -> &mut [Result<U, Error>] {
    debug_assert_eq!(T::MANTISSA_DIGITS, U::MANTISSA_DIGITS);
    // SAFETY: as in `view`; the two result types are one type.
    unsafe { core::slice::from_raw_parts_mut(v.as_mut_ptr().cast::<Result<U, Error>>(), v.len()) }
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

/// Scalar results for a group or a tail; the slices have one length.
fn scalar<T: Float>(a: &[T], b: Option<&[T]>, out: &mut [Result<T, Error>], divide: bool) {
    for (k, (x, dst)) in a.iter().zip(out).enumerate() {
        *dst = one(*x, b.and_then(|v| v.get(k)).copied(), divide);
    }
}

/// Full f32 loop in one function: vector arithmetic and one mask check for each group of eight.
#[target_feature(enable = "avx2")]
unsafe fn kernel_f32(a: &[f32], b: Option<&[f32]>, out: &mut [Result<f32, Error>], divide: bool) {
    let factor = _mm256_set1_ps(f32::from_f64(UPS));
    let zero = _mm256_setzero_ps();
    let max = _mm256_set1_ps(f32::MAX);
    let mut i = 0;
    while let (Some(ag), Some(og)) = (a.get(i..i + 8), out.get_mut(i..i + 8)) {
        let bg = b.and_then(|v| v.get(i..i + 8));
        // SAFETY: ag holds 8 values; unaligned loads are valid.
        let vx = unsafe { _mm256_loadu_ps(ag.as_ptr()) };
        let mut v = if divide {
            _mm256_div_ps(vx, factor)
        } else {
            _mm256_mul_ps(factor, vx)
        };
        let mut ok = _mm256_and_ps(
            _mm256_cmp_ps::<_CMP_GE_OQ>(vx, zero),
            _mm256_cmp_ps::<_CMP_LE_OQ>(vx, max),
        );
        if let Some(bg) = bg {
            // SAFETY: bg has the length of ag, so it holds 8 values.
            let vy = unsafe { _mm256_loadu_ps(bg.as_ptr()) };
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
            for (dst, value) in og.iter_mut().zip(r) {
                *dst = Ok(value);
            }
        } else {
            scalar(ag, bg, og, divide);
        }
        i += 8;
    }
    if let (Some(at), Some(ot)) = (a.get(i..), out.get_mut(i..)) {
        scalar(at, b.and_then(|v| v.get(i..)), ot, divide);
    }
}

/// Full f64 loop in one function: vector arithmetic and one mask check for each group of four.
#[target_feature(enable = "avx2")]
unsafe fn kernel_f64(a: &[f64], b: Option<&[f64]>, out: &mut [Result<f64, Error>], divide: bool) {
    let factor = _mm256_set1_pd(UPS);
    let zero = _mm256_setzero_pd();
    let max = _mm256_set1_pd(f64::MAX);
    let mut i = 0;
    while let (Some(ag), Some(og)) = (a.get(i..i + 4), out.get_mut(i..i + 4)) {
        let bg = b.and_then(|v| v.get(i..i + 4));
        // SAFETY: ag holds 4 values; unaligned loads are valid.
        let vx = unsafe { _mm256_loadu_pd(ag.as_ptr()) };
        let mut v = if divide {
            _mm256_div_pd(vx, factor)
        } else {
            _mm256_mul_pd(factor, vx)
        };
        let mut ok = _mm256_and_pd(
            _mm256_cmp_pd::<_CMP_GE_OQ>(vx, zero),
            _mm256_cmp_pd::<_CMP_LE_OQ>(vx, max),
        );
        if let Some(bg) = bg {
            // SAFETY: bg has the length of ag, so it holds 4 values.
            let vy = unsafe { _mm256_loadu_pd(bg.as_ptr()) };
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
            for (dst, value) in og.iter_mut().zip(r) {
                *dst = Ok(value);
            }
        } else {
            scalar(ag, bg, og, divide);
        }
        i += 4;
    }
    if let (Some(at), Some(ot)) = (a.get(i..), out.get_mut(i..)) {
        scalar(at, b.and_then(|v| v.get(i..)), ot, divide);
    }
}
