//! Given/When/Then checks for the gate check that the Python package version equals the crate version.

use std::fs;
use std::process::{Command, Output};

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

fn check(script: &std::path::Path) -> Option<Output> {
    if !tool_present("python3", "--version") {
        return None;
    }
    match Command::new("python3").arg("-I").arg(script).output() {
        Ok(output) => Some(output),
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            None
        }
    }
}

#[test]
fn given_pyproject_version_when_gate_checks_then_it_must_equal_the_crate_version() {
    let root = std::env::temp_dir().join(format!("teos10-python-version-{}", std::process::id()));
    fs::create_dir_all(root.join("tools/lint")).expect("create temporary checker directory");
    fs::create_dir_all(root.join("python")).expect("create temporary python directory");
    let script = root.join("tools/lint/check_python_version.py");
    fs::copy("tools/lint/check_python_version.py", &script).expect("copy the checker under test");
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"crate\"\nversion = \"1.2.3\"\n",
    )
    .expect("write Cargo.toml");
    for (python, passes) in [("1.2.3", true), ("1.2.4", false), ("", false)] {
        // Given a pyproject version, when checked, then only the crate version passes.
        let line = if python.is_empty() {
            String::new()
        } else {
            format!("version = \"{python}\"\n")
        };
        fs::write(
            root.join("python/pyproject.toml"),
            format!("[project]\nname = \"pkg\"\n{line}"),
        )
        .expect("write pyproject");
        let Some(output) = check(&script) else {
            fs::remove_dir_all(root).expect("clean temporary files");
            return;
        };
        let diagnostics = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.success(), passes, "{diagnostics}");
        if !passes {
            assert_eq!(output.status.code(), Some(1));
            assert!(diagnostics.contains("python version:"), "{diagnostics}");
        }
    }
    fs::remove_dir_all(root).expect("clean temporary files");
}

#[test]
fn given_head_when_gate_runs_then_python_version_check_is_called_and_passes() {
    let gate = fs::read_to_string("tools/gate.sh").expect("read the project gate");
    assert!(gate.contains("python3 -I tools/lint/check_python_version.py"));
    let Some(output) = check(std::path::Path::new("tools/lint/check_python_version.py")) else {
        return;
    };
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
