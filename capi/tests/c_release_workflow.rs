//! Checks the text of the C release workflow and of its documentation.

use std::fs;
use std::path::PathBuf;

fn read(rel: &str) -> std::io::Result<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    fs::read_to_string(root.join(rel))
}

fn workflow() -> std::io::Result<String> {
    read(".github/workflows/c-release.yml")
}

fn check_uses(text: &str) -> Result<(), String> {
    for line in text
        .lines()
        .filter(|l| l.trim_start_matches([' ', '-']).starts_with("uses:"))
    {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec.split('@').nth(1).unwrap_or("");
        let sha = sha.split_whitespace().next().unwrap_or("");
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("unpinned action: {line}"));
        }
    }
    Ok(())
}

fn check_release_gate(text: &str) -> Result<(), String> {
    let start = text.find("\n  release:").ok_or("no release job")?;
    let job = &text[start..];
    let cond = job
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release job has no if")?;
    if !cond.contains("github.event_name == 'push'") || cond.contains("workflow_dispatch") {
        return Err("release job is not gated on push".into());
    }
    Ok(())
}

#[test]
fn triggers_and_targets() {
    let w = workflow().unwrap();
    assert!(w.contains("\"v*\"") && w.contains("\"c-v*\""));
    assert!(w.contains("workflow_dispatch:"));
    assert!(w.contains("permissions:\n  contents: read"));
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        assert!(w.contains(t), "missing target {t}");
    }
    assert!(w.contains("SHA256SUMS.txt"));
}

#[test]
fn macos_targets_use_supported_native_runners() {
    let w = workflow().unwrap();
    for (target, runner) in [
        ("x86_64-apple-darwin", "macos-15-intel"),
        ("aarch64-apple-darwin", "macos-15"),
    ] {
        assert!(
            w.contains(&format!("- target: {target}\n            os: {runner}\n")),
            "target {target} must use native runner {runner}"
        );
    }
}

#[test]
fn actions_are_pinned() {
    let w = workflow().unwrap();
    assert!(w.contains("uses:"));
    check_uses(&w).unwrap();
}

#[test]
fn release_only_on_tag_push() {
    check_release_gate(&workflow().unwrap()).unwrap();
}

#[test]
fn check_detects_faults() {
    assert!(check_uses("      - uses: actions/checkout@v4\n").is_err());
    let w = workflow()
        .unwrap()
        .replace("github.event_name == 'push' && ", "");
    assert!(check_release_gate(&w).is_err());
    let w = workflow().unwrap().replace(
        "if: github.event_name == 'push'",
        "if: github.event_name == 'workflow_dispatch' || github.event_name == 'push'",
    );
    assert!(check_release_gate(&w).is_err());
}

#[test]
fn docs_describe_archives() {
    let d = read("docs/c-api.md").unwrap();
    assert!(d.contains("## Prebuilt archives"));
    assert!(d.contains("https://github.com/ricemath/ricemath-teos10/releases"));
    assert!(d.contains("ricemath-teos10-capi-<version>-<target>"));
    assert!(d.contains("sha256sum -c SHA256SUMS.txt"));
}
