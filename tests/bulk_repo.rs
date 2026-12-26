//! Citation checks of the bulk table: they read `docs/bulk-citation-gaps.txt`, which is not in the
//! crate package, so the package leaves this file out. The gate runs it.
#![cfg(test)]

use std::fs;
use std::path::Path;

use ricemath_teos10::bulk::{function_count, function_info};

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// A spec text: its function names and its (locator, read) pairs.
fn parse_spec(text: &str) -> (Vec<String>, Vec<(String, String)>) {
    let mut names = Vec::new();
    let mut pairs = Vec::new();
    let mut locator = String::new();
    for line in text.lines() {
        let t = line.trim();
        if let Some(v) = t.strip_prefix("functions:") {
            names = v
                .trim()
                .trim_matches(|c| c == '[' || c == ']')
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        } else if let Some(v) = t.strip_prefix("locator:") {
            locator = v.trim().trim_matches('"').to_string();
        } else if let Some(v) = t.strip_prefix("read:") {
            pairs.push((locator.clone(), v.trim().to_string()));
        }
    }
    (names, pairs)
}

/// The problems of the citations of `functions`, given the specs and the list of gaps.
fn citation_problems(functions: &[String], specs: &[String], gaps: &[String]) -> Vec<String> {
    let parsed: Vec<_> = specs.iter().map(|s| parse_spec(s)).collect();
    let mut problems = Vec::new();
    for pair in parsed.iter().flat_map(|p| p.1.iter()) {
        if pair.0 == "missing" && pair.1 != "none" {
            problems.push(format!(
                "locator missing needs read: none, found {}",
                pair.1
            ));
        }
    }
    for f in functions {
        let cited = parsed.iter().any(|(names, pairs)| {
            names.contains(f)
                && pairs
                    .iter()
                    .any(|(l, r)| l != "missing" && (r == "direct" || r == "via"))
        });
        let listed = gaps.contains(f);
        if !cited && !listed {
            problems.push(format!(
                "{f}: no citation in its spec and not in docs/missing-citations.txt"
            ));
        }
        if cited && listed {
            problems.push(format!(
                "{f}: has a citation but is in docs/missing-citations.txt"
            ));
        }
    }
    problems
}

fn table_names() -> Vec<String> {
    (0..function_count())
        .map(|i| function_info(i).unwrap().name.to_string())
        .collect()
}

#[test]
fn given_a_function_with_no_citation_when_the_check_runs_then_it_fails_and_names_it() {
    let spec = "functions: [rho]\n  - source: \"x\"\n    locator: \"missing\"\n    read: none\n";
    let p = citation_problems(&["rho".to_string()], &[spec.to_string()], &[]);
    assert_eq!(p.len(), 1);
    assert!(p[0].starts_with("rho:"));
    let p = citation_problems(&["alpha".to_string()], &[], &[]);
    assert!(p[0].starts_with("alpha:"));
}

#[test]
fn given_a_missing_locator_when_the_check_reads_it_then_read_is_none_and_the_list_is_needed() {
    let spec = "functions: [rho]\n    locator: \"missing\"\n    read: none\n";
    let f = ["rho".to_string()];
    assert_ne!(citation_problems(&f, &[spec.to_string()], &[]).len(), 0);
    assert_eq!(citation_problems(&f, &[spec.to_string()], &f).len(), 0);
    let bad = "functions: [rho]\n    locator: \"missing\"\n    read: direct\n";
    assert_ne!(citation_problems(&f, &[bad.to_string()], &f).len(), 0);
}

#[test]
fn given_the_repository_when_the_citation_check_runs_then_every_table_function_is_cited_or_listed()
{
    let mut specs = Vec::new();
    for entry in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("spec")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "yaml") {
            specs.push(fs::read_to_string(path).unwrap());
        }
    }
    specs.push(read("spec/bulk/bulk.yaml"));
    let gaps: Vec<String> = read("docs/bulk-citation-gaps.txt")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').next().unwrap_or(l).trim().to_string())
        .collect();
    let names = table_names();
    // The gap list also names public functions outside the bulk table; keep the table ones.
    let gaps: Vec<String> = gaps.into_iter().filter(|g| names.contains(g)).collect();
    let problems = citation_problems(&names, &specs, &gaps);
    assert!(problems.is_empty(), "{problems:?}");
}
