//! Stateless C interface to `ricemath-teos10`.
//! Outputs follow pointer checks and core success, except completed profile pairs remain on error.
//! The f32 functions take and give C `float`, as the core's f32 functions do.
//! Returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_teos10::Error;

pub mod bulk;
pub mod bulk_stats;
pub mod measured;
#[rustfmt::skip]
pub mod number_forms;
pub mod propagate;
mod uncertain;
pub use uncertain::{
    RM_TEOS10_INVALID_STD_DEV, RM_TEOS10_STD_DEV_UNAVAILABLE, rm_teos10_note_text,
};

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
/// An input or output pointer is null.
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

// Unencodable argument positions carry no position.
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

/// An exact ratio `num / den` of two 64-bit integers, the input of the `_ratio` forms.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmRatio {
    /// The numerator.
    pub num: i64,
    /// The denominator. It must not be 0.
    pub den: i64,
}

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

unsafe fn call<T>(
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

#[rustfmt::skip]
export!("Potential enthalpy in J/kg from potential temperature.", rm_teos10_pot_enthalpy_from_pt, rm_teos10_pot_enthalpy_from_pt_f32, ricemath_teos10::conservative::pot_enthalpy_from_pt, sa, pt);
#[rustfmt::skip]
export!("Conservative Temperature in degrees C from potential temperature.", rm_teos10_ct_from_pt, rm_teos10_ct_from_pt_f32, ricemath_teos10::conservative::ct_from_pt, sa, pt);
#[rustfmt::skip]
export!("Potential temperature in degrees C from Conservative Temperature.", rm_teos10_pt_from_ct, rm_teos10_pt_from_ct_f32, ricemath_teos10::conservative::pt_from_ct, sa, ct);
#[rustfmt::skip]
export!("Conservative Temperature in degrees C from in-situ temperature.", rm_teos10_ct_from_t, rm_teos10_ct_from_t_f32, ricemath_teos10::conservative::ct_from_t, sa, t, p);
#[rustfmt::skip]
export!("In-situ temperature in degrees C from Conservative Temperature.", rm_teos10_t_from_ct, rm_teos10_t_from_ct_f32, ricemath_teos10::conservative::t_from_ct, sa, ct, p);
#[rustfmt::skip]
export!("Density from Conservative Temperature in kg/m^3.", rm_teos10_rho, rm_teos10_rho_f32, ricemath_teos10::ct_props::rho, sa, ct, p);
#[rustfmt::skip]
export!("Specific volume from Conservative Temperature in m^3/kg.", rm_teos10_specvol, rm_teos10_specvol_f32, ricemath_teos10::ct_props::specvol, sa, ct, p);
#[rustfmt::skip]
export!("Thermal expansion with respect to Conservative Temperature in 1/K.", rm_teos10_alpha, rm_teos10_alpha_f32, ricemath_teos10::ct_props::alpha, sa, ct, p);
#[rustfmt::skip]
export!("Haline contraction at fixed Conservative Temperature in kg/g.", rm_teos10_beta, rm_teos10_beta_f32, ricemath_teos10::ct_props::beta, sa, ct, p);
#[rustfmt::skip]
export!("Sound speed from Conservative Temperature in m/s.", rm_teos10_sound_speed, rm_teos10_sound_speed_f32, ricemath_teos10::ct_props::sound_speed, sa, ct, p);
#[rustfmt::skip]
export!("Potential density anomaly at zero sea pressure in kg/m^3.", rm_teos10_sigma0, rm_teos10_sigma0_f32, ricemath_teos10::ct_props::sigma0, sa, ct);
#[rustfmt::skip]
export!("Specific entropy in J/(kg K).", rm_teos10_entropy_t, rm_teos10_entropy_t_f32, ricemath_teos10::energy::entropy_t, sa, t, p);
#[rustfmt::skip]
export!("Specific enthalpy in J/kg.", rm_teos10_enthalpy_t, rm_teos10_enthalpy_t_f32, ricemath_teos10::energy::enthalpy_t, sa, t, p);
#[rustfmt::skip]
export!("Specific internal energy in J/kg.", rm_teos10_internal_energy_t, rm_teos10_internal_energy_t_f32, ricemath_teos10::energy::internal_energy_t, sa, t, p);
#[rustfmt::skip]
export!("Isobaric heat capacity in J/(kg K).", rm_teos10_cp_t, rm_teos10_cp_t_f32, ricemath_teos10::energy::cp_t, sa, t, p);
#[rustfmt::skip]
export!("Chemical potential of water in J/g.", rm_teos10_chem_potential_water_t, rm_teos10_chem_potential_water_t_f32, ricemath_teos10::chemical::chem_potential_water_t, sa, t, p);
#[rustfmt::skip]
export!("Relative chemical potential in J/g.", rm_teos10_chem_potential_relative_t, rm_teos10_chem_potential_relative_t_f32, ricemath_teos10::chemical::chem_potential_relative_t, sa, t, p);
#[rustfmt::skip]
export!("Dilution coefficient in J/g.", rm_teos10_dilution_coefficient_t, rm_teos10_dilution_coefficient_t_f32, ricemath_teos10::chemical::dilution_coefficient_t, sa, t, p);
#[rustfmt::skip]
export!("Air-free freezing temperature in degrees C.", rm_teos10_t_freezing, rm_teos10_t_freezing_f32, ricemath_teos10::freezing::t_freezing, sa, p);
#[rustfmt::skip]
export!("Conservative Temperature at air-free freezing in degrees C.", rm_teos10_ct_freezing, rm_teos10_ct_freezing_f32, ricemath_teos10::freezing::ct_freezing, sa, p);
#[rustfmt::skip]
export!("Ice density in kg/m^3.", rm_teos10_rho_ice, rm_teos10_rho_ice_f32, ricemath_teos10::ice::rho_ice, t, p);
#[rustfmt::skip]
export!("Buoyancy frequency squared of two bottles in 1/s^2.", rm_teos10_n_squared, rm_teos10_n_squared_f32, ricemath_teos10::stability::n_squared, sa1, ct1, p1, sa2, ct2, p2, grav);
#[rustfmt::skip]
export_orders!("Ice Gibbs energy in J/kg, derivatives per K and Pa.", rm_teos10_gibbs_ice, rm_teos10_gibbs_ice_f32, ricemath_teos10::ice::gibbs_ice, [nt, np], t, p);

macro_rules! export_profile {
    ($doc:literal, $name:ident, $name_f32:ident, $path:path, [$($scalar:ident)?], [$($out:ident),+]) => {
        export_profile!(@one $doc, $name, $path, f64, [$($scalar)?], [$($out),+]);
        export_profile!(@one $doc, $name_f32, $path, f32, [$($scalar)?], [$($out),+]);
    };
    (@one $doc:literal, $name:ident, $path:path, $ty:ty, [$($scalar:ident)?], [$($out:ident),+]) => {
        #[doc = $doc]
        /// Pair errors encode only their kind; earlier pair outputs remain written.
        ///
        /// # Safety
        /// Inputs must be aligned and readable for n values; outputs must be aligned,
        /// disjoint and writable for n - 1 values. For n < 2 no array memory is accessed.
        /// All arrays must be non-null. Detail is null or a disjoint writable struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            sa: *const $ty, ct: *const $ty, p: *const $ty, n: usize, $($scalar: $ty,)?
            $($out: *mut $ty,)+ detail: *mut RmTeos10ErrorDetail,
        ) -> i32 {
            unsafe fn profile(
                sa: *const $ty, ct: *const $ty, p: *const $ty, n: usize, $($scalar: $ty,)?
                $($out: *mut $ty,)+
            ) -> Result<(), Fault> {
                let inputs = ["sa", "ct", "p", "n", $(stringify!($scalar),)? $(stringify!($out)),+];
                let scalar_count = 0 $(+ { let _ = stringify!($scalar); 1 })?;
                for (index, (field, null)) in [
                    ("sa", sa.is_null()), ("ct", ct.is_null()), ("p", p.is_null()),
                    $((stringify!($out), $out.is_null())),+
                ].into_iter().enumerate() {
                    if null {
                        let position = index + if index < 3 { 0 } else { 1 + scalar_count };
                        return Err(Fault { code: RM_TEOS10_NULL_POINTER + input_position(position), field, reason: "the pointer is null" });
                    }
                }
                if n < 2 {
                    let empty: &[$ty] = &[];
                    return $path(empty, &[], &[], $($scalar,)? $({ let _ = stringify!($out); &mut [] },)+).map_err(|e| fault_of(&e, &inputs));
                }
                // SAFETY: caller guarantees aligned readable inputs of length n.
                let (sa, ct, p) = unsafe { (core::slice::from_raw_parts(sa, n), core::slice::from_raw_parts(ct, n), core::slice::from_raw_parts(p, n)) };
                $(
                    // SAFETY: caller guarantees aligned disjoint writable outputs of length n - 1.
                    let $out = unsafe { core::slice::from_raw_parts_mut($out, n - 1) };
                )+
                $path(sa, ct, p, $($scalar,)? $($out),+).map_err(|e| fault_of(&e, &[]))
            }
            // SAFETY: pointer requirements pass through to the caller.
            let run = || unsafe { profile(sa, ct, p, n, $($scalar,)? $($out),+) };
            #[cfg(feature = "std")]
            let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(run)).unwrap_or(Err(Fault {
                code: RM_TEOS10_PANIC, field: "", reason: "the library had an internal error",
            }));
            #[cfg(not(feature = "std"))]
            let result = run();
            // SAFETY: caller supplies null detail or a disjoint aligned writable struct.
            unsafe { finish(result, detail) }
        }
    };
}
#[rustfmt::skip]
export_profile!("Buoyancy frequency squared (1/s^2) and midpoint pressure (dbar) of a profile.", rm_teos10_n_squared_profile, rm_teos10_n_squared_profile_f32, ricemath_teos10::stability::n_squared_profile, [grav], [n2, p_mid]);

macro_rules! export_strf {
    ($doc:literal, $name:ident, $name_f32:ident, $path:path) => {
        export_strf!(@one $doc, $name, $path, f64);
        export_strf!(@one $doc, $name_f32, $path, f32);
    };
    (@one $doc:literal, $name:ident, $path:path, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Inputs must be aligned and readable for n values; `out` must be aligned, disjoint and
        /// writable for n values. For n = 0 no array memory is accessed. All arrays must be
        /// non-null. Detail is null or a disjoint writable struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            sa: *const $ty, ct: *const $ty, p: *const $ty, n: usize, p_ref: $ty,
            out: *mut $ty, detail: *mut RmTeos10ErrorDetail,
        ) -> i32 {
            unsafe fn strf(
                sa: *const $ty, ct: *const $ty, p: *const $ty, n: usize, p_ref: $ty, out: *mut $ty,
            ) -> Result<(), Fault> {
                for (index, (field, null)) in [
                    ("sa", sa.is_null()), ("ct", ct.is_null()), ("p", p.is_null()), ("out", out.is_null()),
                ].into_iter().enumerate() {
                    if null {
                        let position = if index < 3 { index } else { 5 };
                        return Err(Fault { code: RM_TEOS10_NULL_POINTER + input_position(position), field, reason: "the pointer is null" });
                    }
                }
                let inputs = ["sa", "ct", "p", "n", "p_ref", "out"];
                if n == 0 {
                    let empty: &mut [$ty] = &mut [];
                    return $path(&[], &[], &[], p_ref, empty).map_err(|e| fault_of(&e, &inputs));
                }
                // SAFETY: caller guarantees aligned readable inputs and a writable output of length n.
                let (sa, ct, p, out) = unsafe {
                    (core::slice::from_raw_parts(sa, n), core::slice::from_raw_parts(ct, n),
                     core::slice::from_raw_parts(p, n), core::slice::from_raw_parts_mut(out, n))
                };
                $path(sa, ct, p, p_ref, out).map_err(|e| fault_of(&e, &inputs))
            }
            // SAFETY: pointer requirements pass through to the caller.
            let run = || unsafe { strf(sa, ct, p, n, p_ref, out) };
            #[cfg(feature = "std")]
            let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(run)).unwrap_or(Err(Fault {
                code: RM_TEOS10_PANIC, field: "", reason: "the library had an internal error",
            }));
            #[cfg(not(feature = "std"))]
            let result = run();
            // SAFETY: caller supplies null detail or a disjoint aligned writable struct.
            unsafe { finish(result, detail) }
        }
    };
}

#[rustfmt::skip]
export!("Coriolis parameter in 1/s from latitude in degrees.", rm_teos10_coriolis, rm_teos10_coriolis_f32, ricemath_teos10::geostrophy::coriolis, lat);
#[rustfmt::skip]
export!("Geostrophic velocity in m/s from two streamfunction values (m^2/s^2), distance in m and latitude.", rm_teos10_geostrophic_velocity, rm_teos10_geostrophic_velocity_f32, ricemath_teos10::geostrophy::geostrophic_velocity, strf_a, strf_b, distance, lat);
#[rustfmt::skip]
export_strf!("Dynamic height anomaly of each level in m^2/s^2, trapezoidal rule.", rm_teos10_geo_strf_dyn_height_trapz, rm_teos10_geo_strf_dyn_height_trapz_f32, ricemath_teos10::geostrophy::geo_strf_dyn_height_trapz);
#[rustfmt::skip]
export_strf!("Montgomery streamfunction of each level in m^2/s^2, trapezoidal rule.", rm_teos10_geo_strf_montgomery_trapz, rm_teos10_geo_strf_montgomery_trapz_f32, ricemath_teos10::geostrophy::geo_strf_montgomery_trapz);

macro_rules! export_array {
    ($doc:literal, $name:ident, $name_f32:ident, $path:path, $count:literal, $($arg:ident),+) => {
        export_array!(@one $doc, $name, $path, f64, $count, $($arg),+);
        export_array!(@one $doc, $name_f32, $path, f32, $count, $($arg),+);
    };
    (@one $doc:literal, $name:ident, $path:path, $ty:ty, $count:literal, $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or aligned and writable for the documented number of values.
        /// `detail` is null or aligned and writable for one struct. Outputs must not overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty),+, out: *mut $ty, detail: *mut RmTeos10ErrorDetail) -> i32 {
            // SAFETY: the caller supplies space for the entire array and a disjoint detail.
            unsafe { finish(call(out.cast::<[$ty; $count]>(), &[$(stringify!($arg)),+], || $path($($arg),+).map(Into::into)), detail) }
        }
    };
}

#[rustfmt::skip]
export!("Specific entropy in J/(kg K) from potential temperature.", rm_teos10_entropy_from_pt, rm_teos10_entropy_from_pt_f32, ricemath_teos10::conservative::entropy_from_pt, sa, pt);
#[rustfmt::skip]
export!("Potential temperature in degrees C from entropy.", rm_teos10_pt_from_entropy, rm_teos10_pt_from_entropy_f32, ricemath_teos10::conservative::pt_from_entropy, sa, entropy);
#[rustfmt::skip]
export!("Specific entropy in J/(kg K) from Conservative Temperature.", rm_teos10_entropy_from_ct, rm_teos10_entropy_from_ct_f32, ricemath_teos10::conservative::entropy_from_ct, sa, ct);
#[rustfmt::skip]
export!("Conservative Temperature in degrees C from entropy.", rm_teos10_ct_from_entropy, rm_teos10_ct_from_entropy_f32, ricemath_teos10::conservative::ct_from_entropy, sa, entropy);
#[rustfmt::skip]
export_array!("CT derivatives [`CT_SA`, `CT_pt`], per g/kg and K.", rm_teos10_ct_first_derivatives, rm_teos10_ct_first_derivatives_f32, ricemath_teos10::conservative::ct_first_derivatives, 2, sa, pt);
#[rustfmt::skip]
export_array!("CT derivatives [`CT_SA`, `CT_t`, `CT_p`], per g/kg, K and Pa.", rm_teos10_ct_first_derivatives_wrt_t, rm_teos10_ct_first_derivatives_wrt_t_f32, ricemath_teos10::conservative::ct_first_derivatives_wrt_t, 3, sa, t, p);
#[rustfmt::skip]
export_array!("Potential-temperature derivatives [`pt_SA`, `pt_CT`], per g/kg and K.", rm_teos10_pt_first_derivatives, rm_teos10_pt_first_derivatives_f32, ricemath_teos10::conservative::pt_first_derivatives, 2, sa, ct);
#[rustfmt::skip]
export!("Conservative Temperature in degrees C from enthalpy in J/kg.", rm_teos10_ct_from_enthalpy, rm_teos10_ct_from_enthalpy_f32, ricemath_teos10::conservative::ct_from_enthalpy, sa, h, p);

#[rustfmt::skip]
export!("Sigma1; result order and units as in the Rust core.", rm_teos10_sigma1, rm_teos10_sigma1_f32, ricemath_teos10::ct_props::sigma1, sa, ct);
#[rustfmt::skip]
export!("Sigma2; result order and units as in the Rust core.", rm_teos10_sigma2, rm_teos10_sigma2_f32, ricemath_teos10::ct_props::sigma2, sa, ct);
#[rustfmt::skip]
export!("Sigma3; result order and units as in the Rust core.", rm_teos10_sigma3, rm_teos10_sigma3_f32, ricemath_teos10::ct_props::sigma3, sa, ct);
#[rustfmt::skip]
export!("Sigma4; result order and units as in the Rust core.", rm_teos10_sigma4, rm_teos10_sigma4_f32, ricemath_teos10::ct_props::sigma4, sa, ct);
#[rustfmt::skip]
export!("Enthalpy; result order and units as in the Rust core.", rm_teos10_enthalpy, rm_teos10_enthalpy_f32, ricemath_teos10::ct_props::enthalpy, sa, ct, p);
#[rustfmt::skip]
export!("Internal energy; result order and units as in the Rust core.", rm_teos10_internal_energy, rm_teos10_internal_energy_f32, ricemath_teos10::ct_props::internal_energy, sa, ct, p);
#[rustfmt::skip]
export!("Kappa; result order and units as in the Rust core.", rm_teos10_kappa, rm_teos10_kappa_f32, ricemath_teos10::ct_props::kappa, sa, ct, p);
#[rustfmt::skip]
export!("Alpha on beta; result order and units as in the Rust core.", rm_teos10_alpha_on_beta, rm_teos10_alpha_on_beta_f32, ricemath_teos10::ct_props::alpha_on_beta, sa, ct, p);
#[rustfmt::skip]
export!("Specvol anom standard; result order and units as in the Rust core.", rm_teos10_specvol_anom_standard, rm_teos10_specvol_anom_standard_f32, ricemath_teos10::ct_props::specvol_anom_standard, sa, ct, p);
#[rustfmt::skip]
export!("Dynamic enthalpy; result order and units as in the Rust core.", rm_teos10_dynamic_enthalpy, rm_teos10_dynamic_enthalpy_f32, ricemath_teos10::ct_props::dynamic_enthalpy, sa, ct, p);
#[rustfmt::skip]
export!("Sa from rho; result order and units as in the Rust core.", rm_teos10_sa_from_rho, rm_teos10_sa_from_rho_f32, ricemath_teos10::ct_props::sa_from_rho, rho, ct, p);
#[rustfmt::skip]
export!("Ct maxdensity; result order and units as in the Rust core.", rm_teos10_ct_maxdensity, rm_teos10_ct_maxdensity_f32, ricemath_teos10::ct_props::ct_maxdensity, sa, p);
#[rustfmt::skip]
export!("T freezing dsa; result order and units as in the Rust core.", rm_teos10_t_freezing_dsa, rm_teos10_t_freezing_dsa_f32, ricemath_teos10::freezing::t_freezing_dsa, sa, p);
#[rustfmt::skip]
export!("T freezing dp; result order and units as in the Rust core.", rm_teos10_t_freezing_dp, rm_teos10_t_freezing_dp_f32, ricemath_teos10::freezing::t_freezing_dp, sa, p);
#[rustfmt::skip]
export!("Latentheat melting; result order and units as in the Rust core.", rm_teos10_latentheat_melting, rm_teos10_latentheat_melting_f32, ricemath_teos10::freezing::latentheat_melting, sa, p);
#[rustfmt::skip]
export!("Sa freezing from t; result order and units as in the Rust core.", rm_teos10_sa_freezing_from_t, rm_teos10_sa_freezing_from_t_f32, ricemath_teos10::freezing::sa_freezing_from_t, t, p);
#[rustfmt::skip]
export!("Melting ice sa ct ratio; result order and units as in the Rust core.", rm_teos10_melting_ice_sa_ct_ratio, rm_teos10_melting_ice_sa_ct_ratio_f32, ricemath_teos10::freezing::melting_ice_sa_ct_ratio, sa, ct, p, t_ih);
#[rustfmt::skip]
export!("Melting ice equilibrium sa ct ratio; result order and units as in the Rust core.", rm_teos10_melting_ice_equilibrium_sa_ct_ratio, rm_teos10_melting_ice_equilibrium_sa_ct_ratio_f32, ricemath_teos10::freezing::melting_ice_equilibrium_sa_ct_ratio, sa, p);
#[rustfmt::skip]
export_array!("Melting ice into seawater; result order and units as in the Rust core.", rm_teos10_melting_ice_into_seawater, rm_teos10_melting_ice_into_seawater_f32, ricemath_teos10::freezing::melting_ice_into_seawater, 2, sa, ct, p, w_ih, t_ih);
#[rustfmt::skip]
export_array!("Ct freezing first derivatives; result order and units as in the Rust core.", rm_teos10_ct_freezing_first_derivatives, rm_teos10_ct_freezing_first_derivatives_f32, ricemath_teos10::freezing::ct_freezing_first_derivatives, 2, sa, p);
#[rustfmt::skip]
export!("Sa freezing from ct; result order and units as in the Rust core.", rm_teos10_sa_freezing_from_ct, rm_teos10_sa_freezing_from_ct_f32, ricemath_teos10::freezing::sa_freezing_from_ct, ct, p);
#[rustfmt::skip]
export_array!("Frazil ratios [dSA/dCT, dSA/dP, dCT/dP]; P in Pa.", rm_teos10_frazil_ratios_adiabatic, rm_teos10_frazil_ratios_adiabatic_f32, ricemath_teos10::frazil::frazil_ratios_adiabatic, 3, sa, p, w_ih);
#[rustfmt::skip]
export_array!("Frazil properties [SA, CT, `w_ih`] from bulk SA and bulk enthalpy.", rm_teos10_frazil_properties, rm_teos10_frazil_properties_f32, ricemath_teos10::frazil::frazil_properties, 3, sa_bulk, h_bulk, p);
#[rustfmt::skip]
export_array!("Frazil properties [SA, CT, `w_ih`] from bulk SA and bulk potential enthalpy.", rm_teos10_frazil_properties_potential, rm_teos10_frazil_properties_potential_f32, ricemath_teos10::frazil::frazil_properties_potential, 3, sa_bulk, h_pot_bulk, p);
#[rustfmt::skip]
export!("Pressure freezing ct; result order and units as in the Rust core.", rm_teos10_pressure_freezing_ct, rm_teos10_pressure_freezing_ct_f32, ricemath_teos10::freezing::pressure_freezing_ct, sa, ct);
#[rustfmt::skip]
export!("Pot enthalpy ice freezing; result order and units as in the Rust core.", rm_teos10_pot_enthalpy_ice_freezing, rm_teos10_pot_enthalpy_ice_freezing_f32, ricemath_teos10::freezing::pot_enthalpy_ice_freezing, sa, p);
#[rustfmt::skip]
export!("Turner angle; result order and units as in the Rust core.", rm_teos10_turner_angle, rm_teos10_turner_angle_f32, ricemath_teos10::stability::turner_angle, sa1, ct1, p1, sa2, ct2, p2);
#[rustfmt::skip]
export!("Stability ratio; result order and units as in the Rust core.", rm_teos10_stability_ratio, rm_teos10_stability_ratio_f32, ricemath_teos10::stability::stability_ratio, sa1, ct1, p1, sa2, ct2, p2);
#[rustfmt::skip]
export_profile!("Turner angle (degrees), stability ratio and midpoint pressure (dbar).", rm_teos10_turner_profile, rm_teos10_turner_profile_f32, ricemath_teos10::stability::turner_profile, [], [tu, rsubrho, p_mid]);
#[rustfmt::skip]
export!("Grav; result order and units as in the Rust core.", rm_teos10_grav, rm_teos10_grav_f32, ricemath_teos10::stability::grav, lat, z);

#[rustfmt::skip]
export!("Ice specific entropy in J/(kg K).", rm_teos10_entropy_ice, rm_teos10_entropy_ice_f32, ricemath_teos10::ice::entropy_ice, t, p);
#[rustfmt::skip]
export!("Ice specific enthalpy in J/kg.", rm_teos10_enthalpy_ice, rm_teos10_enthalpy_ice_f32, ricemath_teos10::ice::enthalpy_ice, t, p);
#[rustfmt::skip]
export!("Ice specific internal energy in J/kg.", rm_teos10_internal_energy_ice, rm_teos10_internal_energy_ice_f32, ricemath_teos10::ice::internal_energy_ice, t, p);
#[rustfmt::skip]
export!("Ice isobaric heat capacity in J/(kg K).", rm_teos10_cp_ice, rm_teos10_cp_ice_f32, ricemath_teos10::ice::cp_ice, t, p);
#[rustfmt::skip]
export!("Ice specific volume in m^3/kg.", rm_teos10_specvol_ice, rm_teos10_specvol_ice_f32, ricemath_teos10::ice::specvol_ice, t, p);
#[rustfmt::skip]
export!("Ice thermal expansion with respect to temperature in 1/K.", rm_teos10_alpha_wrt_t_ice, rm_teos10_alpha_wrt_t_ice_f32, ricemath_teos10::ice::alpha_wrt_t_ice, t, p);
#[rustfmt::skip]
export!("Ice isothermal compressibility in 1/Pa.", rm_teos10_kappa_t_ice, rm_teos10_kappa_t_ice_f32, ricemath_teos10::ice::kappa_t_ice, t, p);
#[rustfmt::skip]
export!("Ice potential temperature in degrees C at zero sea pressure.", rm_teos10_pt0_from_t_ice, rm_teos10_pt0_from_t_ice_f32, ricemath_teos10::ice::pt0_from_t_ice, t, p);
#[rustfmt::skip]
export!("Ice isentropic compressibility in 1/Pa.", rm_teos10_kappa_ice, rm_teos10_kappa_ice_f32, ricemath_teos10::ice::kappa_ice, t, p);
#[rustfmt::skip]
export!("Ice sound speed in m/s.", rm_teos10_sound_speed_ice, rm_teos10_sound_speed_ice_f32, ricemath_teos10::ice::sound_speed_ice, t, p);
#[rustfmt::skip]
export!("Ice adiabatic lapse rate in K/Pa.", rm_teos10_adiabatic_lapse_rate_ice, rm_teos10_adiabatic_lapse_rate_ice_f32, ricemath_teos10::ice::adiabatic_lapse_rate_ice, t, p);
#[rustfmt::skip]
export!("Ice pressure coefficient in Pa/K.", rm_teos10_pressure_coefficient_ice, rm_teos10_pressure_coefficient_ice_f32, ricemath_teos10::ice::pressure_coefficient_ice, t, p);
#[rustfmt::skip]
export!("Ice specific Helmholtz energy in J/kg.", rm_teos10_helmholtz_energy_ice, rm_teos10_helmholtz_energy_ice_f32, ricemath_teos10::ice::helmholtz_energy_ice, t, p);
#[rustfmt::skip]
export!("Ice chemical potential of water in J/kg.", rm_teos10_chem_potential_water_ice, rm_teos10_chem_potential_water_ice_f32, ricemath_teos10::ice::chem_potential_water_ice, t, p);
#[rustfmt::skip]
export!("Ice potential temperature in degrees C at a reference pressure in dbar.", rm_teos10_pt_from_t_ice, rm_teos10_pt_from_t_ice_f32, ricemath_teos10::ice::pt_from_t_ice, t, p, p_ref);
#[rustfmt::skip]
export!("Ice in-situ temperature in degrees C from potential temperature at zero sea pressure.", rm_teos10_t_from_pt0_ice, rm_teos10_t_from_pt0_ice_f32, ricemath_teos10::ice::t_from_pt0_ice, pt0, p);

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
        RM_TEOS10_INVALID_STD_DEV => c"invalid_std_dev",
        RM_TEOS10_STD_DEV_UNAVAILABLE => c"std_dev_unavailable",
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

#[rustfmt::skip]
export!("In-situ freezing temperature with air saturation; approximation in degrees C.", rm_teos10_t_freezing_air, rm_teos10_t_freezing_air_f32, ricemath_teos10::freezing_air::t_freezing_air, sa, p, saturation_fraction);
#[rustfmt::skip]
export!("Conservative freezing temperature with air saturation; approximation in degrees C.", rm_teos10_ct_freezing_air, rm_teos10_ct_freezing_air_f32, ricemath_teos10::freezing_air::ct_freezing_air, sa, p, saturation_fraction);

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

    macro_rules! ice_export_tests {
        ($module:ident, $ty:ty, $($name:ident, $ffi:ident;)+) => {
            mod $module {
                use super::*;
                $(
                    #[test]
                    fn $name() {
                        // Given Rust test states, C calls preserve the core result bits.
                        for (t, p) in [(-40.0, 0.0), (-10.0, 5000.0), (0.0, 10000.0)] {
                            check!($ty, $ffi, ricemath_teos10::ice::$name, t, p);
                        }
                        let marker: $ty = 123.0;
                        let mut out = marker;
                        // Given invalid inputs, errors preserve output and identify the field.
                        for (t, p, expected, field) in [
                            (<$ty>::NAN, -1.0, 257, "t"),
                            (-10.0, -1.0, 513, "p"),
                        ] {
                            let mut d = dirty();
                            // SAFETY: output and detail are aligned, writable and disjoint.
                            let code = unsafe { $ffi(t, p, &raw mut out, &raw mut d) };
                            assert_eq!(code, expected);
                            assert_eq!(d.code, expected);
                            assert_eq!(text(&d.field), field);
                            assert_eq!(out.to_bits(), marker.to_bits());
                        }
                        let mut d = dirty();
                        // Given null output and invalid inputs, pointer validation runs first.
                        // SAFETY: null output is rejected; detail is writable and disjoint.
                        let code = unsafe {
                            $ffi(<$ty>::NAN, -1.0, core::ptr::null_mut(), &raw mut d)
                        };
                        assert_eq!(code, 772);
                        assert_eq!(d.code, 772);
                        assert_eq!(text(&d.field), "out");
                    }
                )+
            }
        };
    }
    ice_export_tests! { ice_exports_f64, f64,
        kappa_ice, rm_teos10_kappa_ice;
        sound_speed_ice, rm_teos10_sound_speed_ice;
        adiabatic_lapse_rate_ice, rm_teos10_adiabatic_lapse_rate_ice;
        pressure_coefficient_ice, rm_teos10_pressure_coefficient_ice;
        helmholtz_energy_ice, rm_teos10_helmholtz_energy_ice;
        chem_potential_water_ice, rm_teos10_chem_potential_water_ice;
        entropy_ice, rm_teos10_entropy_ice;
        enthalpy_ice, rm_teos10_enthalpy_ice;
        internal_energy_ice, rm_teos10_internal_energy_ice;
        cp_ice, rm_teos10_cp_ice;
        specvol_ice, rm_teos10_specvol_ice;
        alpha_wrt_t_ice, rm_teos10_alpha_wrt_t_ice;
        kappa_t_ice, rm_teos10_kappa_t_ice;
        pt0_from_t_ice, rm_teos10_pt0_from_t_ice;
    }
    ice_export_tests! { ice_exports_f32, f32,
        kappa_ice, rm_teos10_kappa_ice_f32;
        sound_speed_ice, rm_teos10_sound_speed_ice_f32;
        adiabatic_lapse_rate_ice, rm_teos10_adiabatic_lapse_rate_ice_f32;
        pressure_coefficient_ice, rm_teos10_pressure_coefficient_ice_f32;
        helmholtz_energy_ice, rm_teos10_helmholtz_energy_ice_f32;
        chem_potential_water_ice, rm_teos10_chem_potential_water_ice_f32;
        entropy_ice, rm_teos10_entropy_ice_f32;
        enthalpy_ice, rm_teos10_enthalpy_ice_f32;
        internal_energy_ice, rm_teos10_internal_energy_ice_f32;
        cp_ice, rm_teos10_cp_ice_f32;
        specvol_ice, rm_teos10_specvol_ice_f32;
        alpha_wrt_t_ice, rm_teos10_alpha_wrt_t_ice_f32;
        kappa_t_ice, rm_teos10_kappa_t_ice_f32;
        pt0_from_t_ice, rm_teos10_pt0_from_t_ice_f32;
    }

    macro_rules! ice_temperature_tests {
        ($module:ident, $ty:ty, $pt:ident, $t:ident) => {
            mod $module {
                use super::*;
                #[test]
                fn core_bits_and_errors() {
                    for (t, p) in [(-40.0, 0.0), (-10.0, 5000.0), (0.0, 10000.0)] {
                        check!($ty, $pt, ricemath_teos10::ice::pt_from_t_ice, t, p, 2000.0);
                        check!($ty, $t, ricemath_teos10::ice::t_from_pt0_ice, t, p);
                    }
                    let marker: $ty = 123.0;
                    let mut out = marker;
                    let mut d = dirty();
                    for (t, p, pr, expected, field) in [
                        (<$ty>::NAN, -1.0, -1.0, 257, "t"),
                        (-10.0, -1.0, -1.0, 513, "p"),
                        (-10.0, 1000.0, -1.0, 769, "p_ref"),
                    ] {
                        // SAFETY: output and detail are aligned, writable and disjoint.
                        let code = unsafe { $pt(t, p, pr, &raw mut out, &raw mut d) };
                        assert_eq!(code, expected);
                        assert_eq!(d.code, expected);
                        assert_eq!(text(&d.field), field);
                        assert_eq!(out.to_bits(), marker.to_bits());
                    }
                    for (pt0, p, expected, field) in
                        [(<$ty>::NAN, -1.0, 1, "t"), (-10.0, -1.0, 513, "p")]
                    {
                        // SAFETY: output and detail are aligned, writable and disjoint.
                        let code = unsafe { $t(pt0, p, &raw mut out, &raw mut d) };
                        assert_eq!(code, expected);
                        assert_eq!(d.code, expected);
                        assert_eq!(text(&d.field), field);
                        assert_eq!(out.to_bits(), marker.to_bits());
                    }
                    let code =
                        // SAFETY: null output is rejected; detail is writable.
                        unsafe { $pt(<$ty>::NAN, -1.0, -1.0, core::ptr::null_mut(), &raw mut d) };
                    assert_eq!(code, 1028);
                    assert_eq!(d.code, code);
                    assert_eq!(text(&d.field), "out");
                    // SAFETY: null output is rejected; detail is writable.
                    let code = unsafe { $t(<$ty>::NAN, -1.0, core::ptr::null_mut(), &raw mut d) };
                    assert_eq!(code, 772);
                    assert_eq!(d.code, code);
                    assert_eq!(text(&d.field), "out");
                }
            }
        };
    }
    ice_temperature_tests!(
        ice_temperature_f64,
        f64,
        rm_teos10_pt_from_t_ice,
        rm_teos10_t_from_pt0_ice
    );
    ice_temperature_tests!(
        ice_temperature_f32,
        f32,
        rm_teos10_pt_from_t_ice_f32,
        rm_teos10_t_from_pt0_ice_f32
    );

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

    macro_rules! detail_failure {
        ($code:expr, $field:expr, $reason:expr, $ffi:ident, $($arg:expr),+) => {{
            let mut d = dirty();
            for detail in [core::ptr::null_mut(), &raw mut d] {
                // SAFETY: test buffers are valid and disjoint; null pointers are accepted.
                let code = unsafe { $ffi($($arg),+, detail) };
                assert_eq!(code, $code);
            }
            assert_eq!(d.code, $code);
            assert_eq!(text(&d.field), $field);
            assert_eq!(text(&d.reason), $reason);
            assert_zero_numbers(&d);
        }};
    }
    #[rustfmt::skip]
    macro_rules! remaining_tests {
        ($module:ident, $ty:ty, $pot_enthalpy_from_pt:ident, $ct_from_pt:ident, $pt_from_ct:ident, $ct_from_t:ident, $t_from_ct:ident, $rho:ident, $specvol:ident, $alpha:ident, $beta:ident, $sound_speed:ident, $sigma0:ident, $entropy_t:ident, $enthalpy_t:ident, $internal_energy_t:ident, $cp_t:ident, $chem_potential_water_t:ident, $chem_potential_relative_t:ident, $dilution_coefficient_t:ident, $t_freezing:ident, $ct_freezing:ident, $rho_ice:ident, $n_squared:ident, $gibbs_ice:ident, $n_squared_profile:ident) => {
            mod $module {
                use super::*;
                #[test]
                fn core_bits() {
                    for (sa, t, p) in [(35.165_04, 10.0, 1000.0), (5.0, -1.0, 0.0)] {
                        check!($ty, $ct_from_t, ricemath_teos10::conservative::ct_from_t, sa, t, p);
                        check!($ty, $t_from_ct, ricemath_teos10::conservative::t_from_ct, sa, t, p);
                        check!($ty, $rho, ricemath_teos10::ct_props::rho, sa, t, p);
                        check!($ty, $specvol, ricemath_teos10::ct_props::specvol, sa, t, p);
                        check!($ty, $alpha, ricemath_teos10::ct_props::alpha, sa, t, p);
                        check!($ty, $beta, ricemath_teos10::ct_props::beta, sa, t, p);
                        check!($ty, $sound_speed, ricemath_teos10::ct_props::sound_speed, sa, t, p);
                        check!($ty, $entropy_t, ricemath_teos10::energy::entropy_t, sa, t, p);
                        check!($ty, $enthalpy_t, ricemath_teos10::energy::enthalpy_t, sa, t, p);
                        check!($ty, $internal_energy_t, ricemath_teos10::energy::internal_energy_t, sa, t, p);
                        check!($ty, $cp_t, ricemath_teos10::energy::cp_t, sa, t, p);
                        check!($ty, $chem_potential_water_t, ricemath_teos10::chemical::chem_potential_water_t, sa, t, p);
                        check!($ty, $chem_potential_relative_t, ricemath_teos10::chemical::chem_potential_relative_t, sa, t, p);
                        check!($ty, $dilution_coefficient_t, ricemath_teos10::chemical::dilution_coefficient_t, sa, t, p);
                    }
                    check!($ty, $pot_enthalpy_from_pt, ricemath_teos10::conservative::pot_enthalpy_from_pt, 35.165_04, 10.0);
                    check!($ty, $ct_from_pt, ricemath_teos10::conservative::ct_from_pt, 35.165_04, 10.0);
                    check!($ty, $pt_from_ct, ricemath_teos10::conservative::pt_from_ct, 35.165_04, 10.0);
                    check!($ty, $sigma0, ricemath_teos10::ct_props::sigma0, 35.165_04, 10.0);
                    check!($ty, $t_freezing, ricemath_teos10::freezing::t_freezing, 35.165_04, 1000.0);
                    check!($ty, $ct_freezing, ricemath_teos10::freezing::ct_freezing, 35.165_04, 1000.0);
                    check!($ty, $rho_ice, ricemath_teos10::ice::rho_ice, -5.0, 1000.0);
                    check!($ty, $n_squared, ricemath_teos10::stability::n_squared, 35.0, 10.0, 0.0, 35.0, 5.0, 1000.0, 9.81);
                    for (nt, np) in [(0, 0), (1, 0), (0, 1), (2, 0), (1, 1), (0, 2)] {
                        check!($ty, $gibbs_ice, ricemath_teos10::ice::gibbs_ice, nt, np, -5.0, 1000.0);
                    }
                }
                #[test]
                fn profile_bits() {
                    let sa: [$ty; 5] = [35.0, 35.1, 35.2, 35.3, 35.4];
                    let ct = [10.0, 8.0, 6.0, 4.0, 2.0];
                    let p = [0.0, 500.0, 1000.0, 1500.0, 2000.0];
                    let (mut n2, mut mid, mut expected, mut expected_mid) = ([0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4]);
                    ricemath_teos10::stability::n_squared_profile(&sa, &ct, &p, 9.81, &mut expected, &mut expected_mid).unwrap();
                    let mut d = dirty();
                    // SAFETY: inputs and outputs have the required lengths and are disjoint.
                    let code = unsafe { $n_squared_profile(sa.as_ptr(), ct.as_ptr(), p.as_ptr(), 5, 9.81, n2.as_mut_ptr(), mid.as_mut_ptr(), &raw mut d) };
                    assert_eq!(code, 0);
                    assert_eq!(d, ZERO_DETAIL);
                    for (((actual, want), midpoint), want_midpoint) in n2.iter().zip(expected).zip(mid).zip(expected_mid) {
                        assert_eq!(actual.to_bits(), want.to_bits());
                        assert_eq!(midpoint.to_bits(), want_midpoint.to_bits());
                    }
                    for (((sal, temp), pres), (actual, midpoint)) in sa.windows(2).zip(ct.windows(2)).zip(p.windows(2)).zip(n2.iter().zip(mid)) {
                        let ([s1, s2], [t1, t2], [p1, p2]) = (sal, temp, pres) else { continue; };
                        let mut pair: $ty = 0.0;
                        // SAFETY: pair is valid for one output and null detail is accepted.
                        let code = unsafe { $n_squared(*s1, *t1, *p1, *s2, *t2, *p2, 9.81, &raw mut pair, core::ptr::null_mut()) };
                        assert_eq!(code, 0);
                        assert_eq!(actual.to_bits(), pair.to_bits());
                        assert_eq!(midpoint.to_bits(), ((*p1 + *p2) / 2.0).to_bits());
                    }
                }
                #[test]
                fn errors_and_details() {
                    let mut out: $ty = 123.0;
                    let marker = out;
                    detail_failure!(1537, "p2", "must be greater than p1", $n_squared, 35.0, 10.0, 1000.0, 35.0, 5.0, 1000.0, 9.81, &raw mut out);
                    failed!(out, marker, 1537, $n_squared, 35.0, 10.0, 1000.0, 35.0, 5.0, 0.0, 9.81);
                    failed!(out, marker, 1, $gibbs_ice, 2, 1, -5.0, 1000.0);
                    failed!(out, marker, 769, $rho, 35.0, 10.0, -1.0);
                    let sa: [$ty; 5] = [35.0; 5];
                    let ct = [10.0, 8.0, <$ty>::NAN, 4.0, 2.0];
                    let p = [0.0, 500.0, 1000.0, 1500.0, 2000.0];
                    let (mut n2, mut mid) = ([marker; 4], [marker; 4]);
                    detail_failure!(257, "sa", "must contain at least two bottles", $n_squared_profile, sa.as_ptr(), ct.as_ptr(), p.as_ptr(), 1, 9.81, n2.as_mut_ptr(), mid.as_mut_ptr());
                    detail_failure!(257, "sa", "must contain at least two bottles", $n_squared_profile, sa.as_ptr(), ct.as_ptr(), p.as_ptr(), 0, 9.81, n2.as_mut_ptr(), mid.as_mut_ptr());
                    detail_failure!(1, "grav", "must be finite and greater than 0", $n_squared_profile, sa.as_ptr(), ct.as_ptr(), p.as_ptr(), 5, 0.0, n2.as_mut_ptr(), mid.as_mut_ptr());
                    assert!(n2.iter().chain(&mid).all(|v| v.to_bits() == marker.to_bits()));
                    detail_failure!(1540, "n2", "the pointer is null", $n_squared_profile, sa.as_ptr(), ct.as_ptr(), p.as_ptr(), 5, 9.81, core::ptr::null_mut(), mid.as_mut_ptr());
                    detail_failure!(260, "sa", "the pointer is null", $n_squared_profile, core::ptr::null(), ct.as_ptr(), p.as_ptr(), 0, 9.81, n2.as_mut_ptr(), mid.as_mut_ptr());
                    assert!(n2.iter().chain(&mid).all(|v| v.to_bits() == marker.to_bits()));
                    detail_failure!(1, "ct2", "must be finite", $n_squared_profile, sa.as_ptr(), ct.as_ptr(), p.as_ptr(), 5, 9.81, n2.as_mut_ptr(), mid.as_mut_ptr());
                    let expected = ricemath_teos10::stability::n_squared::<$ty>(35.0, 10.0, 0.0, 35.0, 8.0, 500.0, 9.81).unwrap();
                    assert_eq!(n2.first().unwrap().to_bits(), expected.to_bits());
                    let midpoint: $ty = 250.0;
                    assert_eq!(mid.first().unwrap().to_bits(), midpoint.to_bits());
                    assert!(n2.iter().skip(1).chain(mid.iter().skip(1)).all(|v| v.to_bits() == marker.to_bits()));
                }
                #[test]
                fn profile_pointer_checks() {
                    let input: [$ty; 5] = [35.0; 5];
                    let marker: $ty = 123.0;
                    let (mut n2, mut mid) = ([marker; 4], [marker; 4]);
                    for n in [0, 1, 5] {
                        for (position, code, field) in [(0, 260, "sa"), (1, 516, "ct"), (2, 772, "p"), (5, 1540, "n2"), (6, 1796, "p_mid")] {
                            let sa = if position == 0 { core::ptr::null() } else { input.as_ptr() };
                            let ct = if position == 1 { core::ptr::null() } else { input.as_ptr() };
                            let p = if position == 2 { core::ptr::null() } else { input.as_ptr() };
                            let out = if position == 5 { core::ptr::null_mut() } else { n2.as_mut_ptr() };
                            let midpoint = if position == 6 { core::ptr::null_mut() } else { mid.as_mut_ptr() };
                            detail_failure!(code, field, "the pointer is null", $n_squared_profile, sa, ct, p, n, 9.81, out, midpoint);
                            assert!(n2.iter().chain(&mid).all(|v| v.to_bits() == marker.to_bits()));
                        }
                    }
                }
                #[test]
                fn null_outputs() {
                    // SAFETY: null outputs and detail are explicitly accepted.
                    let code = unsafe { $ct_from_pt(35.0, 10.0, core::ptr::null_mut(), core::ptr::null_mut()) };
                    assert_eq!(code, 772);
                    // SAFETY: null outputs and detail are explicitly accepted.
                    let code = unsafe { $rho(35.0, 10.0, 1000.0, core::ptr::null_mut(), core::ptr::null_mut()) };
                    assert_eq!(code, 1028);
                    // SAFETY: null outputs and detail are explicitly accepted.
                    let code = unsafe { $gibbs_ice(0, 0, -5.0, 1000.0, core::ptr::null_mut(), core::ptr::null_mut()) };
                    assert_eq!(code, 1284);
                    // SAFETY: null outputs and detail are explicitly accepted.
                    let code = unsafe { $n_squared(35.0, 10.0, 0.0, 35.0, 5.0, 1000.0, 9.81, core::ptr::null_mut(), core::ptr::null_mut()) };
                    assert_eq!(code, 2052);
                }
            }
        };
    }
    #[rustfmt::skip]
    remaining_tests!(remaining_f64, f64, rm_teos10_pot_enthalpy_from_pt, rm_teos10_ct_from_pt, rm_teos10_pt_from_ct, rm_teos10_ct_from_t, rm_teos10_t_from_ct, rm_teos10_rho, rm_teos10_specvol, rm_teos10_alpha, rm_teos10_beta, rm_teos10_sound_speed, rm_teos10_sigma0, rm_teos10_entropy_t, rm_teos10_enthalpy_t, rm_teos10_internal_energy_t, rm_teos10_cp_t, rm_teos10_chem_potential_water_t, rm_teos10_chem_potential_relative_t, rm_teos10_dilution_coefficient_t, rm_teos10_t_freezing, rm_teos10_ct_freezing, rm_teos10_rho_ice, rm_teos10_n_squared, rm_teos10_gibbs_ice, rm_teos10_n_squared_profile);
    #[rustfmt::skip]
    remaining_tests!(remaining_f32, f32, rm_teos10_pot_enthalpy_from_pt_f32, rm_teos10_ct_from_pt_f32, rm_teos10_pt_from_ct_f32, rm_teos10_ct_from_t_f32, rm_teos10_t_from_ct_f32, rm_teos10_rho_f32, rm_teos10_specvol_f32, rm_teos10_alpha_f32, rm_teos10_beta_f32, rm_teos10_sound_speed_f32, rm_teos10_sigma0_f32, rm_teos10_entropy_t_f32, rm_teos10_enthalpy_t_f32, rm_teos10_internal_energy_t_f32, rm_teos10_cp_t_f32, rm_teos10_chem_potential_water_t_f32, rm_teos10_chem_potential_relative_t_f32, rm_teos10_dilution_coefficient_t_f32, rm_teos10_t_freezing_f32, rm_teos10_ct_freezing_f32, rm_teos10_rho_ice_f32, rm_teos10_n_squared_f32, rm_teos10_gibbs_ice_f32, rm_teos10_n_squared_profile_f32);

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
            (7, c"invalid_std_dev"),
            (8, c"std_dev_unavailable"),
            (9, c"unknown"),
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
