//! Given / When / Then checks of the bulk call in R, MATLAB and Fortran (the native tests run in
//! the language of each folder: `r/tests/testthat/test-bulk.R`, `matlab/tests/test_bulk.m`,
//! `fortran/test/bulk.f90`).

use std::fs;

fn text(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn given_a_column_when_the_bulk_call_runs_then_the_c_library_is_called_one_time() {
    // The glue has one call site of the C bulk call and no loop around the plain functions.
    for path in [
        "r/src/teos10.c",
        "matlab/src/mex_core.c",
        "fortran/src/ricemath_teos10_bulk.f90",
    ] {
        let src = text(path);
        let sites = src.matches("rm_teos10_bulk_call").count();
        // Fortran binds the plain call and the statistics call (one site each).
        let is_fortran = std::path::Path::new(path)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("f90"));
        let want = if is_fortran { 2 } else { 1 };
        assert_eq!(sites, want, "{path}");
    }
}

#[test]
fn given_each_language_when_the_files_are_read_then_the_bulk_tests_and_pages_exist() {
    assert!(text("r/tests/testthat/test-bulk.R").contains("bad row gives NA"));
    assert!(text("matlab/tests/test_bulk.m").contains("isnan(v(2))"));
    assert!(text("fortran/test/bulk.f90").contains("bulk: ok"));
    assert!(text("fortran/fpm.toml").contains("bulk.f90"));
    assert!(text("r/NAMESPACE").contains("export(teos10_bulk)"));
    assert!(text("r/README.md").contains("teos10_bulk"));
    assert!(text("fortran/README.md").contains("teos10_bulk"));
    assert!(text("docs/matlab.md").contains("ricemath_teos10_bulk"));
}

#[test]
fn given_a_constant_input_when_the_glue_runs_then_one_value_is_used_for_every_row() {
    // The same rule as the Rust, C and Python bulk call: an input with one value is repeated.
    assert!(text("r/src/teos10.c").contains("wide[i] = REAL(col)[0]"));
    assert!(text("matlab/src/mex_core.c").contains("n == 1U ? src[0] : src[i]"));
    assert!(text("fortran/src/ricemath_teos10_bulk.f90").contains("wide(:, k) = inputs(1, k)"));
}
