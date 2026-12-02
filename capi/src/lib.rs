//! Stateless C interface to `ricemath-teos10`.
//! Outputs are written only after every pointer is checked and the core succeeds.
//! The f32 functions take and give C `float`, as the core's f32 functions do.
//! Returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_teos10::{Error, Float};

// The core functions return errors and do not panic. A static library is the last
// Rust artifact of a firmware image, so it must hold the handler.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// The call succeeded.
pub const RM_TEOS10_OK: i32 = 0;
/// A core `Error::InvalidInput`.
pub const RM_TEOS10_INVALID_INPUT: i32 = 1;
/// A core `Error::NoValue`.
pub const RM_TEOS10_NO_VALUE: i32 = 2;
/// A core `Error::NoConvergence`.
pub const RM_TEOS10_NO_CONVERGENCE: i32 = 3;
/// An output pointer is null.
pub const RM_TEOS10_NULL_POINTER: i32 = 4;
/// A panic was caught at the C boundary.
pub const RM_TEOS10_PANIC: i32 = 5;
/// A core error variant unknown to this version.
pub const RM_TEOS10_UNKNOWN_ERROR: i32 = 6;

/// Encodes the error kind and, if named, the one-based input position times 256.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let position = inputs.iter().position(|input| input == name);
            RM_TEOS10_INVALID_INPUT + position.map_or(0, input_position)
        }
        Error::NoValue { .. } => RM_TEOS10_NO_VALUE,
        Error::NoConvergence { .. } => RM_TEOS10_NO_CONVERGENCE,
        _ => RM_TEOS10_UNKNOWN_ERROR,
    }
}

// C exports have at most six inputs; unencodable positions carry no position.
fn input_position(index: usize) -> i32 {
    i32::try_from(index)
        .ok()
        .and_then(|k| k.checked_add(1))
        .and_then(|k| k.checked_mul(256))
        .unwrap_or(0)
}

unsafe fn call<T: Float>(
    out: *mut T,
    inputs: &[&str],
    f: impl FnOnce() -> Result<T, Error>,
) -> i32 {
    if out.is_null() {
        return RM_TEOS10_NULL_POINTER + input_position(inputs.len());
    }
    #[cfg(feature = "std")]
    let result = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) {
        Ok(result) => result,
        Err(_) => return RM_TEOS10_PANIC,
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(value) => {
            // SAFETY: the caller supplies an aligned, writable pointer, checked non-null above.
            unsafe { out.write(value) };
            RM_TEOS10_OK
        }
        Err(e) => error_code(&e, inputs),
    }
}

macro_rules! export {
    ($doc:literal, $name:ident, $name_f32:ident, $path:path, $($arg:ident),+) => {
        export!(@one $doc, $name, $path, f64, $($arg),+);
        export!(@one $doc, $name_f32, $path, f32, $($arg),+);
    };
    (@one $doc:literal, $name:ident, $path:path, $ty:ty, $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or aligned and writable for one value.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty),+, out: *mut $ty) -> i32 {
            // SAFETY: the output pointer requirements are passed through to the caller.
            unsafe { call(out, &[$(stringify!($arg)),+], || $path($($arg),+)) }
        }
    };
}

macro_rules! export_orders {
    ($doc:literal, $name:ident, $name_f32:ident, $path:path, [$($order:ident),+], $($arg:ident),+) => {
        export_orders!(@one $doc, $name, $path, f64, [$($order),+], $($arg),+);
        export_orders!(@one $doc, $name_f32, $path, f32, [$($order),+], $($arg),+);
    };
    (@one $doc:literal, $name:ident, $path:path, $ty:ty, [$($order:ident),+], $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or aligned and writable for one value.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($order: u32),+, $($arg: $ty),+, out: *mut $ty) -> i32 {
            // SAFETY: the output pointer requirements are passed through to the caller.
            unsafe { call(out, &[$(stringify!($order)),+, $(stringify!($arg)),+], || $path($($order),+, $($arg),+)) }
        }
    };
}

#[rustfmt::skip]
export!( "Reference Salinity in g/kg from Practical Salinity.", rm_teos10_sr_from_sp, rm_teos10_sr_from_sp_f32, ricemath_teos10::salinity::sr_from_sp, sp );
#[rustfmt::skip]
export!( "Practical Salinity (dimensionless) from Reference Salinity.", rm_teos10_sp_from_sr, rm_teos10_sp_from_sr_f32, ricemath_teos10::salinity::sp_from_sr, sr );
#[rustfmt::skip]
export!( "Absolute Salinity in g/kg with a caller-given anomaly.", rm_teos10_sa_from_sp, rm_teos10_sa_from_sp_f32, ricemath_teos10::salinity::sa_from_sp, sp, delta_sa );
#[rustfmt::skip]
export!( "Practical Salinity (dimensionless) with a caller-given anomaly.", rm_teos10_sp_from_sa, rm_teos10_sp_from_sa_f32, ricemath_teos10::salinity::sp_from_sa, sa, delta_sa );
#[rustfmt::skip]
export!( "Potential temperature in degrees C at a reference pressure in dbar.", rm_teos10_pt_from_t, rm_teos10_pt_from_t_f32, ricemath_teos10::potential::pt_from_t, sa, t, p, p_ref );
#[rustfmt::skip]
export!( "Potential temperature in degrees C at zero sea pressure.", rm_teos10_pt0_from_t, rm_teos10_pt0_from_t_f32, ricemath_teos10::potential::pt0_from_t, sa, t, p );
#[rustfmt::skip]
export!( "In-situ density in kg/m^3.", rm_teos10_rho_t, rm_teos10_rho_t_f32, ricemath_teos10::density::rho_t, sa, t, p );
#[rustfmt::skip]
export!( "Specific volume in m^3/kg.", rm_teos10_specvol_t, rm_teos10_specvol_t_f32, ricemath_teos10::density::specvol_t, sa, t, p );
#[rustfmt::skip]
export!( "Thermal expansion coefficient in 1/K.", rm_teos10_alpha_wrt_t, rm_teos10_alpha_wrt_t_f32, ricemath_teos10::density::alpha_wrt_t, sa, t, p );
#[rustfmt::skip]
export!( "Haline contraction coefficient in kg/g.", rm_teos10_beta_const_t, rm_teos10_beta_const_t_f32, ricemath_teos10::density::beta_const_t, sa, t, p );
#[rustfmt::skip]
export!( "Isentropic compressibility in 1/Pa.", rm_teos10_kappa_t, rm_teos10_kappa_t_f32, ricemath_teos10::density::kappa_t, sa, t, p );
#[rustfmt::skip]
export!( "Isothermal compressibility in 1/Pa.", rm_teos10_kappa_const_t, rm_teos10_kappa_const_t_f32, ricemath_teos10::density::kappa_const_t, sa, t, p );
#[rustfmt::skip]
export!( "Sound speed in m/s.", rm_teos10_sound_speed_t, rm_teos10_sound_speed_t_f32, ricemath_teos10::density::sound_speed_t, sa, t, p );
#[rustfmt::skip]
export_orders!( "Gibbs energy in J/kg, derivatives per g/kg, K and Pa.", rm_teos10_gibbs, rm_teos10_gibbs_f32, ricemath_teos10::gibbs::gibbs, [ns, nt, np], sa, t, p );

/// Returns the low-byte error kind of an encoded status.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_teos10_error_kind(code: i32) -> i32 {
    code & 255
}

/// Returns the static NUL-terminated name of the low-byte error kind.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_teos10_error_kind_name(code: i32) -> *const c_char {
    match rm_teos10_error_kind(code) {
        RM_TEOS10_OK => c"ok",
        RM_TEOS10_INVALID_INPUT => c"invalid_input",
        RM_TEOS10_NO_VALUE => c"no_value",
        RM_TEOS10_NO_CONVERGENCE => c"no_convergence",
        RM_TEOS10_NULL_POINTER => c"null_pointer",
        RM_TEOS10_PANIC => c"panic",
        RM_TEOS10_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

/// Returns the core version as a static NUL-terminated string.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_teos10_version() -> *const c_char {
    static VERSION: [u8; ricemath_teos10::VERSION.len() + 1] = {
        let mut bytes = [0; ricemath_teos10::VERSION.len() + 1];
        let mut index = 0;
        while index < ricemath_teos10::VERSION.len() {
            bytes[index] = ricemath_teos10::VERSION.as_bytes()[index];
            index += 1;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;

    macro_rules! check {
                        ($ty:ty, $ffi:ident, $path:path, $($arg:expr),+) => {{
                            let mut out: $ty = 123.0;
                            // SAFETY: out is aligned and writable for one value.
                            let code = unsafe { $ffi($($arg),+, &raw mut out) };
                            assert_eq!(code, RM_TEOS10_OK);
                            assert_eq!(out.to_bits(), { let expected: $ty = $path($($arg),+).unwrap(); expected.to_bits() });
                        }};
                    }
    macro_rules! failed {
                        ($out:ident, $marker:ident, $code:expr, $ffi:ident, $($arg:expr),+) => {{
                            // SAFETY: out is aligned and writable for one value.
                            assert_eq!(unsafe { $ffi($($arg),+, &raw mut $out) }, $code);
                            assert_eq!($out.to_bits(), $marker.to_bits());
                        }};
                    }
    macro_rules! precision_tests {
        ($module:ident, $ty:ty, $sr_from_sp:ident, $sp_from_sr:ident, $sa_from_sp:ident, $sp_from_sa:ident, $pt_from_t:ident, $pt0_from_t:ident, $rho_t:ident, $specvol_t:ident, $alpha_wrt_t:ident, $beta_const_t:ident, $kappa_t:ident, $kappa_const_t:ident, $sound_speed_t:ident, $gibbs:ident) => {
            mod $module {
                use super::*;
                #[test]
                fn core_bits() {
                    check!(
                        $ty,
                        $sr_from_sp,
                        ricemath_teos10::salinity::sr_from_sp,
                        35.0
                    );
                    check!(
                        $ty,
                        $sp_from_sr,
                        ricemath_teos10::salinity::sp_from_sr,
                        35.165_04
                    );
                    check!(
                        $ty,
                        $sa_from_sp,
                        ricemath_teos10::salinity::sa_from_sp,
                        35.0,
                        0.0
                    );
                    check!(
                        $ty,
                        $sp_from_sa,
                        ricemath_teos10::salinity::sp_from_sa,
                        35.165_04,
                        0.001
                    );
                    for (sa, t, p) in [(35.165_04, 10.0, 1000.0), (5.0, -1.0, 0.0)] {
                        check!(
                            $ty,
                            $pt0_from_t,
                            ricemath_teos10::potential::pt0_from_t,
                            sa,
                            t,
                            p
                        );
                        check!($ty, $rho_t, ricemath_teos10::density::rho_t, sa, t, p);
                        check!(
                            $ty,
                            $specvol_t,
                            ricemath_teos10::density::specvol_t,
                            sa,
                            t,
                            p
                        );
                        check!(
                            $ty,
                            $alpha_wrt_t,
                            ricemath_teos10::density::alpha_wrt_t,
                            sa,
                            t,
                            p
                        );
                        check!(
                            $ty,
                            $beta_const_t,
                            ricemath_teos10::density::beta_const_t,
                            sa,
                            t,
                            p
                        );
                        check!($ty, $kappa_t, ricemath_teos10::density::kappa_t, sa, t, p);
                        check!(
                            $ty,
                            $kappa_const_t,
                            ricemath_teos10::density::kappa_const_t,
                            sa,
                            t,
                            p
                        );
                        check!(
                            $ty,
                            $sound_speed_t,
                            ricemath_teos10::density::sound_speed_t,
                            sa,
                            t,
                            p
                        );
                        for p_ref in [0.0, 1000.0] {
                            check!(
                                $ty,
                                $pt_from_t,
                                ricemath_teos10::potential::pt_from_t,
                                sa,
                                t,
                                p,
                                p_ref
                            );
                        }
                    }
                    for (ns, nt, np) in [
                        (0, 0, 0),
                        (1, 0, 0),
                        (0, 1, 0),
                        (0, 0, 1),
                        (0, 2, 0),
                        (1, 1, 0),
                        (0, 1, 1),
                    ] {
                        check!(
                            $ty,
                            $gibbs,
                            ricemath_teos10::gibbs::gibbs,
                            ns,
                            nt,
                            np,
                            35.165_04,
                            10.0,
                            1000.0
                        );
                    }
                }

                #[test]
                fn errors_preserve_output() {
                    let mut out: $ty = 123.0;
                    let marker = out;
                    failed!(out, marker, 257, $rho_t, -1.0, 10.0, 1000.0);
                    failed!(out, marker, 769, $rho_t, 35.0, 10.0, <$ty>::NAN);
                    failed!(out, marker, 1, $gibbs, 2, 1, 0, 35.0, 10.0, 1000.0);
                    failed!(out, marker, 2, $sa_from_sp, 0.0, -0.01);
                }

                #[test]
                fn null_output() {
                    // SAFETY: null output is explicitly accepted by the C boundary.
                    assert_eq!(
                        unsafe { $rho_t(35.0, 10.0, 1000.0, core::ptr::null_mut()) },
                        1028
                    );
                    // SAFETY: null output is explicitly accepted by the C boundary.
                    assert_eq!(unsafe { $sr_from_sp(35.0, core::ptr::null_mut()) }, 516);
                    // SAFETY: null output is explicitly accepted by the C boundary.
                    assert_eq!(
                        unsafe { $gibbs(0, 0, 0, 35.0, 10.0, 1000.0, core::ptr::null_mut()) },
                        1796
                    );
                }
            }
        };
    }
    #[rustfmt::skip]
    precision_tests!( f64_tests, f64, rm_teos10_sr_from_sp, rm_teos10_sp_from_sr, rm_teos10_sa_from_sp, rm_teos10_sp_from_sa, rm_teos10_pt_from_t, rm_teos10_pt0_from_t, rm_teos10_rho_t, rm_teos10_specvol_t, rm_teos10_alpha_wrt_t, rm_teos10_beta_const_t, rm_teos10_kappa_t, rm_teos10_kappa_const_t, rm_teos10_sound_speed_t, rm_teos10_gibbs );
    #[rustfmt::skip]
    precision_tests!( f32_tests, f32, rm_teos10_sr_from_sp_f32, rm_teos10_sp_from_sr_f32, rm_teos10_sa_from_sp_f32, rm_teos10_sp_from_sa_f32, rm_teos10_pt_from_t_f32, rm_teos10_pt0_from_t_f32, rm_teos10_rho_t_f32, rm_teos10_specvol_t_f32, rm_teos10_alpha_wrt_t_f32, rm_teos10_beta_const_t_f32, rm_teos10_kappa_t_f32, rm_teos10_kappa_const_t_f32, rm_teos10_sound_speed_t_f32, rm_teos10_gibbs_f32 );

    #[test]
    fn error_encoding() {
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, &["x"]), 3);
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "other",
                    reason: "r"
                },
                &["x"]
            ),
            1
        );
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "x",
                    reason: "r"
                },
                &["a", "x"]
            ),
            513
        );
        assert_eq!(rm_teos10_error_kind(769), 1);
    }

    #[test]
    fn static_strings() {
        for (code, expected) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"no_convergence"),
            (4, c"null_pointer"),
            (5, c"panic"),
            (6, c"unknown_error"),
            (99, c"unknown"),
            (7, c"unknown"),
            (769, c"invalid_input"),
        ] {
            // SAFETY: the function returns a static NUL-terminated string.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_teos10_error_kind_name(code)) },
                expected
            );
        }
        // SAFETY: the function returns a static NUL-terminated version string.
        let version = unsafe { CStr::from_ptr(rm_teos10_version()) };
        assert_eq!(version.to_str().unwrap(), ricemath_teos10::VERSION);
    }
}
