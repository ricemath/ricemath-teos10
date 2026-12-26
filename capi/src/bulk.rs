//! The bulk call of the C library: one function over columns, by function id.
//!
//! The call checks everything before it writes a value or a status. A bad row has a NaN
//! result and a status that is not 0 in `status`; the call itself still returns 0.

use core::ffi::{CStr, c_char};
use ricemath_teos10::bulk::{self, BulkError};

/// The function id is not in the table.
pub const RM_TEOS10_BULK_UNKNOWN_FUNCTION: i32 = 7;
/// The number of input columns is not the number of inputs of the function.
pub const RM_TEOS10_BULK_INPUT_COUNT: i32 = 8;
/// The number of output columns is not the number of results of the function.
pub const RM_TEOS10_BULK_OUTPUT_COUNT: i32 = 9;
/// The size field of a statistics structure is too small or unknown.
pub const RM_TEOS10_BULK_STATS_SIZE: i32 = 10;
/// Two statistics structures do not have the same limits, histogram or groups.
pub const RM_TEOS10_BULK_STATS_MISMATCH: i32 = 11;
/// The histogram edges or the group numbers of a statistics structure are bad.
pub const RM_TEOS10_BULK_STATS_BAD: i32 = 12;

/// The most input columns of a function of the table.
const MAX_INPUTS: usize = 7;

/// Returns the id of the function with this name, or -1 when the name is not in the table.
///
/// # Safety
/// `name` is null or points to a NUL-terminated string that stays valid for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_teos10_bulk_function_id(name: *const c_char) -> i64 {
    if name.is_null() {
        return -1;
    }
    // SAFETY: `name` is non-null and NUL-terminated by the contract.
    let text = unsafe { CStr::from_ptr(name) };
    text.to_str()
        .ok()
        .and_then(bulk::function_id)
        .map_or(-1, i64::from)
}

/// Returns the number of input columns of function `function`, or -1 when the id is unknown.
#[unsafe(no_mangle)]
pub extern "C" fn rm_teos10_bulk_input_count(function: u32) -> i32 {
    bulk::function_info(function)
        .and_then(|info| i32::try_from(info.inputs.len()).ok())
        .unwrap_or(-1)
}

/// Returns the number of result columns of function `function`, or -1 when the id is unknown.
#[unsafe(no_mangle)]
pub extern "C" fn rm_teos10_bulk_output_count(function: u32) -> i32 {
    bulk::function_info(function)
        .and_then(|info| i32::try_from(info.outputs.len()).ok())
        .unwrap_or(-1)
}

/// Returns the code of a call error.
fn code_of(e: BulkError) -> i32 {
    match e {
        BulkError::UnknownFunction => RM_TEOS10_BULK_UNKNOWN_FUNCTION,
        BulkError::InputCount { .. } => RM_TEOS10_BULK_INPUT_COUNT,
        BulkError::OutputCount { .. } => RM_TEOS10_BULK_OUTPUT_COUNT,
        _ => crate::RM_TEOS10_UNKNOWN_ERROR,
    }
}

/// Runs function `function` for `rows` rows in `f64`.
///
/// `inputs` holds `n_inputs` pointers, each to `rows` values; `outputs` holds `n_outputs`
/// pointers, each to room for `rows` values; `status` has room for `rows` codes. Row `i` has
/// the bits of the plain function. The return value is 0, or the code of an error of the call
/// (4 for a null pointer, 7, 8 or 9): then nothing is written.
///
/// # Safety
/// Each pointer is valid for its count, aligned, and no output overlaps another argument. A
/// pointer may be null only when `rows` is 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_teos10_bulk_call(
    function: u32,
    rows: usize,
    inputs: *const *const f64,
    n_inputs: usize,
    outputs: *const *mut f64,
    n_outputs: usize,
    status: *mut i32,
) -> i32 {
    let Some(info) = bulk::function_info(function) else {
        return RM_TEOS10_BULK_UNKNOWN_FUNCTION;
    };
    if n_inputs != info.inputs.len() || n_inputs > MAX_INPUTS {
        return RM_TEOS10_BULK_INPUT_COUNT;
    }
    if n_outputs != info.outputs.len() || n_outputs != 1 {
        return RM_TEOS10_BULK_OUTPUT_COUNT;
    }
    if rows == 0 {
        return crate::RM_TEOS10_OK;
    }
    if inputs.is_null() || outputs.is_null() || status.is_null() {
        return crate::RM_TEOS10_NULL_POINTER;
    }
    let mut columns: [&[f64]; MAX_INPUTS] = [&[]; MAX_INPUTS];
    for (k, slot) in columns.iter_mut().take(n_inputs).enumerate() {
        let at = inputs.wrapping_add(k);
        // SAFETY: `inputs` holds `n_inputs` pointers by the contract and `k < n_inputs`.
        let p = unsafe { at.read() };
        if p.is_null() {
            return crate::RM_TEOS10_NULL_POINTER;
        }
        // SAFETY: `p` is non-null and valid for `rows` values by the contract.
        *slot = unsafe { core::slice::from_raw_parts(p, rows) };
    }
    // SAFETY: `outputs` holds `n_outputs` (here 1) pointers by the contract.
    let out = unsafe { outputs.read() };
    if out.is_null() {
        return crate::RM_TEOS10_NULL_POINTER;
    }
    // SAFETY: `out` is non-null and valid for `rows` writes by the contract.
    let out = unsafe { core::slice::from_raw_parts_mut(out, rows) };
    // SAFETY: `status` is non-null and valid for `rows` writes by the contract.
    let status = unsafe { core::slice::from_raw_parts_mut(status, rows) };
    let Some(cols) = columns.get(..n_inputs) else {
        return RM_TEOS10_BULK_INPUT_COUNT;
    };
    match bulk::call_batch(function, cols, &mut [out], status) {
        Ok(()) => crate::RM_TEOS10_OK,
        Err(e) => code_of(e),
    }
}
