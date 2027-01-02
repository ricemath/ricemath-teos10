//! Edge cases of the `_f32`, `_ratio` and `_i64` forms, and the coverage of docs/number-forms.tsv.

use ricemath_teos10_capi::number_forms::{rm_teos10_rho_t_i64, rm_teos10_rho_t_ratio};
use ricemath_teos10_capi::{RM_TEOS10_INVALID_INPUT, RmRatio, rm_teos10_rho_t_f32};
use std::fs;
use std::path::PathBuf;

const TWO_53: i64 = 9_007_199_254_740_992;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn whole(num: i64) -> RmRatio {
    RmRatio { num, den: 1 }
}

#[test]
fn integer_above_two_to_the_53_that_f64_cannot_hold_is_an_error() {
    let mut out = 0.0_f64;
    // SAFETY: `out` is valid for one write and `detail` is null.
    let code =
        unsafe { rm_teos10_rho_t_i64(TWO_53 + 1, 10, 1000, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(
        code,
        RM_TEOS10_INVALID_INPUT + 256,
        "the first input is named"
    );
    // A ratio is rounded one time, also with the denominator 1: only the integer form refuses.
    // SAFETY: `out` is valid for one write and `detail` is null.
    let code = unsafe {
        rm_teos10_rho_t_ratio(
            whole(TWO_53 + 1),
            whole(10),
            whole(1000),
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
}

#[test]
fn integer_above_two_to_the_53_that_f64_holds_is_exact() {
    let mut out = 0.0_f64;
    // SAFETY: `out` is valid for one write and `detail` is null.
    let code =
        unsafe { rm_teos10_rho_t_i64(TWO_53 + 2, 10, 1000, &raw mut out, core::ptr::null_mut()) };
    assert_ne!(code, RM_TEOS10_INVALID_INPUT + 256, "2^53 + 2 is an f64");
}

#[test]
fn denominator_of_zero_is_an_error() {
    let mut out = 0.0_f64;
    let zero = RmRatio { num: 1, den: 0 };
    // SAFETY: `out` is valid for one write and `detail` is null.
    let code = unsafe {
        rm_teos10_rho_t_ratio(
            whole(35),
            zero,
            whole(1000),
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(
        code,
        RM_TEOS10_INVALID_INPUT + 2 * 256,
        "the second input is named"
    );
}

#[test]
fn value_above_the_range_of_f32_is_an_error() {
    let mut out = 0.0_f32;
    // 1e39 is above f32::MAX: as a C float it is infinity.
    // SAFETY: `out` is valid for one write and `detail` is null.
    let code = unsafe {
        rm_teos10_rho_t_f32(
            f32::INFINITY,
            10.0,
            1000.0,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_ne!(code, 0);
}

#[test]
fn every_form_of_the_list_is_in_the_header_or_on_the_page() {
    let header = fs::read_to_string(root().join("capi/include/ricemath_teos10.h")).expect("header");
    let page = fs::read_to_string(root().join("docs/c-api.md")).expect("page");
    let tsv = fs::read_to_string(root().join("docs/number-forms.tsv")).expect("list");
    let mut checked = 0;
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_teos10_") else {
            continue;
        };
        let name = rest.split('(').next().unwrap_or_default();
        if ["_f32", "_ratio", "_i64"].iter().any(|e| name.ends_with(e)) {
            continue;
        }
        let wants_forms = tsv
            .lines()
            .skip(1)
            .map(|row| row.split('\t').collect::<Vec<_>>())
            .any(|c| c.get(1) == Some(&name) && c.get(5).is_some_and(|ratio| *ratio != "-"));
        if !wants_forms {
            continue;
        }
        checked += 1;
        let has = |suffix: &str| header.contains(&format!("int32_t rm_teos10_{name}{suffix}("));
        let said = page.contains(&format!("`rm_teos10_{name}`"));
        assert!(
            (has("_ratio") && has("_i64")) || said,
            "{name}: no number form and the page does not say why"
        );
    }
    assert!(checked > 80, "the list and the header were read: {checked}");
}
