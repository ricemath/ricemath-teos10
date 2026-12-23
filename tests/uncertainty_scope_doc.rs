//! Given docs/uncertainty-scope.md, when it is compared with the public functions of src/, then
//! each function is in the table with "in scope" or a reason.

use std::collections::BTreeSet;

fn public_functions() -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for entry in std::fs::read_dir("src").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let module = path.file_stem().unwrap().to_str().unwrap().to_string();
        let text = std::fs::read_to_string(&path).unwrap();
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("pub fn ") {
                let name = rest.split(['<', '(']).next().unwrap();
                // The uncertain forms belong to the row of their plain function.
                if name.ends_with("_u") || name.ends_with("_propagate") {
                    continue;
                }
                set.insert(format!("{module}::{name}"));
            }
        }
    }
    set
}

#[test]
fn every_public_function_is_in_the_table() {
    let doc = std::fs::read_to_string("docs/uncertainty-scope.md").unwrap();
    let funcs = public_functions();
    assert!(funcs.len() > 90);
    for f in &funcs {
        let prefix = format!("| `{f}` | ");
        let row = doc.lines().find(|l| l.starts_with(&prefix));
        let row = row.unwrap_or_else(|| panic!("{f} is not in the table"));
        let scope = row.split('|').nth(2).unwrap().trim();
        let reason_ok = scope.starts_with("not in scope: ") && scope.len() > "not in scope: ".len();
        assert!(
            scope == "in scope" || reason_ok,
            "{f}: scope text {scope:?}"
        );
    }
}

#[test]
fn in_scope_rows_list_limits_and_seams() {
    let doc = std::fs::read_to_string("docs/uncertainty-scope.md").unwrap();
    for row in doc
        .lines()
        .filter(|l| l.starts_with("| `") && l.contains("| in scope |"))
    {
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert!(!cells[3].is_empty() && !cells[4].is_empty(), "{row}");
    }
}
