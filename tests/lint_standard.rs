//! Regression checks for the lint standard configuration and mutation self-tests.

use std::path::Path;
use std::process::Command;

#[test]
fn shared_ruff_configuration_matches_standard_v1() {
    // Given the shared configuration, when comments and blank lines are removed,
    // then only the standard v1 settings remain.
    let actual: Vec<_> = include_str!("../tools/lint/ruff.toml")
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        .collect();
    assert_eq!(
        actual,
        [
            "line-length = 100",
            "[lint]",
            "select = [\"ALL\"]",
            concat!(
                "ignore = [\"D203\", \"D213\", \"COM812\", \"ISC001\", \"N802\", ",
                "\"N803\", \"N806\", \"PLR2004\", \"CPY001\", \"INP001\", \"S101\", \"T201\"]"
            ),
        ]
    );
}

#[test]
fn lint_checker_rejects_mutated_repositories() {
    // Given a clean copy, when lint settings or exception accounting are changed,
    // then the checker's mutation self-tests reject each change.
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")))
        .output()
        .expect("python3 runs the standard-library lint checker");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("7 breaks found"),
        "self-test includes configuration and exception-accounting edge cases"
    );
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
