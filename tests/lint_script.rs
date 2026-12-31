//! The language lint entry point selects changed folders and reports failures.
#![cfg(unix)]

use std::path::Path;
use std::process::Command;

fn check(case: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/lint.sh").exists() && !root.join("tools/parts.py").exists() {
        eprintln!("language lint tests: repository tools are absent from this package");
        return;
    }
    assert!(
        root.join("tools/lint.sh").is_file(),
        "lint script is missing"
    );
    let result = Command::new("sh")
        .arg(root.join("tests/lint_script.sh"))
        .arg(case)
        .current_dir(root)
        .output();
    assert!(result.is_ok(), "cannot start shell: {result:?}");
    if let Ok(output) = result {
        assert!(
            output.status.success(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn clean_and_untracked_language_selection() {
    check("selection");
}

#[test]
fn findings_name_the_language_and_exit_one() {
    check("finding");
}

#[test]
fn missing_tool_is_an_error() {
    check("missing");
}
