//! Given / When / Then checks of the statistics in the bulk call of JavaScript (wasm) and Fortran,
//! and of the documents of the seven languages. The native tests run in each language
//! (`wasm/tests/bulk.mjs`, `fortran/test/bulk_stats.f90`, `wasm/src/bulk_stats.rs`); these checks
//! keep the glue thin: the Rust core or the C library calculates and merges.

use std::fs;
use std::path::Path;

/// The unpacked crate package holds no wasm, Fortran or docs folder: these checks then have nothing to read.
fn in_repository() -> bool {
    Path::new("wasm/js/teos10.js").exists()
}

/// The text of a joined file: the tool joins it at run time, because it is not in git.
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn text(path: &str) -> String {
    if path == "CHANGELOG.md" {
        return joined(path);
    }
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn given_the_glue_when_statistics_are_asked_then_the_library_calculates_and_merges() {
    if !in_repository() {
        return;
    }
    let rust = text("wasm/src/bulk_stats.rs");
    assert!(rust.contains("bulk::call_batch_stats("));
    assert!(rust.contains("x.merge(&y)"));
    let js = text("wasm/js/teos10.js");
    assert!(js.contains("rm_teos10_wasm_bulk_call_stats"));
    assert!(js.contains("rm_teos10_wasm_stats_merge"));
    let f = text("fortran/src/ricemath_teos10_bulk.f90");
    assert!(f.contains("rm_teos10_bulk_call_stats"));
    assert!(f.contains("rm_teos10_bulk_stats_merge"));
    assert!(f.contains("rm_teos10_bulk_summary_merge"));
}

#[test]
fn given_present_user_code_when_it_calls_with_no_statistics_then_the_entry_points_are_kept() {
    if !in_repository() {
        return;
    }
    let js = text("wasm/js/teos10.js");
    assert!(js.contains("result.bulk = (name, ...columns) => {"));
    assert!(js.contains("rm_teos10_wasm_bulk_call(id, rows, constants)"));
    let f = text("fortran/src/ricemath_teos10_bulk.f90");
    assert!(
        f.contains("function teos10_bulk(name, inputs, out, status, constant, stats) result(code)")
    );
    assert!(f.contains("type(teos10_bulk_stats), target, intent(inout), optional :: stats"));
    assert_eq!(f.matches("int(c_bulk_call(").count(), 1);
}

#[test]
fn given_each_language_when_the_tests_are_read_then_the_statistics_tests_exist() {
    if !in_repository() {
        return;
    }
    let js = text("wasm/tests/bulk.mjs");
    assert!(js.contains("mergeBulkStatistics"));
    assert!(js.contains("then the fields are those of the Rust core"));
    let f = text("fortran/test/bulk_stats.f90");
    assert!(f.contains("teos10_bulk_stats_merge(a, b)"));
    assert!(text("fortran/fpm.toml").contains("bulk_stats.f90"));
    let r = text("wasm/src/bulk_stats.rs");
    for name in [
        "words_equal_the_core_result",
        "merge_equals_the_joined_run",
        "merge_refuses_other_limits",
    ] {
        assert!(r.contains(name), "{name}");
    }
}

#[test]
fn given_the_docs_when_they_are_read_then_the_statistics_are_named_in_the_seven_languages() {
    if !in_repository() {
        return;
    }
    let guide = text("docs/guide/bulk-data.md");
    let readme = text("README.md");
    let functions = text("docs/pages/functions.md");
    let facts = text("docs/bulk-facts.json");
    for name in [
        "teos10_bulk_merge",
        "ricemath_teos10_bulk_merge",
        "BulkWithStats",
        "mergeBulkStatistics",
        "callWithStats",
        "stats.Merge",
        "teos10_bulk_stats_merge",
    ] {
        assert!(guide.contains(name), "guide {name}");
        assert!(
            readme.contains(name) || name == "stats.Merge",
            "README {name}"
        );
        assert!(
            functions.contains(name) || name == "stats.Merge",
            "functions {name}"
        );
    }
    for language in ["R", "MATLAB", "Go", "JavaScript", "Java", "C#", "Fortran"] {
        assert!(
            facts.contains(&format!("\"{language}\": \"")),
            "facts {language}"
        );
    }
    assert!(text("docs/wasm.md").contains("mergeBulkStatistics"));
    assert!(text("wasm/js/README.md").contains("mergeBulkStatistics"));
    assert!(text("fortran/README.md").contains("teos10_bulk_stats_merge"));
    assert!(
        text("CHANGELOG.md").contains("R, MATLAB, Go, JavaScript (wasm), Java, C# and Fortran")
    );
}

#[test]
fn given_ada_perl_cobol_and_excel_when_their_lists_are_read_then_the_statistics_names_are_missing()
{
    if !in_repository() {
        return;
    }
    for path in [
        "docs/ada.md",
        "docs/perl.md",
        "docs/excel.md",
        "cobol/README.md",
    ] {
        let body = text(path);
        let line = body
            .lines()
            .rfind(|l| l.starts_with("Not in this language:"))
            .unwrap_or_default();
        assert!(line.contains("rm_teos10_bulk_call_stats"), "{path}");
        assert!(line.contains("rm_teos10_bulk_stats_merge"), "{path}");
    }
}
