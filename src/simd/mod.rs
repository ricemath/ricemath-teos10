//! Optional vector kernels. The scalar functions define all lane results.

#[cfg(target_arch = "x86_64")]
mod x86_64;

/// Checks the processor and the scalar test hook. Without std, use scalar lanes.
pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        std::is_x86_feature_detected!("avx2")
            && std::env::var_os("RM_TEOS10_FORCE_SCALAR").is_none()
    }
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    false
}

/// Tries vector lanes; the caller runs the scalar kernel if unavailable.
pub(crate) fn run<T: crate::Float>(
    a: &[T],
    b: Option<&[T]>,
    out: &mut [Result<T, crate::Error>],
    divide: bool,
) -> bool {
    if !available() {
        return false;
    }
    #[cfg(target_arch = "x86_64")]
    {
        // SAFETY: available checked AVX2 support before entering the target function.
        unsafe { x86_64::lanes(a, b, out, divide) };
    }
    true
}
