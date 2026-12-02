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

/// The numbers of an error detail are valid only if their bit in `set` is set.
pub const RM_TEOS10_DETAIL_EXPECTED: u32 = 1;
/// The bit of `found`.
pub const RM_TEOS10_DETAIL_FOUND: u32 = 2;
/// The bit of `index`.
pub const RM_TEOS10_DETAIL_INDEX: u32 = 4;
/// The bit of `expected_value`.
pub const RM_TEOS10_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The bit of `found_value`.
pub const RM_TEOS10_DETAIL_FOUND_VALUE: u32 = 16;

/// The caller-owned detail of a failed call. The library stores nothing between calls.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmTeos10ErrorDetail {
    /// The status code that the call returned.
    pub code: i32,
    /// The bits of the numbers that are valid.
    pub set: u32,
    /// An expected count or size, valid if its bit is set.
    pub expected: u64,
    /// A found count or size, valid if its bit is set.
    pub found: u64,
    /// An index, valid if its bit is set.
    pub index: u64,
    /// An expected value, valid if its bit is set.
    pub expected_value: f64,
    /// A found value, valid if its bit is set.
    pub found_value: f64,
    /// The core name of the field (NUL-terminated UTF-8), empty if none.
    pub field: [c_char; 32],
    /// The reason (NUL-terminated UTF-8), empty if none.
    pub reason: [c_char; 128],
}

const ZERO_DETAIL: RmTeos10ErrorDetail = RmTeos10ErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};

/// A failed call: the status code, the core field name and the reason.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

/// The fault of a core error. Its code is `error_code(e, inputs)`.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

// Copies `text` as UTF-8 into `dst`, cut at a character boundary, keeping a final 0.
fn copy_text(text: &str, dst: &mut [c_char]) {
    let max = dst.len().saturating_sub(1);
    let mut used = 0_usize;
    let mut slots = dst.iter_mut();
    for ch in text.chars() {
        used = used.saturating_add(ch.len_utf8());
        if used > max {
            break;
        }
        let mut buf = [0_u8; 4];
        for b in ch.encode_utf8(&mut buf).bytes() {
            if let Some(slot) = slots.next() {
                *slot = c_char::from_ne_bytes([b]);
            }
        }
    }
}

impl Fault {
    /// The detail struct of this fault: all zero except the code and the two texts.
    #[must_use]
    pub fn detail(&self) -> RmTeos10ErrorDetail {
        let mut d = ZERO_DETAIL;
        d.code = self.code;
        copy_text(self.field, &mut d.field);
        copy_text(self.reason, &mut d.reason);
        d
    }
}

// Writes the whole struct once, if `detail` is not null, and returns the code.
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmTeos10ErrorDetail) -> i32 {
    let (code, value) = match result {
        Ok(()) => (RM_TEOS10_OK, ZERO_DETAIL),
        Err(fault) => (fault.code, fault.detail()),
    };
    if !detail.is_null() {
        // SAFETY: the caller supplies null or an aligned pointer valid for one struct write.
        unsafe { detail.write(value) };
    }
    code
}

unsafe fn call<T: Float>(
    out: *mut T,
    inputs: &[&str],
    f: impl FnOnce() -> Result<T, Error>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(Fault {
            code: RM_TEOS10_NULL_POINTER + input_position(inputs.len()),
            field: "out",
            reason: "the pointer is null",
        });
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return Err(Fault {
            code: RM_TEOS10_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(value) => {
            // SAFETY: the caller supplies an aligned, writable pointer, checked non-null above.
            unsafe { out.write(value) };
            Ok(())
        }
        Err(e) => Err(fault_of(&e, inputs)),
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
        /// `out` must be null or aligned and writable for one value. `detail` is null, or aligned and
        /// valid for a write of one struct, and it does not overlap another argument. The library
        /// does not check overlap. Use one struct per call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty),+, out: *mut $ty, detail: *mut RmTeos10ErrorDetail) -> i32 {
            // SAFETY: the output pointer requirements are passed through to the caller.
            unsafe { finish(call(out, &[$(stringify!($arg)),+], || $path($($arg),+)), detail) }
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
        /// `out` must be null or aligned and writable for one value. `detail` is null, or aligned and
        /// valid for a write of one struct, and it does not overlap another argument. The library
        /// does not check overlap. Use one struct per call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($order: u32),+, $($arg: $ty),+, out: *mut $ty, detail: *mut RmTeos10ErrorDetail) -> i32 {
            // SAFETY: the output pointer requirements are passed through to the caller.
            unsafe { finish(call(out, &[$(stringify!($order)),+, $(stringify!($arg)),+], || $path($($order),+, $($arg),+)), detail) }
        }
    };
}

#[rustfmt::skip]
export!("Reference Salinity in g/kg from Practical Salinity.", rm_teos10_sr_from_sp, rm_teos10_sr_from_sp_f32, ricemath_teos10::salinity::sr_from_sp, sp);
#[rustfmt::skip]
export!("Practical Salinity (dimensionless) from Reference Salinity.", rm_teos10_sp_from_sr, rm_teos10_sp_from_sr_f32, ricemath_teos10::salinity::sp_from_sr, sr);
#[rustfmt::skip]
export!("Absolute Salinity in g/kg with a caller-given anomaly.", rm_teos10_sa_from_sp, rm_teos10_sa_from_sp_f32, ricemath_teos10::salinity::sa_from_sp, sp, delta_sa);
#[rustfmt::skip]
export!("Practical Salinity (dimensionless) with a caller-given anomaly.", rm_teos10_sp_from_sa, rm_teos10_sp_from_sa_f32, ricemath_teos10::salinity::sp_from_sa, sa, delta_sa);
#[rustfmt::skip]
export!("Potential temperature in degrees C at a reference pressure in dbar.", rm_teos10_pt_from_t, rm_teos10_pt_from_t_f32, ricemath_teos10::potential::pt_from_t, sa, t, p, p_ref);
#[rustfmt::skip]
export!("Potential temperature in degrees C at zero sea pressure.", rm_teos10_pt0_from_t, rm_teos10_pt0_from_t_f32, ricemath_teos10::potential::pt0_from_t, sa, t, p);
#[rustfmt::skip]
export!("In-situ density in kg/m^3.", rm_teos10_rho_t, rm_teos10_rho_t_f32, ricemath_teos10::density::rho_t, sa, t, p);
#[rustfmt::skip]
export!("Specific volume in m^3/kg.", rm_teos10_specvol_t, rm_teos10_specvol_t_f32, ricemath_teos10::density::specvol_t, sa, t, p);
#[rustfmt::skip]
export!("Thermal expansion coefficient in 1/K.", rm_teos10_alpha_wrt_t, rm_teos10_alpha_wrt_t_f32, ricemath_teos10::density::alpha_wrt_t, sa, t, p);
#[rustfmt::skip]
export!("Haline contraction coefficient in kg/g.", rm_teos10_beta_const_t, rm_teos10_beta_const_t_f32, ricemath_teos10::density::beta_const_t, sa, t, p);
#[rustfmt::skip]
export!("Isentropic compressibility in 1/Pa.", rm_teos10_kappa_t, rm_teos10_kappa_t_f32, ricemath_teos10::density::kappa_t, sa, t, p);
#[rustfmt::skip]
export!("Isothermal compressibility in 1/Pa.", rm_teos10_kappa_const_t, rm_teos10_kappa_const_t_f32, ricemath_teos10::density::kappa_const_t, sa, t, p);
#[rustfmt::skip]
export!("Sound speed in m/s.", rm_teos10_sound_speed_t, rm_teos10_sound_speed_t_f32, ricemath_teos10::density::sound_speed_t, sa, t, p);
#[rustfmt::skip]
export_orders!("Gibbs energy in J/kg, derivatives per g/kg, K and Pa.", rm_teos10_gibbs, rm_teos10_gibbs_f32, ricemath_teos10::gibbs::gibbs, [ns, nt, np], sa, t, p);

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
        let mut source = ricemath_teos10::VERSION.as_bytes();
        let mut target: &mut [u8] = &mut bytes;
        while let Some((value, rest)) = source.split_first() {
            let Some((slot, tail)) = target.split_first_mut() else {
                break;
            };
            *slot = *value;
            source = rest;
            target = tail;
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
            let code = unsafe { $ffi($($arg),+, &raw mut out, core::ptr::null_mut()) };
            let expected: $ty = $path($($arg),+).unwrap();
            assert_eq!(code, RM_TEOS10_OK);
            assert_eq!(out.to_bits(), expected.to_bits());
        }};
    }
    macro_rules! failed {
        ($out:ident, $marker:ident, $code:expr, $ffi:ident, $($arg:expr),+) => {{
            // SAFETY: out is aligned and writable for one value.
            let code = unsafe { $ffi($($arg),+, &raw mut $out, core::ptr::null_mut()) };
            assert_eq!(code, $code);
            assert_eq!($out.to_bits(), $marker.to_bits());
        }};
    }
    #[rustfmt::skip]
    macro_rules! precision_tests {
        ($module:ident, $ty:ty, $sr_from_sp:ident, $sp_from_sr:ident, $sa_from_sp:ident, $sp_from_sa:ident, $pt_from_t:ident, $pt0_from_t:ident, $rho_t:ident, $specvol_t:ident, $alpha_wrt_t:ident, $beta_const_t:ident, $kappa_t:ident, $kappa_const_t:ident, $sound_speed_t:ident, $gibbs:ident) => {
            mod $module {
                use super::*;
                #[test]
                fn core_bits() {
                    check!($ty, $sr_from_sp, ricemath_teos10::salinity::sr_from_sp, 35.0);
                    check!($ty, $sp_from_sr, ricemath_teos10::salinity::sp_from_sr, 35.165_04);
                    check!($ty, $sa_from_sp, ricemath_teos10::salinity::sa_from_sp, 35.0, 0.0);
                    check!($ty, $sp_from_sa, ricemath_teos10::salinity::sp_from_sa, 35.165_04, 0.001);
                    for (sa, t, p) in [(35.165_04, 10.0, 1000.0), (5.0, -1.0, 0.0)] {
                        check!($ty, $pt0_from_t, ricemath_teos10::potential::pt0_from_t, sa, t, p);
                        check!($ty, $rho_t, ricemath_teos10::density::rho_t, sa, t, p);
                        check!($ty, $specvol_t, ricemath_teos10::density::specvol_t, sa, t, p);
                        check!($ty, $alpha_wrt_t, ricemath_teos10::density::alpha_wrt_t, sa, t, p);
                        check!($ty, $beta_const_t, ricemath_teos10::density::beta_const_t, sa, t, p);
                        check!($ty, $kappa_t, ricemath_teos10::density::kappa_t, sa, t, p);
                        check!($ty, $kappa_const_t, ricemath_teos10::density::kappa_const_t, sa, t, p);
                        check!($ty, $sound_speed_t, ricemath_teos10::density::sound_speed_t, sa, t, p);
                        for p_ref in [0.0, 1000.0] {
                            check!($ty, $pt_from_t, ricemath_teos10::potential::pt_from_t, sa, t, p, p_ref);
                        }
                    }
                    for (ns, nt, np) in [ (0, 0, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1), (0, 2, 0), (1, 1, 0), (0, 1, 1), ] {
                        check!($ty, $gibbs, ricemath_teos10::gibbs::gibbs, ns, nt, np, 35.165_04, 10.0, 1000.0);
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
                    let code = unsafe { $rho_t(35.0, 10.0, 1000.0, core::ptr::null_mut(), core::ptr::null_mut()) };
                    assert_eq!(code, 1028);
                    // SAFETY: null output is explicitly accepted by the C boundary.
                    let code = unsafe { $sr_from_sp(35.0, core::ptr::null_mut(), core::ptr::null_mut()) };
                    assert_eq!(code, 516);
                    // SAFETY: null output is explicitly accepted by the C boundary.
                    let code = unsafe { $gibbs(0, 0, 0, 35.0, 10.0, 1000.0, core::ptr::null_mut(), core::ptr::null_mut()) };
                    assert_eq!(code, 1796);
                }
            }
        };
    }
    #[rustfmt::skip]
    precision_tests!( f64_tests, f64, rm_teos10_sr_from_sp, rm_teos10_sp_from_sr, rm_teos10_sa_from_sp, rm_teos10_sp_from_sa, rm_teos10_pt_from_t, rm_teos10_pt0_from_t, rm_teos10_rho_t, rm_teos10_specvol_t, rm_teos10_alpha_wrt_t, rm_teos10_beta_const_t, rm_teos10_kappa_t, rm_teos10_kappa_const_t, rm_teos10_sound_speed_t, rm_teos10_gibbs );
    #[rustfmt::skip]
    precision_tests!( f32_tests, f32, rm_teos10_sr_from_sp_f32, rm_teos10_sp_from_sr_f32, rm_teos10_sa_from_sp_f32, rm_teos10_sp_from_sa_f32, rm_teos10_pt_from_t_f32, rm_teos10_pt0_from_t_f32, rm_teos10_rho_t_f32, rm_teos10_specvol_t_f32, rm_teos10_alpha_wrt_t_f32, rm_teos10_beta_const_t_f32, rm_teos10_kappa_t_f32, rm_teos10_kappa_const_t_f32, rm_teos10_sound_speed_t_f32, rm_teos10_gibbs_f32 );

    #[cfg(feature = "std")]
    #[test]
    fn panic_and_null_short_circuit() {
        let mut out = 123.0_f64;
        let mut d = ZERO_DETAIL;
        // SAFETY: out is aligned and writable for one value.
        let result = unsafe { call(&raw mut out, &["x"], || panic!("boundary test")) };
        // SAFETY: d is a valid struct.
        let code = unsafe { finish(result, &raw mut d) };
        assert_eq!(code, RM_TEOS10_PANIC);
        assert_eq!(out.to_bits(), 123.0_f64.to_bits());
        assert_eq!(d.code, 5);
        assert_eq!(text(&d.reason), "the library had an internal error");
        // SAFETY: null output is explicitly accepted and must prevent closure evaluation.
        let result =
            unsafe { call::<f64>(core::ptr::null_mut(), &["x"], || panic!("must not run")) };
        // SAFETY: a null detail is accepted.
        let code = unsafe { finish(result, core::ptr::null_mut()) };
        assert_eq!(code, 516);
    }

    fn text(a: &[c_char]) -> &str {
        // SAFETY: c_char and u8 have the same size and alignment.
        let bytes: &[u8] = unsafe { core::slice::from_raw_parts(a.as_ptr().cast(), a.len()) };
        let end = bytes.iter().position(|b| *b == 0).unwrap();
        assert!(bytes[end..].iter().all(|b| *b == 0));
        core::str::from_utf8(&bytes[..end]).unwrap()
    }

    fn dirty() -> RmTeos10ErrorDetail {
        RmTeos10ErrorDetail {
            code: -7,
            set: 31,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }

    #[test]
    fn layout() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmTeos10ErrorDetail>(), 208);
        assert_eq!(offset_of!(RmTeos10ErrorDetail, code), 0);
        assert_eq!(offset_of!(RmTeos10ErrorDetail, set), 4);
        assert_eq!(offset_of!(RmTeos10ErrorDetail, expected), 8);
        assert_eq!(offset_of!(RmTeos10ErrorDetail, found), 16);
        assert_eq!(offset_of!(RmTeos10ErrorDetail, index), 24);
        assert_eq!(offset_of!(RmTeos10ErrorDetail, expected_value), 32);
        assert_eq!(offset_of!(RmTeos10ErrorDetail, found_value), 40);
        assert_eq!(offset_of!(RmTeos10ErrorDetail, field), 48);
        assert_eq!(offset_of!(RmTeos10ErrorDetail, reason), 80);
    }

    fn assert_zero_numbers(d: &RmTeos10ErrorDetail) {
        assert_eq!(d.set, 0);
        assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
        assert_eq!(
            (d.expected_value.to_bits(), d.found_value.to_bits()),
            (0, 0)
        );
    }

    macro_rules! detail_tests {
        ($module:ident, $ty:ty, $rho:ident, $gibbs:ident, $sa_from_sp:ident) => {
            mod $module {
                use super::*;
                #[test]
                fn details() {
                    let mut out: $ty = 123.0;
                    let mut d = dirty();
                    // SAFETY: out and d are aligned and writable.
                    let c = unsafe { $rho(-1.0, 10.0, 1000.0, &raw mut out, &raw mut d) };
                    assert_eq!((c, d.code, text(&d.field)), (257, 257, "sa"));
                    assert_eq!(text(&d.reason), "must be finite and at least 0");
                    assert_zero_numbers(&d);
                    let mut d = dirty();
                    let c =
                        // SAFETY: as above.
                        unsafe { $gibbs(2, 1, 0, 35.0, 10.0, 1000.0, &raw mut out, &raw mut d) };
                    assert_eq!((c, text(&d.field)), (1, "order"));
                    assert_eq!(text(&d.reason), "ns + nt + np must be at most 2");
                    assert_zero_numbers(&d);
                    let mut d = dirty();
                    // SAFETY: as above.
                    let c = unsafe { $sa_from_sp(0.0, -0.01, &raw mut out, &raw mut d) };
                    assert_eq!((c, text(&d.field)), (2, ""));
                    assert_eq!(text(&d.reason), "the Absolute Salinity is below 0");
                    assert_zero_numbers(&d);
                    let mut d = dirty();
                    // SAFETY: null out is accepted.
                    let c = unsafe { $rho(35.0, 10.0, 1000.0, core::ptr::null_mut(), &raw mut d) };
                    assert_eq!((c, text(&d.field)), (1028, "out"));
                    assert_eq!(text(&d.reason), "the pointer is null");
                    assert_eq!(
                        out.to_bits(),
                        {
                            let m: $ty = 123.0;
                            m
                        }
                        .to_bits()
                    );
                    let c =
                        // SAFETY: null detail is accepted.
                        unsafe { $rho(-1.0, 10.0, 1000.0, &raw mut out, core::ptr::null_mut()) };
                    assert_eq!(c, 257);
                    assert_eq!(
                        out.to_bits(),
                        {
                            let m: $ty = 123.0;
                            m
                        }
                        .to_bits()
                    );
                    // success clears the struct
                    let mut d = dirty();
                    // SAFETY: as above.
                    let c = unsafe { $rho(35.0, 10.0, 1000.0, &raw mut out, &raw mut d) };
                    assert_eq!(c, 0);
                    assert_eq!(d, ZERO_DETAIL);
                }
            }
        };
    }
    detail_tests!(
        detail_f64,
        f64,
        rm_teos10_rho_t,
        rm_teos10_gibbs,
        rm_teos10_sa_from_sp
    );
    detail_tests!(
        detail_f32,
        f32,
        rm_teos10_rho_t_f32,
        rm_teos10_gibbs_f32,
        rm_teos10_sa_from_sp_f32
    );

    #[test]
    fn fault_variants() {
        let inputs = ["sa", "t", "p", "p_ref"];
        let f = fault_of(
            &Error::InvalidInput {
                name: "p_ref",
                reason: "must be finite and at least 0",
            },
            &inputs,
        );
        let d = f.detail();
        assert_eq!((d.code, text(&d.field)), (1025, "p_ref"));
        assert_zero_numbers(&d);
        let f = fault_of(
            &Error::NoConvergence {
                reason: "the Newton iteration did not meet its stop rule",
            },
            &inputs,
        );
        let d = f.detail();
        assert_eq!((d.code, text(&d.field)), (3, ""));
        assert_eq!(
            text(&d.reason),
            "the Newton iteration did not meet its stop rule"
        );
        assert_zero_numbers(&d);
        let f = fault_of(
            &Error::NoValue {
                reason: "the result is not a finite value of the type",
            },
            &inputs,
        );
        let d = f.detail();
        assert_eq!(d.code, 2);
        assert_zero_numbers(&d);
    }

    #[test]
    fn text_cut() {
        let long = "abcdefghijklmnopqrstuvwxyzabcdefghijklmn";
        for (n, want) in [(31, 31), (32, 31), (40, 31)] {
            let mut dst = [0; 32];
            copy_text(long.get(..n).unwrap(), &mut dst);
            assert_eq!(text(&dst).len(), want);
        }
        let s = "a".repeat(30) + "é" + "z";
        let mut dst = [0; 32];
        copy_text(&s, &mut dst);
        assert_eq!(text(&dst).len(), 30);
        let s = "a".repeat(29) + "éz";
        let mut dst = [0; 32];
        copy_text(&s, &mut dst);
        assert_eq!(text(&dst).len(), 31);
    }

    #[cfg(feature = "std")]
    #[test]
    fn threads_keep_own_details() {
        let handles: Vec<_> = (0..4)
            .map(|_| {
                std::thread::spawn(|| {
                    for _ in 0..100 {
                        let mut out = 1.0_f64;
                        let mut d = dirty();
                        // SAFETY: out and d are valid.
                        let c = unsafe {
                            rm_teos10_rho_t(-1.0, 10.0, 1000.0, &raw mut out, &raw mut d)
                        };
                        assert_eq!((c, d.code, text(&d.field)), (257, 257, "sa"));
                        let mut d = dirty();
                        // SAFETY: out and d are valid.
                        let c = unsafe {
                            rm_teos10_gibbs(2, 1, 0, 1.0, 1.0, 1.0, &raw mut out, &raw mut d)
                        };
                        assert_eq!((c, text(&d.field)), (1, "order"));
                    }
                })
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
    }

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
            let name = unsafe { CStr::from_ptr(rm_teos10_error_kind_name(code)) };
            assert_eq!(name, expected);
        }
        // SAFETY: the function returns a static NUL-terminated version string.
        let version = unsafe { CStr::from_ptr(rm_teos10_version()) };
        assert_eq!(version.to_str().unwrap(), ricemath_teos10::VERSION);
    }
}
