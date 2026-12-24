//! The `_u` and `_f32_u` exports of the optional uncertainty interface.
//!
//! Each export takes one measured number for each real input, in plain order, and gives one
//! measured output for each result. It runs the propagation call with independent inputs, so the
//! two forms share one implementation. Nothing is written unless the whole call succeeds.

use crate::propagate::{Pointers, null_fault, run, wrap};
use crate::{RmTeos10ErrorDetail, finish};

/// A measured input: value and standard deviation.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RmMeasured<T> {
    /// The value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
}

/// A measured output: value, standard deviation and note.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RmMeasuredOut<T> {
    /// The value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// The note: 0 for none, else kind + 256 * (input position + 1).
    pub note: i32,
}

macro_rules! measured {
    ($name:ident, $name_f32:ident, $path:path, [$($order:ident),*], [$($arg:ident),+], $m:tt) => {
        measured!(@one $name, $path, f64, [$($order),*], [$($arg),+], $m);
        measured!(@one $name_f32, $path, f32, [$($order),*], [$($arg),+], $m);
    };
    (@one $name:ident, $path:path, $ty:ty, [$($order:ident),*], [$($arg:ident),+], $m:tt) => {
        /// Value, standard deviation and note of the plain function, from measured inputs.
        ///
        /// # Safety
        /// `out` holds one element for each result; `detail` is null or writable. Neither
        /// overlaps another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($order: u32,)*
            $($arg: RmMeasured<$ty>,)+
            out: *mut RmMeasuredOut<$ty>,
            detail: *mut RmTeos10ErrorDetail,
        ) -> i32 {
            let value = [$($arg.value),+];
            let std_dev = [$($arg.std_dev),+];
            if out.is_null() {
                // SAFETY: `detail` is null or writable by the contract.
                return unsafe { finish(Err(null_fault(value.len(), "out")), detail) };
            }
            let mut ov: [$ty; $m] = [0.0; $m];
            let mut os: [$ty; $m] = [0.0; $m];
            let mut on = [0_i32; $m];
            let ptr = Pointers {
                value: value.as_ptr(),
                std_dev: std_dev.as_ptr(),
                corr: core::ptr::null(),
                out_value: ov.as_mut_ptr(),
                out_std_dev: os.as_mut_ptr(),
                out_note: on.as_mut_ptr(),
                out_grad: core::ptr::null_mut(),
            };
            // SAFETY: the pointers are to local arrays of the sizes the call needs.
            let status = unsafe {
                run(&ptr, detail, &[$(stringify!($arg)),+], |v, u, r| {
                    wrap!($m, $path($($order,)* v, u, r))
                })
            };
            if status == 0 {
                // SAFETY: `out` is non-null and holds `$m` elements by the contract.
                let dst = unsafe { core::slice::from_raw_parts_mut(out, $m) };
                for (k, d) in dst.iter_mut().enumerate() {
                    if let (Some(a), Some(b), Some(c)) = (ov.get(k), os.get(k), on.get(k)) {
                        *d = RmMeasuredOut { value: *a, std_dev: *b, note: *c };
                    }
                }
            }
            status
        }
    };
}

include!("measured_exports.rs");
