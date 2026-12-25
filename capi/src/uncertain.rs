//! Note text and error numbers of the optional uncertainty interface.

use core::ffi::{CStr, c_char};

/// A standard deviation is negative or NaN.
pub const RM_TEOS10_INVALID_STD_DEV: i32 = 7;
/// No standard deviation is available.
pub const RM_TEOS10_STD_DEV_UNAVAILABLE: i32 = 8;

const NEAR: [&CStr; 11] = [
    c"near_limit",
    c"near_limit: input 0",
    c"near_limit: input 1",
    c"near_limit: input 2",
    c"near_limit: input 3",
    c"near_limit: input 4",
    c"near_limit: input 5",
    c"near_limit: input 6",
    c"near_limit: input 7",
    c"near_limit: input 8",
    c"near_limit: input 9",
];
const GONE: [&CStr; 11] = [
    c"unavailable",
    c"unavailable: input 0",
    c"unavailable: input 1",
    c"unavailable: input 2",
    c"unavailable: input 3",
    c"unavailable: input 4",
    c"unavailable: input 5",
    c"unavailable: input 6",
    c"unavailable: input 7",
    c"unavailable: input 8",
    c"unavailable: input 9",
];

/// Returns the static NUL-terminated text of a note.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_teos10_note_text(note: i32) -> *const c_char {
    if note == 0 {
        return c"no note".as_ptr();
    }
    let kind = note & 255;
    let pos = usize::try_from(note >> 8).unwrap_or(0);
    let table = match kind {
        1 => &NEAR,
        2 => &GONE,
        _ => return c"unknown note".as_ptr(),
    };
    match table.get(pos) {
        Some(text) => text.as_ptr(),
        None if kind == 1 => c"near_limit: input above 9".as_ptr(),
        None => c"unavailable: input above 9".as_ptr(),
    }
}
