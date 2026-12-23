//! The `_propagate` exports of the optional uncertainty interface.
//!
//! Each export reads `N` values and `N` standard deviations, an optional row-major `N * N`
//! correlation matrix, and writes `M` outputs: value, standard deviation, note and an optional
//! output-major gradient (`M * N`). Nothing is written unless the whole call succeeds.

use crate::uncertain::{RM_TEOS10_INVALID_STD_DEV, RM_TEOS10_STD_DEV_UNAVAILABLE};
use crate::{
    Fault, RM_TEOS10_INVALID_INPUT, RM_TEOS10_NULL_POINTER, RM_TEOS10_PANIC,
    RM_TEOS10_UNKNOWN_ERROR, RmTeos10ErrorDetail, fault_of, finish, input_position,
};
use core::array::from_fn;
use ricemath_teos10::Float;
use ricemath_teos10::uncertain::{Propagated, UncertainError, WarningKind};

type Field<T, const N: usize> = Result<Propagated<T, N>, UncertainError>;

const NEAR_LIMIT: i32 = 1;
const UNAVAILABLE: i32 = 2;

/// The raw pointers of one call.
pub struct Pointers<T> {
    pub value: *const T,
    pub std_dev: *const T,
    pub corr: *const T,
    pub out_value: *mut T,
    pub out_std_dev: *mut T,
    pub out_note: *mut i32,
    pub out_grad: *mut T,
}

fn position(names: &[&str], name: &str) -> i32 {
    names
        .iter()
        .position(|n| *n == name)
        .map_or(0, input_position)
}

fn fault_of_uncertain(e: &UncertainError, names: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => Fault {
            code: RM_TEOS10_INVALID_STD_DEV.saturating_add(position(names, input)),
            field: "std_dev",
            reason: "std_dev is negative, infinite or NaN",
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: RM_TEOS10_INVALID_INPUT,
            field: "corr",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_TEOS10_STD_DEV_UNAVAILABLE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(plain) => fault_of(plain, names),
        _ => Fault {
            code: RM_TEOS10_UNKNOWN_ERROR,
            field: "",
            reason: "an unknown uncertainty error",
        },
    }
}

fn null_fault(index: usize, field: &'static str) -> Fault {
    Fault {
        code: RM_TEOS10_NULL_POINTER.saturating_add(input_position(index)),
        field,
        reason: "the pointer is null",
    }
}

fn guarded<R>(f: impl FnOnce() -> R) -> Result<R, Fault> {
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).map_err(|_| Fault {
            code: RM_TEOS10_PANIC,
            field: "",
            reason: "the library had an internal error",
        })
    }
    #[cfg(not(feature = "std"))]
    {
        let _ = RM_TEOS10_PANIC;
        Ok(f())
    }
}

/// One output after the call: value, deviation, note and gradient.
struct Slot<T, const N: usize> {
    value: T,
    std_dev: T,
    note: i32,
    grad: [T; N],
}

fn slot<T: Float, const N: usize>(field: &Field<T, N>, names: &[&str]) -> Slot<T, N> {
    let nan = T::from_f64(f64::NAN);
    match field {
        Ok(p) => Slot {
            value: p.output.value,
            std_dev: p.output.std_dev,
            note: p.output.warning.map_or(0, |w| match w.kind {
                WarningKind::NearLimit | _ => {
                    NEAR_LIMIT.saturating_add(position(names, w.input))
                }
            }),
            grad: p.gradient,
        },
        Err(_) => Slot {
            value: nan,
            std_dev: nan,
            note: UNAVAILABLE,
            grad: [nan; N],
        },
    }
}

/// Runs one call: checks the pointers, computes, then writes every output.
///
/// # Safety
/// Each non-null pointer is valid for `N`, `N * N`, `M` or `M * N` elements as documented in the
/// C header, and does not overlap another argument.
pub unsafe fn run<T: Float, const N: usize, const M: usize>(
    ptr: &Pointers<T>,
    detail: *mut RmTeos10ErrorDetail,
    names: &[&'static str; N],
    f: impl FnOnce([T; N], [T; N], Option<&[[T; N]; N]>) -> Result<[Field<T, N>; M], UncertainError>,
) -> i32 {
    // SAFETY: the caller upholds the pointer contract; `detail` is null or writable.
    unsafe { finish(run_inner(ptr, names, f), detail) }
}

unsafe fn run_inner<T: Float, const N: usize, const M: usize>(
    ptr: &Pointers<T>,
    names: &[&'static str; N],
    f: impl FnOnce([T; N], [T; N], Option<&[[T; N]; N]>) -> Result<[Field<T, N>; M], UncertainError>,
) -> Result<(), Fault> {
    if ptr.value.is_null() {
        return Err(null_fault(0, "value"));
    }
    if ptr.std_dev.is_null() {
        return Err(null_fault(1, "std_dev"));
    }
    if ptr.out_value.is_null() {
        return Err(null_fault(2, "out_value"));
    }
    if ptr.out_std_dev.is_null() {
        return Err(null_fault(3, "out_std_dev"));
    }
    if ptr.out_note.is_null() {
        return Err(null_fault(4, "out_note"));
    }
    // SAFETY: `value` and `std_dev` are non-null and hold `N` elements by the C contract.
    let value: [T; N] = from_fn(|i| unsafe { ptr.value.add(i).read() });
    // SAFETY: as above.
    let std_dev: [T; N] = from_fn(|i| unsafe { ptr.std_dev.add(i).read() });
    let corr: Option<[[T; N]; N]> = if ptr.corr.is_null() {
        None
    } else {
        // SAFETY: a non-null `corr` holds `N * N` elements in row-major order.
        Some(from_fn(|i| {
            from_fn(|j| unsafe { ptr.corr.add(i.saturating_mul(N).saturating_add(j)).read() })
        }))
    };
    let result = guarded(|| f(value, std_dev, corr.as_ref()))?;
    let fields = result.map_err(|e| fault_of_uncertain(&e, names))?;
    if let Some(Err(e)) = fields.iter().find(|x| x.is_ok()).map_or(fields.first(), |_| None) {
        return Err(fault_of_uncertain(e, names));
    }
    for (k, field) in fields.iter().enumerate() {
        let s = slot(field, names);
        // SAFETY: the output pointers hold `M` elements, `out_grad` holds `M * N` when non-null.
        unsafe {
            ptr.out_value.add(k).write(s.value);
            ptr.out_std_dev.add(k).write(s.std_dev);
            ptr.out_note.add(k).write(s.note);
            if !ptr.out_grad.is_null() {
                for (j, g) in s.grad.iter().enumerate() {
                    ptr.out_grad
                        .add(k.saturating_mul(N).saturating_add(j))
                        .write(*g);
                }
            }
        }
    }
    Ok(())
}

macro_rules! wrap {
    (1, $e:expr) => {
        $e.map(|p| [Ok(p)])
    };
    ($m:literal, $e:expr) => {
        $e
    };
}

macro_rules! propagate {
    ($name:ident, $name_f32:ident, $path:path, [$($order:ident),*], [$($arg:ident),+], $m:tt) => {
        propagate!(@one $name, $path, f64, [$($order),*], [$($arg),+], $m);
        propagate!(@one $name_f32, $path, f32, [$($order),*], [$($arg),+], $m);
    };
    (@one $name:ident, $path:path, $ty:ty, [$($order:ident),*], [$($arg:ident),+], $m:tt) => {
        /// Value, standard deviation, optional correlation and gradient of the plain function.
        ///
        /// # Safety
        /// Pointers are null (only `corr`, `out_grad` and `detail` may be) or valid for the sizes
        /// in the header, and do not overlap. The library does not check overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($order: u32,)*
            value: *const $ty,
            std_dev: *const $ty,
            corr: *const $ty,
            out_value: *mut $ty,
            out_std_dev: *mut $ty,
            out_note: *mut i32,
            out_grad: *mut $ty,
            detail: *mut RmTeos10ErrorDetail,
        ) -> i32 {
            let ptr = Pointers { value, std_dev, corr, out_value, out_std_dev, out_note, out_grad };
            // SAFETY: the pointer requirements are passed through to the caller.
            unsafe {
                run(&ptr, detail, &[$(stringify!($arg)),+], |v, u, r| {
                    wrap!($m, $path($($order,)* v, u, r))
                })
            }
        }
    };
}

include!("propagate_exports.rs");
