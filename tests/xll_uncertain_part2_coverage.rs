//! Coverage of the Excel XLL uncertain forms (part 2): each of the 6 functions below has a `_U` row
//! in `excel-xll/src/udf_list_u.h` and a `_u` form in the C header. The test fails and names a
//! function that a copy of the list does not have.

use std::fs;

/// The 6 C names (without `rm_teos10_`) of part 2. None takes a callback.
const PART_2: &[&str] = &[
    "t_freezing",
    "t_freezing_air",
    "t_freezing_dp",
    "t_freezing_dsa",
    "t_from_ct",
    "turner_angle",
];

/// Names of `PART_2` that have no `UDFU(name, NAME_U, ...)` row in `list`.
fn missing_rows(list: &str) -> Vec<String> {
    PART_2
        .iter()
        .filter(|n| {
            let row = format!("UDFU({n}, {}_U, ", n.to_uppercase());
            !list.lines().any(|l| l.starts_with(&row))
        })
        .map(|n| (*n).to_string())
        .collect()
}

#[test]
fn part_2_has_6_names() {
    assert_eq!(PART_2.len(), 6);
}

#[test]
fn every_part_2_function_has_an_xll_row() {
    let list = fs::read_to_string("excel-xll/src/udf_list_u.h").expect("udf_list_u.h");
    assert_eq!(missing_rows(&list), Vec::<String>::new());
}

#[test]
fn every_part_2_function_has_a_c_form() {
    let header = fs::read_to_string("capi/include/ricemath_teos10_measured.h").expect("header");
    for n in PART_2 {
        assert!(
            header.contains(&format!("rm_teos10_{n}_u(")),
            "no C form for {n}"
        );
    }
}

#[test]
fn a_copy_without_a_part_2_function_fails_and_names_it() {
    let list = fs::read_to_string("excel-xll/src/udf_list_u.h").expect("udf_list_u.h");
    let copy: Vec<&str> = list
        .lines()
        .filter(|l| !l.starts_with("UDFU(turner_angle, "))
        .collect();
    let copy = copy.join("\n");
    assert_eq!(missing_rows(&copy), vec!["turner_angle".to_string()]);
}
