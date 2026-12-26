//! Given / When / Then checks of the statistics in the bulk call of R, MATLAB and C#. The native
//! tests run in the language of each folder (`r/tests/testthat/test-bulk.R`,
//! `matlab/tests/test_bulk.m`, `csharp/tests/Program.cs`); these checks keep the glue thin: the C
//! library counts and merges, and no statistic is calculated in the slow language.

use std::fs;

fn text(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn given_the_glue_when_statistics_are_asked_then_the_c_library_counts_and_merges() {
    for path in [
        "r/src/teos10.c",
        "matlab/src/mex_core.c",
        "csharp/src/BulkStatistics.cs",
        "csharp/src/Bulk.cs",
    ] {
        let src = text(path);
        assert!(
            src.contains("rm_teos10_bulk_call_stats") || src.contains("rm_teos10_bulk_stats_merge"),
            "{path}"
        );
    }
    assert!(text("r/src/teos10.c").contains("rm_teos10_bulk_stats_merge(&x, &y)"));
    assert!(text("matlab/src/mex_core.c").contains("rm_teos10_bulk_stats_merge(&x, &y)"));
    assert!(text("csharp/src/BulkStatistics.cs").contains("Native.BulkStatsMerge(mine, theirs)"));
}

#[test]
fn given_present_user_code_when_it_calls_with_no_statistics_then_the_entry_points_are_kept() {
    assert!(text("r/R/bulk.R").contains("teos10_bulk <- function(name, ..., stats = NULL)"));
    assert!(
        text("matlab/src/ricemath_teos10_bulk.m")
            .contains("[values, status] = ricemath_teos10_mex('bulk', name, inputs{:})")
    );
    let bulk = text("csharp/src/Bulk.cs");
    assert!(bulk.contains(
        "public static void Call(string name, double[][] inputs, double[] result, int[] status)"
    ));
    assert_eq!(bulk.matches("Native.BulkCall(").count(), 1);
    let ns = text("r/NAMESPACE");
    for name in ["teos10_bulk", "teos10_bulk_merge", "teos10_bulk_stats"] {
        assert!(ns.contains(&format!("export({name})\n")), "{name}");
    }
}

#[test]
fn given_each_language_when_the_tests_are_read_then_the_statistics_tests_exist() {
    let r = text("r/tests/testthat/test-bulk.R");
    assert!(r.contains("statistics equal a second pass"));
    assert!(r.contains("chunks and merge equal one call"));
    assert!(r.contains("empty input, all rows failed"));
    let m = text("matlab/tests/test_bulk.m");
    assert!(m.contains("ricemath_teos10_bulk_merge(p1, p2)"));
    assert!(m.contains("empty input, invalid values"));
    let cs = text("csharp/tests/Program.cs");
    assert!(cs.contains("Run(\"bulk-statistics\", BulkStatisticsTests)"));
    assert!(cs.contains("merge limits and histogram"));
}

#[test]
fn given_the_user_pages_when_they_are_read_then_each_names_the_statistics() {
    assert!(text("r/README.md").contains("teos10_bulk_merge(a, b)"));
    assert!(text("docs/matlab.md").contains("ricemath_teos10_bulk_merge(a, b)"));
    assert!(text("csharp/README.md").contains("stats.Merge(other)"));
}
