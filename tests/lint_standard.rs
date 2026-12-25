//! Regression checks for the lint standard configuration and mutation self-tests.

use std::path::Path;
use std::process::Command;

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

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
    if !tool_present("python3", "--version") {
        return;
    }
    let output = match Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")))
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("11 breaks found"),
        "self-test includes configuration and exception-accounting edge cases: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn ruff_discovery_keeps_ignored_python_files_and_skips_build_folders() {
    // Given ignored Python files and build folders, when Ruff discovers files,
    // then findings retain repository paths and exclude only the skipped folders.
    if !tool_present("python3", "--version") || !tool_present("ruff", "--version") {
        return;
    }
    let output = match Command::new("python3")
        .args([
            "-I",
            "-c",
            r#"
import importlib.util
import shutil
import tempfile
from pathlib import Path

spec = importlib.util.spec_from_file_location("check_lints", "tools/lint/check_lints.py")
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)
if shutil.which("ruff") is None:
    raise SystemExit("ruff is required for the file discovery regression")
with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    (root / "tools/lint").mkdir(parents=True)
    (root / "tests").mkdir()
    shutil.copyfile("tools/lint/ruff.toml", root / "tools/lint/ruff.toml")
    shutil.copyfile("tools/lint/check_lints.py", root / "tools/lint/check_lints.py")
    (root / ".gitignore").write_text("*.py\n", encoding="utf-8")
    for relative in (
        "tools/-odd name.py", "tests/.hidden.py",
        "tools/target/skipped.py", "tests/node_modules/skipped.py",
        "tools/.git/skipped.py", "tests/not_python.txt",
    ):
        path = root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text('"""Discovery regression."""\nimport os\n', encoding="utf-8")
    assert checker.ruff_pairs(root) == {
        ("tools/-odd name.py", "F401"), ("tests/.hidden.py", "F401"),
    }
"#,
        ])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")))
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
