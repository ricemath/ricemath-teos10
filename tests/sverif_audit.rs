//! Repository evidence checks for open SVERIF documentation and tolerance findings.

mod common;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Read repository evidence at runtime, allowing an unpacked crate to omit whole folders.
fn repository(folders: &[&str]) -> Option<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for folder in folders {
        if !root.join(folder).is_dir() {
            eprintln!("{folder} is absent; repository audit skipped");
            return None;
        }
    }
    Some(root)
}

/// Collect files of one extension recursively, including nested documentation pages.
fn files(directory: &Path, extension: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(directory).expect("audit folder") {
        let path = entry.expect("audit entry").path();
        if path.is_dir() {
            found.extend(files(&path, extension));
        } else if path.extension().is_some_and(|ext| ext == extension) {
            found.push(path);
        }
    }
    found.sort();
    found
}

/// Extract complete ASCII identifiers following a prefix, retaining the remaining suffix.
fn identifiers<'a>(text: &'a str, prefix: &str) -> Vec<(&'a str, &'a str)> {
    text.split(prefix)
        .skip(1)
        .filter_map(|rest| {
            let end = rest
                .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .unwrap_or(rest.len());
            (end > 0).then_some((&rest[..end], &rest[end..]))
        })
        .collect()
}

/// Given all docs pages, explicit C calls must name declared functions, including bulk calls.
#[test]
fn documented_c_calls_exist() {
    let Some(root) = repository(&["docs", "capi/include"]) else {
        return;
    };
    let headers: String = files(&root.join("capi/include"), "h")
        .iter()
        .map(|path| std::fs::read_to_string(path).expect("header"))
        .collect();
    let declared: BTreeSet<_> = identifiers(&headers, "rm_teos10_")
        .into_iter()
        .filter(|(_, rest)| rest.starts_with('('))
        .map(|(name, _)| name)
        .collect();
    let mut calls = 0;
    for path in files(&root.join("docs"), "md") {
        let page = std::fs::read_to_string(&path).expect("page");
        for (name, rest) in identifiers(&page, "rm_teos10_") {
            if rest.starts_with('(') {
                calls += 1;
                assert!(declared.contains(name), "{}: {name}", path.display());
            }
        }
    }
    assert!(calls > 20, "C call audit unexpectedly empty: {calls}");
}

/// Given the binding guides, current inventory claims must not retain the obsolete count.
#[test]
fn binding_guides_do_not_claim_38_functions() {
    let Some(root) = repository(&["docs/sverif"]) else {
        return;
    };
    for page in ["docs/wasm.md", "docs/go.md"] {
        let text = std::fs::read_to_string(root.join(page)).expect("binding guide");
        for obsolete in ["38 C", "38 functions"] {
            assert!(!text.contains(obsolete), "{page}: obsolete {obsolete}");
        }
    }
}

/// Given fixture rows, k follows C9's forward/root rule and scales remain finite and nonnegative.
#[test]
fn fixture_rounding_budgets_follow_c9() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let roots = [
        "pt_from_t",
        "pt0_from_t",
        "pt_from_ct",
        "ct_from_t",
        "t_from_ct",
        "rho",
        "specvol",
        "alpha",
        "beta",
        "sound_speed",
        "sigma0",
        "t_freezing",
        "ct_freezing",
        "n_squared",
    ];
    for file in ["values.tsv", "values_f32.tsv"] {
        let text =
            std::fs::read_to_string(root.join("tests/fixtures").join(file)).expect("fixture table");
        assert!(text.contains("|y - o| <= k * eps * scale"));
        let mut functions = BTreeSet::new();
        for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
            let row: Vec<_> = line.split('\t').collect();
            if row[9] != "-" {
                continue;
            }
            functions.insert(row[0]);
            let k: u32 = row[13].parse().expect("k");
            assert_eq!(
                k,
                if roots.contains(&row[0]) { 32 } else { 16 },
                "{file}: {line}"
            );
            let scale: f64 = row[12].parse().expect("scale");
            assert!(scale.is_finite() && scale >= 0.0, "{file}: {line}");
        }
        assert_eq!(functions.len(), 37);
    }
}

/// Given the scanner, similarly prefixed names and non-call type references stay distinct.
#[test]
fn identifier_audit_keeps_complete_names() {
    assert_eq!(
        identifiers(
            "rm_teos10_rho( rm_teos10_rho_missing( rm_teos10_error_detail ",
            "rm_teos10_"
        ),
        [("rho", "( "), ("rho_missing", "( "), ("error_detail", " ")]
    );
}

/// Given each fixture function, the shared replay must reject a result beyond its row budget.
#[test]
fn replay_enforces_every_function_budget() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text =
        std::fs::read_to_string(root.join("tests/fixtures/values.tsv")).expect("fixture table");
    let rows: Vec<Vec<_>> = text
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1)
        .map(|line| line.split('\t').collect())
        .collect();
    let functions: BTreeSet<_> = rows.iter().map(|row| row[0]).collect();
    for function in functions {
        let own: Vec<_> = rows.iter().filter(|row| row[0] == function).collect();
        for corrupt in [false, true] {
            let index = core::cell::Cell::new(0);
            let changed = core::cell::Cell::new(false);
            let outcome = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
                common::replay::<f64, _>(function, |_, _| {
                    let row = own[index.get()];
                    index.set(index.get() + 1);
                    if row[9] == "NoValue" {
                        return Err(ricemath_teos10::Error::NoValue { reason: "fixture" });
                    }
                    if let Some(field) = row[9].strip_prefix("InvalidInput:") {
                        let name = [
                            "sa", "t", "p", "sp", "sr", "delta_sa", "pt", "ct", "p_ref", "sa1",
                            "ct1", "p1", "sa2", "ct2", "p2", "grav", "order",
                        ]
                        .into_iter()
                        .find(|name| *name == field)
                        .expect("fixture input name");
                        return Err(ricemath_teos10::Error::InvalidInput {
                            name,
                            reason: "fixture",
                        });
                    }
                    let oracle: f64 = row[10].parse().expect("oracle");
                    let scale: f64 = row[12].parse().expect("scale");
                    let k: f64 = row[13].parse().expect("k");
                    if corrupt && scale > 0.0 && !changed.replace(true) {
                        Ok(oracle + 2.0 * k * f64::EPSILON * scale)
                    } else {
                        Ok(oracle)
                    }
                })
            }));
            assert_eq!(outcome.is_err(), corrupt, "{function}: corrupt={corrupt}");
            assert_eq!(changed.get(), corrupt);
        }
    }
}

/// Given all pages, qualified Go calls and Wasm precision calls must exist in their bindings.
#[test]
fn documented_go_and_wasm_calls_exist() {
    let Some(root) = repository(&["docs/sverif", "go", "wasm/js"]) else {
        return;
    };
    let go: String = files(&root.join("go"), "go")
        .into_iter()
        .filter(|path| path.parent() == Some(root.join("go").as_path()))
        .map(|path| std::fs::read_to_string(path).expect("Go source"))
        .collect();
    let declared: BTreeSet<_> = identifiers(&go, "\nfunc ")
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    let types = std::fs::read_to_string(root.join("wasm/js/teos10.d.ts")).expect("Wasm types");
    let mut calls = [0; 2];
    for path in files(&root.join("docs"), "md") {
        let page = std::fs::read_to_string(&path).expect("page");
        for (name, rest) in identifiers(&page, "teos10.") {
            if name.starts_with(char::is_uppercase)
                && (rest.starts_with('(') || rest.starts_with("[float"))
            {
                calls[0] += 1;
                assert!(declared.contains(name), "{}: Go {name}", path.display());
            }
        }
        for prefix in ["teos10.f64.", "teos10.f32."] {
            for (name, rest) in identifiers(&page, prefix) {
                if rest.starts_with('(') {
                    calls[1] += 1;
                    assert!(
                        types.contains(&format!("  {name}(")),
                        "{}: Wasm {name}",
                        path.display()
                    );
                }
            }
        }
    }
    assert!(calls[0] > 0 && calls[1] > 0, "empty binding call audit");
}

/// Given historical open statements, the current ledger must retain a disposition and evidence.
#[test]
fn historical_open_statements_have_dispositions() {
    let Some(root) = repository(&["docs/sverif"]) else {
        return;
    };
    let report = std::fs::read_to_string(root.join("docs/sverif/report.md")).expect("report");
    let ledger = std::fs::read_to_string(root.join("docs/sverif/followups.md")).expect("ledger");
    for finding in ["F1", "F2", "F3", "F4", "F5"] {
        assert!(
            ledger.contains(&format!("| {finding} |")),
            "missing {finding}"
        );
    }
    let mut checked = 0;
    for line in report.lines().filter(|line| line.starts_with("| D")) {
        let columns: Vec<_> = line.split('|').collect();
        let result = columns[2].trim();
        if result.starts_with("no") || result.starts_with("SKIPPED") || result.contains("partial") {
            let statement = columns[1]
                .split_whitespace()
                .next()
                .unwrap()
                .trim_end_matches(',');
            let disposition = ledger
                .lines()
                .find(|line| {
                    line.starts_with("| D")
                        && line
                            .split('|')
                            .nth(1)
                            .unwrap()
                            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '.'))
                            .any(|id| id == statement)
                })
                .unwrap_or_else(|| panic!("missing disposition for {statement}"));
            let cells: Vec<_> = disposition.split('|').collect();
            assert!(cells[2].contains("repaired") || cells[2].contains("open"));
            assert!(
                cells[3].trim().len() > 40,
                "missing evidence/reason: {statement}"
            );
            checked += 1;
        }
    }
    assert!(
        checked > 20,
        "historical open-statement audit unexpectedly empty"
    );
}
