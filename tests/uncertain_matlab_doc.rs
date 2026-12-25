//! Given docs/matlab.md and the generated MEX table, the page shows the plain call first and
//! every in-scope function that has a `_propagate` export has an uncertain thunk.

use std::fs;

#[test]
fn matlab_page_shows_the_plain_call_first() {
    let page = fs::read_to_string("docs/matlab.md").expect("docs/matlab.md");
    let section = page.find("## Uncertainty").expect("uncertainty section");
    let before = &page[..section];
    assert!(!before.to_lowercase().contains("std_dev"));
    assert!(!before.to_lowercase().contains("uncertain"));
    let after = &page[section..];
    for text in [
        "Plain calls do not change",
        "The inputs count as independent",
        "gradient",
        "cannot be recognized",
        "ricemath:teos10:near_limit",
    ] {
        assert!(after.contains(text), "missing: {text}");
    }
}

#[test]
fn every_propagate_export_of_a_bound_function_has_a_matlab_thunk() {
    let header = fs::read_to_string("capi/include/ricemath_teos10_propagate.h").expect("header");
    let table = fs::read_to_string("matlab/generated/ricemath_teos10_mex_table.h").expect("table");
    let bound = |name: &str| table.contains(&format!("static int32_t thunk_{name}(const double"));
    let mut missing = Vec::new();
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_teos10_") else {
            continue;
        };
        let Some(name) = rest
            .split("_propagate(")
            .next()
            .filter(|_| rest.contains("_propagate("))
        else {
            continue;
        };
        if name.ends_with("_f32") || rest.contains("_propagate_f32(") {
            continue;
        }
        if bound(name) && !table.contains(&format!("static int32_t pthunk_{name}(")) {
            missing.push(name.to_string());
        }
    }
    assert!(missing.is_empty(), "no uncertain thunk: {missing:?}");
}
