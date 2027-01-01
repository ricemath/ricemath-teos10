//! Public Rust functions have measured report entries or a documented reason for exclusion.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

type Checked<T> = Result<T, Box<dyn core::error::Error>>;

/// Read declarations directly, so an unregistered public function cannot disappear silently.
fn public_functions(root: &Path) -> Checked<BTreeSet<String>> {
    let library = fs::read_to_string(root.join("src/lib.rs"))?;
    let mut names = BTreeSet::new();
    for module in core::iter::once("lib").chain(
        library
            .lines()
            .filter_map(|line| line.strip_prefix("pub mod ")?.strip_suffix(';')),
    ) {
        let text = fs::read_to_string(root.join(format!("src/{module}.rs")))?;
        for declaration in text.lines().filter_map(|line| line.strip_prefix("pub fn ")) {
            let name: String = declaration
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            assert!(!name.is_empty(), "unnamed public function in {module}");
            names.insert(name);
        }
    }
    assert!(!names.is_empty(), "no public functions found");
    Ok(names)
}

/// Only a report key counts; mentioning another function in a reason does not cover it.
fn report_names(text: &str) -> BTreeSet<&str> {
    text.lines()
        .filter_map(|line| line.strip_prefix("  \"")?.split_once("\": {").map(|p| p.0))
        .collect()
}

fn gap_reasons(text: &str) -> Checked<BTreeMap<&str, &str>> {
    let mut gaps = BTreeMap::new();
    for line in text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
    {
        let (name, reason) = line
            .split_once('\t')
            .ok_or("gap needs function and reason")?;
        if name.trim().is_empty() || reason.trim().is_empty() {
            return Err("gap needs nonempty function and reason".into());
        }
        if gaps.insert(name, reason).is_some() {
            return Err(format!("duplicate gap: {name}").into());
        }
    }
    Ok(gaps)
}

fn uncovered<'a>(
    functions: &'a BTreeSet<String>,
    measured: &BTreeSet<&str>,
    gaps: &BTreeMap<&str, &str>,
) -> Vec<&'a str> {
    functions
        .iter()
        .map(String::as_str)
        .filter(|name| !measured.contains(name) && !gaps.contains_key(name))
        .collect()
}

#[test]
fn given_public_functions_when_report_is_checked_then_each_has_results_or_a_reason() -> Checked<()>
{
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // docs/guide ships in the crate; docs/bibliography and the report do not.
    if !root.join("docs/bibliography").is_dir() {
        assert!(
            !root.join(".git").exists(),
            "repository bibliography folder is missing"
        );
        writeln!(
            io::stderr(),
            "SKIP: repository validation report is absent in packaged crate"
        )?;
        return Ok(());
    }
    let report = fs::read_to_string(root.join("docs/validation-report.json"))?;
    let reasons = fs::read_to_string(root.join("docs/validation-gaps.tsv"))?;
    let functions = public_functions(root)?;
    let measured = report_names(&report);
    let gaps = gap_reasons(&reasons)?;
    assert!(
        !measured.is_empty(),
        "validation report has no function entries"
    );
    let missing = uncovered(&functions, &measured, &gaps);
    assert!(
        missing.is_empty(),
        "public functions lack results or reasons: {missing:?}"
    );
    Ok(())
}

#[test]
fn given_a_name_only_in_another_reason_when_checked_then_it_is_missing() -> Checked<()> {
    let functions = BTreeSet::from(["rho".to_owned(), "rho_u".to_owned()]);
    let measured = report_names("{\n  \"rho\": {\"f64\":{},\"f32\":{}}\n}");
    let gaps = gap_reasons("helper\tCalls rho_u; not a reason for excluding rho_u\n")?;
    assert_eq!(uncovered(&functions, &measured, &gaps), ["rho_u"]);
    Ok(())
}

#[test]
fn given_an_empty_or_duplicate_reason_when_checked_then_it_is_rejected() {
    for gaps in ["rho\t", "rho\t \n", "\treason", "rho", "rho\ta\nrho\tb\n"] {
        assert!(
            gap_reasons(gaps).is_err(),
            "accepted malformed gap: {gaps:?}"
        );
    }
}

#[test]
fn given_measured_and_explained_functions_when_checked_then_coverage_is_complete() -> Checked<()> {
    let functions = BTreeSet::from(["rho".to_owned(), "rho_u".to_owned()]);
    let measured = report_names("{\n  \"rho\": {\"f64\":{},\"f32\":{}}\n}");
    let gaps = gap_reasons("rho_u\tUncertainty wrapper; nominal value uses rho\n")?;
    assert_eq!(uncovered(&functions, &measured, &gaps), Vec::<&str>::new());
    Ok(())
}
