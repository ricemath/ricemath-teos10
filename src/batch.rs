//! Batch functions: slices in, slices out, with a typed length error.
//!
//! Each `<name>_batch` function gives, for each lane, the bits or the error of the scalar
//! function. The lanes are independent. The batch functions use no allocation.
//!
//! ```
//! use ricemath_teos10::batch::{batch_kernel, sr_from_sp_batch};
//! use ricemath_teos10::sr_from_sp;
//! let sp = [0.0_f64, 35.0, -1.0];
//! let mut out = [Ok(0.0); 3];
//! sr_from_sp_batch(&sp, &mut out).unwrap();
//! assert_eq!(out[1], sr_from_sp(35.0));
//! assert!(out[2].is_err());
//! assert!(["scalar", "avx2", "neon"].contains(&batch_kernel()));
//! ```

mod kernel;

use core::fmt;

use crate::error::Error;
use crate::float::Float;
use crate::salinity::{sa_from_sp, sp_from_sr, sr_from_sp};

/// Why a batch function did not run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// The slices have different lengths. Nothing is written.
    LengthMismatch {
        /// The length of the first input slice.
        expected: usize,
        /// The length of the slice that differs.
        found: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { expected, found } => {
                write!(f, "slice length {found} differs from {expected}")
            }
        }
    }
}

impl core::error::Error for BatchError {}

/// The name of the kernel that runs the lanes: `"scalar"`, `"avx2"`, or `"neon"`.
///
/// # Usage
///
/// Use this to learn which kernel the batch functions run. AVX2 requires `simd`, `std`,
/// and processor support. NEON requires `simd` and ARM64.
/// Set `RM_TEOS10_FORCE_SCALAR` at build time to test scalar fallback.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_teos10::batch::batch_kernel()));
/// ```
///
/// # See also
///
/// - [`sr_from_sp_batch`]: a batch function that runs this kernel.
///
/// # References
///
/// Method: `docs/methods/batch.md#batch_kernel` (kind: definition).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::available() {
        return if cfg!(target_arch = "aarch64") {
            "neon"
        } else {
            "avx2"
        };
    }
    "scalar"
}

/// Checks that `found` equals `expected`.
fn same(expected: usize, found: usize) -> Result<(), BatchError> {
    if expected == found {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch { expected, found })
    }
}

/// [`sr_from_sp`] for each lane of `sp`. Lane `i` of `out` is `sr_from_sp(sp[i])`.
///
/// # Usage
///
/// Use this to convert many values in one call. Each lane has the bits or the error of the
/// scalar function. The slices have one length.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `out` and `sp` differ in length; `out` is not written.
/// The error of a lane is in its `out` element.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::batch::sr_from_sp_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// sr_from_sp_batch(&[35.0_f64], &mut out).unwrap();
/// assert!(out[0].is_ok());
/// ```
///
/// # See also
///
/// - [`sr_from_sp`]: the scalar function.
///
/// # References
///
/// Same method and sources as `sr_from_sp` (a batch form).
/// Status: the sources are not complete yet (same as sr_from_sp, which is incomplete).
pub fn sr_from_sp_batch<T: Float>(
    sp: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same(sp.len(), out.len())?;
    #[cfg(feature = "simd")]
    if crate::simd::run(sp, None, out, false) {
        return Ok(());
    }
    kernel::lanes1(sp, out, sr_from_sp::<T>);
    Ok(())
}

/// [`sp_from_sr`] for each lane of `sr`. Lane `i` of `out` is `sp_from_sr(sr[i])`.
///
/// # Usage
///
/// Use this to convert many values in one call. Each lane has the bits or the error of the
/// scalar function. The slices have one length.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `out` and `sr` differ in length; `out` is not written.
/// The error of a lane is in its `out` element.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::batch::sp_from_sr_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// sp_from_sr_batch(&[35.16504_f64], &mut out).unwrap();
/// assert!(out[0].is_ok());
/// ```
///
/// # See also
///
/// - [`sp_from_sr`]: the scalar function.
///
/// # References
///
/// Same method and sources as `sp_from_sr` (a batch form).
/// Status: the sources are not complete yet (same as sp_from_sr, which is incomplete).
pub fn sp_from_sr_batch<T: Float>(
    sr: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same(sr.len(), out.len())?;
    #[cfg(feature = "simd")]
    if crate::simd::run(sr, None, out, true) {
        return Ok(());
    }
    kernel::lanes1(sr, out, sp_from_sr::<T>);
    Ok(())
}

/// [`sa_from_sp`] for each lane of `sp` and `delta_sa`. Lane `i` of `out` is
/// `sa_from_sp(sp[i], delta_sa[i])`.
///
/// # Usage
///
/// Use this to convert many values in one call. Each lane has the bits or the error of the
/// scalar function. The slices have one length.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `delta_sa` or `out` differs in length from `sp`; `out` is
/// not written. The error of a lane is in its `out` element.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::batch::sa_from_sp_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// sa_from_sp_batch(&[35.0_f64], &[0.0], &mut out).unwrap();
/// assert!(out[0].is_ok());
/// ```
///
/// # See also
///
/// - [`sa_from_sp`]: the scalar function.
///
/// # References
///
/// Same method and sources as `sa_from_sp` (a batch form).
/// Status: the sources are not complete yet (same as sa_from_sp, which is incomplete).
pub fn sa_from_sp_batch<T: Float>(
    sp: &[T],
    delta_sa: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same(sp.len(), delta_sa.len())?;
    same(sp.len(), out.len())?;
    #[cfg(feature = "simd")]
    if crate::simd::run(sp, Some(delta_sa), out, false) {
        return Ok(());
    }
    kernel::lanes2(sp, delta_sa, out, sa_from_sp::<T>);
    Ok(())
}
