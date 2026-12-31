//! Checks of the bulk documents: the guide examples, the benchmark table, `bulk-facts.json`,
//! the "Sources" rule and the links from the user pages. Given / When / Then, in Rust.

use std::fs;
use std::path::Path;

use ricemath_teos10::bulk::{call_batch, function_count, function_id};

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

fn read(path: &str) -> String {
    if path == "CHANGELOG.md" {
        return joined(path);
    }
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// The text of the example `name` of this file, without the marker lines and the indent.
fn example(name: &str) -> String {
    let src = include_str!("bulk_docs.rs");
    let begin = format!("    // example {name} begin\n");
    let rest = src.split(&begin).nth(1).unwrap();
    let body = rest.split("    // example end\n").next().unwrap();
    let lines: Vec<&str> = body
        .lines()
        .map(|l| l.strip_prefix("    ").unwrap_or(l))
        .collect();
    format!("{}\n", lines.join("\n"))
}

const EXAMPLES: [&str; 5] = ["column", "constant", "failed", "chunks", "threads"];

#[test]
fn given_the_guide_when_its_examples_are_read_then_each_is_a_tested_example() {
    let guide = read("docs/guide/bulk-data.md");
    for name in EXAMPLES {
        let text = example(name);
        assert!(
            guide.contains(&format!("```rust\n{text}```")),
            "the guide has no block equal to the test example {name}"
        );
    }
    assert_eq!(guide.matches("```rust").count(), EXAMPLES.len());
}

#[test]
fn given_one_column_when_the_bulk_call_runs_then_each_row_has_the_bits_of_the_plain_call() {
    // example column begin
    use ricemath_teos10::bulk::{call_batch, function_id};
    let id = function_id("rho").unwrap();
    let sa = [35.0, 34.5, 34.0];
    let ct = [10.0, 8.0, 5.0];
    let p = [0.0, 500.0, 1000.0];
    let mut density = [0.0; 3];
    let mut status = [0; 3];
    call_batch(id, &[&sa, &ct, &p], &mut [&mut density], &mut status).unwrap();
    for i in 0..3 {
        let plain = ricemath_teos10::rho(sa[i], ct[i], p[i]).unwrap();
        assert_eq!(density[i].to_bits(), plain.to_bits());
        assert_eq!(status[i], 0);
    }
    // example end
}

#[test]
fn given_a_constant_input_when_the_bulk_call_runs_then_one_value_is_used_for_every_row() {
    // example constant begin
    use ricemath_teos10::bulk::{call_batch, function_id};
    let id = function_id("rho").unwrap();
    let sa = [35.0, 34.5, 34.0];
    let mut density = [0.0; 3];
    let mut status = [0; 3];
    // The two inputs of length 1 are used for every row.
    call_batch(
        id,
        &[&sa, &[10.0], &[0.0]],
        &mut [&mut density],
        &mut status,
    )
    .unwrap();
    let plain = ricemath_teos10::rho::<f64>(34.5, 10.0, 0.0).unwrap();
    assert_eq!(density[1].to_bits(), plain.to_bits());
    // example end
}

#[test]
fn given_a_column_with_a_bad_row_when_the_bulk_call_runs_then_that_row_has_nan_and_a_status() {
    // example failed begin
    use ricemath_teos10::bulk::{call_batch, function_id};
    let id = function_id("rho").unwrap();
    let sa = [35.0, -1.0, 34.0]; // a salinity below 0 is not valid
    let mut density = [0.0; 3];
    let mut status = [0; 3];
    call_batch(
        id,
        &[&sa, &[10.0], &[0.0]],
        &mut [&mut density],
        &mut status,
    )
    .unwrap();
    assert!(density[1].is_nan());
    assert_ne!(status[1], 0);
    assert_eq!(status[0], 0);
    assert_eq!(status[2], 0);
    // example end
}

#[test]
fn given_a_large_column_when_it_is_cut_in_chunks_then_the_result_equals_one_call() {
    // example chunks begin
    use ricemath_teos10::bulk::{call_batch, function_id};
    let id = function_id("rho").unwrap();
    let sa: [f64; 10] = [30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0, 37.0, 38.0, 39.0];
    let mut whole = [0.0; 10];
    let mut status = [0; 10];
    call_batch(id, &[&sa, &[10.0], &[0.0]], &mut [&mut whole], &mut status).unwrap();
    // Read and write the column in chunks of 4 rows (the last chunk has 2).
    let mut parts = [0.0; 10];
    let mut part_status = [0; 10];
    for ((sa, out), st) in sa
        .chunks(4)
        .zip(parts.chunks_mut(4))
        .zip(part_status.chunks_mut(4))
    {
        call_batch(id, &[sa, &[10.0], &[0.0]], &mut [out], st).unwrap();
    }
    assert!(
        parts
            .iter()
            .zip(&whole)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    // example end
}

#[test]
fn given_four_threads_when_the_results_are_joined_then_they_equal_one_call() {
    // example threads begin
    use ricemath_teos10::bulk::{call_batch, function_id};
    let id = function_id("rho").unwrap();
    let sa: Vec<f64> = (0..100).map(|i| 30.0 + f64::from(i) * 0.1).collect();
    let mut whole = vec![0.0; 100];
    let mut status = vec![0; 100];
    call_batch(id, &[&sa, &[10.0], &[0.0]], &mut [&mut whole], &mut status).unwrap();
    // Four threads, 25 rows each. Each thread owns its part of the output.
    let mut joined = vec![0.0; 100];
    let mut joined_status = vec![0; 100];
    std::thread::scope(|scope| {
        for ((sa, out), st) in sa
            .chunks(25)
            .zip(joined.chunks_mut(25))
            .zip(joined_status.chunks_mut(25))
        {
            scope.spawn(move || {
                call_batch(id, &[sa, &[10.0], &[0.0]], &mut [out], st).unwrap();
            });
        }
    });
    assert!(
        joined
            .iter()
            .zip(&whole)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    // example end
}

/// The value of the number after `"key": ` in a flat JSON text.
fn json_number(text: &str, key: &str) -> f64 {
    let rest = text.split(&format!("\"{key}\":")).nth(1).unwrap();
    let end = rest.find([',', '\n', '}']).unwrap();
    rest[..end].trim().parse().unwrap()
}

#[test]
fn given_bulk_facts_when_the_check_runs_then_counts_and_languages_equal_the_code() {
    let facts = read("docs/bulk-facts.json");
    let listed_count = json_number(&facts, "functions_with_bulk_call");
    assert!((listed_count - f64::from(function_count())).abs() < 0.5);
    // The languages that have the bulk call, from the code of each language.
    let mut found = Vec::new();
    if read("src/bulk.rs").contains("pub fn call_batch(") {
        found.push("Rust");
    }
    if read("capi/src/bulk.rs").contains("fn rm_teos10_bulk_call(") {
        found.push("C");
    }
    if read("python/pyrmathteos10/_bulk.py").contains("def call_batch(") {
        found.push("Python");
    }
    for (language, path, marker) in [
        ("R", "r/src/teos10.c", "rm_teos10_bulk_call"),
        ("MATLAB", "matlab/src/mex_core.c", "rm_teos10_bulk_call"),
        ("Go", "go/bulk.go", "func Bulk("),
        ("JavaScript", "wasm/js/teos10.js", "result.bulk ="),
        (
            "Java",
            "java/src/main/java/com/ricemath/teos10/Bulk.java",
            "rm_teos10_bulk_call",
        ),
        ("C#", "csharp/src/Bulk.cs", "rm_teos10_bulk_call"),
        (
            "Fortran",
            "fortran/src/ricemath_teos10_bulk.f90",
            "rm_teos10_bulk_call",
        ),
    ] {
        if read(path).contains(marker) {
            found.push(language);
        }
    }
    found.sort_unstable();
    let listed = facts
        .split("\"languages\":")
        .nth(1)
        .unwrap()
        .split(']')
        .next()
        .unwrap()
        .split('"')
        .skip(1)
        .step_by(2)
        .collect::<Vec<_>>();
    assert_eq!(listed, found);
}

#[test]
fn given_bulk_facts_when_it_is_read_then_it_has_measured_times_and_no_machine_name() {
    let facts = read("docs/bulk-facts.json");
    assert!(facts.contains("\"measurements\""));
    for rows in [1000, 100_000] {
        assert!(facts.contains(&format!("\"rows\": {rows},")), "rows {rows}");
    }
    for key in [
        "python_loop_ns_per_row",
        "python_bulk_ns_per_row",
        "rust_loop_ns_per_row",
        "rust_bulk_ns_per_row",
    ] {
        assert!(facts.matches(&format!("\"{key}\":")).count() >= 4, "{key}");
        let n = json_number(&facts, key);
        assert!(n.is_finite() && n > 0.0, "{key}");
    }
    assert!(facts.contains("\"function\": \"rho\""));
    for banned in ["host", "i7", "Intel", "AMD", "node", "machine"] {
        assert!(!facts.contains(banned), "bulk-facts.json has {banned}");
    }
}

#[test]
fn given_the_benchmarks_page_when_it_is_read_then_it_has_the_bulk_table_with_the_command() {
    let page = read("docs/benchmarks.md");
    assert!(page.contains("## Bulk calls"));
    let bulk = page.split("## Bulk calls").nth(1).unwrap();
    assert!(bulk.contains("python3 -I tools/bench_bulk.py"));
    assert!(bulk.contains("| Python loop ns/row | Python bulk ns/row | Rust loop ns/row |"));
    let facts = read("docs/bulk-facts.json");
    // Every measured number of the file is a number of the table.
    for key in [
        "python_loop_ns_per_row",
        "python_bulk_ns_per_row",
        "rust_loop_ns_per_row",
    ] {
        for part in facts.split(&format!("\"{key}\":")).skip(1) {
            let n = part.split([',', '\n']).next().unwrap().trim();
            assert!(
                bulk.contains(&format!("| {n} |")),
                "{key} {n} is not in the table"
            );
        }
    }
    for rows in ["1000", "100000"] {
        assert!(bulk.contains(&format!("| {rows} |")));
    }
}

#[test]
fn given_each_bulk_function_when_functions_page_is_read_then_it_has_sources_or_is_listed() {
    let page = read("docs/pages/functions.md");
    let gaps = read("docs/bulk-citation-gaps.txt");
    let gaps: Vec<&str> = gaps
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    for i in 0..function_count() {
        let name = ricemath_teos10::bulk::function_info(i).unwrap().name;
        if gaps.contains(&name) {
            continue;
        }
        let section = page
            .split(&format!("\n### {name}\n"))
            .nth(1)
            .or_else(|| page.split(&format!("\n### `{name}`\n")).nth(1))
            .unwrap_or_else(|| panic!("{name}: no section in functions.md"));
        let section = section.split("\n### ").next().unwrap();
        assert!(
            section.contains("**Sources:**"),
            "{name}: no Sources line and not in docs/bulk-citation-gaps.txt"
        );
    }
    assert!(page.contains("## Bulk calls"));
    assert!(page.contains("Each row uses the plain function"));
}

#[test]
fn given_the_user_pages_when_they_are_read_then_each_names_the_bulk_call_and_links_the_guide() {
    for path in [
        "README.md",
        "python/README.md",
        "docs/c-api.md",
        "CHANGELOG.md",
        "docs/pages/functions.md",
    ] {
        let text = read(path);
        assert!(
            text.contains("call_batch") || text.contains("rm_teos10_bulk_call"),
            "{path}"
        );
        assert!(text.contains("docs/guide/bulk-data.md"), "{path}");
    }
}

#[test]
fn given_the_c_and_python_forms_when_the_guide_is_read_then_it_names_each_call() {
    let guide = read("docs/guide/bulk-data.md");
    for word in [
        "rm_teos10_bulk_call",
        "call_batch",
        "call_array",
        "ImportError",
        "array.array",
    ] {
        assert!(guide.contains(word), "{word}");
    }
    assert!(function_id("rho").is_some());
    let _ = call_batch;
}

#[test]
fn given_the_guide_when_it_is_read_then_it_has_a_section_for_each_language_of_the_row() {
    let guide = read("docs/guide/bulk-data.md");
    for language in [
        "R",
        "MATLAB",
        "Go",
        "JavaScript (wasm)",
        "Java",
        "C#",
        "Fortran",
    ] {
        assert!(guide.contains(&format!("\n### {language}\n")), "{language}");
    }
    for missing in ["Ada", "Perl", "COBOL", "Excel"] {
        assert!(guide.contains("### Not yet in Ada, Perl, COBOL and Excel"));
        assert!(!read("docs/bulk-facts.json").contains(missing));
    }
}

#[test]
fn given_readme_and_changelog_when_they_are_read_then_both_name_the_bulk_call_of_the_new_languages()
{
    for path in ["README.md", "CHANGELOG.md"] {
        let text = read(path);
        for language in ["R", "MATLAB", "Go", "JavaScript", "Java", "C#", "Fortran"] {
            assert!(text.contains(language), "{path} {language}");
        }
        assert!(text.contains("bulk") || text.contains("Bulk"), "{path}");
    }
    assert!(read("docs/wasm.md").contains("## Bulk call"));
    assert!(read("docs/pages/functions.md").contains("`ricemath_teos10_bulk`"));
}

#[test]
fn given_a_wasm_column_when_the_bulk_call_runs_then_the_module_loop_is_one_call() {
    // The wrapper makes one module call for a column; the loop is in the Rust module.
    let js = read("wasm/js/teos10.js");
    assert_eq!(js.matches("rm_teos10_wasm_bulk_call(id").count(), 1);
    assert!(read("wasm/src/lib.rs").contains("bulk::call_batch(id"));
    assert!(read("tools/gate.sh").contains("wasm/tests/bulk.mjs"));
}
