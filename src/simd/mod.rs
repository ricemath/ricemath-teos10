//! Optional vector kernels. The scalar functions define all lane results.

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;

/// Checks the scalar test hook and any required processor support.
pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        std::is_x86_feature_detected!("avx2") && option_env!("RM_TEOS10_FORCE_SCALAR").is_none()
    }
    #[cfg(target_arch = "aarch64")]
    {
        option_env!("RM_TEOS10_FORCE_SCALAR").is_none()
    }
    #[cfg(not(any(target_arch = "aarch64", all(feature = "std", target_arch = "x86_64"))))]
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
    #[cfg(target_arch = "aarch64")]
    {
        // SAFETY: NEON is always present on AArch64. The caller checked slice lengths.
        unsafe { aarch64::lanes(a, b, out, divide) };
    }
    true
}
