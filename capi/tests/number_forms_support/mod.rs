//! Helpers of the tests of the number forms: one macro for each form.
//! Each macro calls the plain function and the form, and compares code and value.

use ricemath_teos10_capi::RmTeos10ErrorDetail;

/// A zeroed detail for a call.
pub(crate) fn detail() -> RmTeos10ErrorDetail {
    RmTeos10ErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

/// The `_ratio` form gives the same code and the same bits as the plain function.
macro_rules! ratio_form {
    ($plain:ident, $form:ident, [$($o:expr),*], [$($v:expr),+], [$($r:expr),+]) => {{
        let mut want = 0.0_f64;
        let mut got = 0.0_f64;
        let mut d = number_forms_support::detail();
        // SAFETY: `want` and `d` are valid for one write each.
        let code_plain = unsafe { ricemath_teos10_capi::$plain($($o,)* $($v,)+ &raw mut want, &raw mut d) };
        // SAFETY: `got` and `d` are valid for one write each.
        let code = unsafe { ricemath_teos10_capi::number_forms::$form($($o,)* $($r,)+ &raw mut got, &raw mut d) };
        assert_eq!(code, code_plain, stringify!($form));
        assert_eq!(got.to_bits(), want.to_bits(), stringify!($form));
    }};
}

/// The `_i64` form gives the same code and the same bits as the plain function.
macro_rules! i64_form {
    ($plain:ident, $form:ident, [$($o:expr),*], [$($v:expr),+], [$($r:expr),+]) => {{
        let mut want = 0.0_f64;
        let mut got = 0.0_f64;
        let mut d = number_forms_support::detail();
        // SAFETY: `want` and `d` are valid for one write each.
        let code_plain = unsafe { ricemath_teos10_capi::$plain($($o,)* $($v,)+ &raw mut want, &raw mut d) };
        // SAFETY: `got` and `d` are valid for one write each.
        let code = unsafe { ricemath_teos10_capi::number_forms::$form($($o,)* $($r,)+ &raw mut got, &raw mut d) };
        assert_eq!(code, code_plain, stringify!($form));
        assert_eq!(got.to_bits(), want.to_bits(), stringify!($form));
    }};
}

/// The `_f32` form gives the same code, and a value near the plain `f64` value.
macro_rules! f32_form {
    ($plain:ident, $form:ident, [$($o:expr),*], [$($v:expr),+], [$($s:expr),+]) => {{
        let mut want = 0.0_f64;
        let mut got = 0.0_f32;
        let mut d = number_forms_support::detail();
        // SAFETY: `want` and `d` are valid for one write each.
        let code_plain = unsafe { ricemath_teos10_capi::$plain($($o,)* $($v,)+ &raw mut want, &raw mut d) };
        // SAFETY: `got` and `d` are valid for one write each.
        let code = unsafe { ricemath_teos10_capi::$form($($o,)* $($s,)+ &raw mut got, &raw mut d) };
        assert_eq!(code, code_plain, stringify!($form));
        let tolerance = 1.0e-3 * want.abs().max(1.0) + 1.0e-1;
        assert!((f64::from(got) - want).abs() <= tolerance, "{}: {got} against {want}", stringify!($form));
    }};
}
