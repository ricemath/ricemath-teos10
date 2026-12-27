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
    assert!(w.contains("'v*'") && w.contains("'c-v*'"));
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

#[test]
fn ten_matrix_entries_with_levels() {
    let w = workflow().unwrap();
    let matrix = w.split("    runs-on:").next().unwrap();
    assert_eq!(matrix.matches("          - target:").count(), 10);
    assert_eq!(matrix.matches("level: baseline").count(), 6);
    for t in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for l in ["x86-64-v3", "x86-64-v4"] {
            assert!(
                matrix.contains(&format!("- target: {t}\n"))
                    && matrix.contains(&format!("level: {l}\n")),
                "missing {t} {l}"
            );
        }
    }
    assert_eq!(matrix.matches("level: x86-64-v3").count(), 2);
    assert_eq!(matrix.matches("level: x86-64-v4").count(), 2);
    assert!(matrix.contains("target: aarch64-pc-windows-msvc\n            os: windows-11-arm\n"));
}

#[test]
fn level_builds_have_no_fma_and_are_replayed() {
    let w = workflow().unwrap();
    assert!(w.contains("RUSTFLAGS=-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(!w.contains("target-cpu=native"));
    assert!(w.contains("built and not run"));
    assert!(w.contains("python/tests/test_replay.py"));
    assert!(w.contains("python/pyrmathteos10/_lib/"));
    assert!(w.contains("tests/c-archives/cpu.rs"));
    assert!(w.contains("-arch=$arch -host_arch=$arch"));
    assert!(w.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
}

#[test]
fn release_counts_ten_archives() {
    let w = workflow().unwrap();
    assert!(w.contains("archives=(*.tar.gz *.zip)"));
    assert!(w.contains("-eq 10"));
    assert!(!w.contains("-eq 5"));
}

#[test]
fn docs_table_lists_normal_archive_first() {
    let d = read("docs/c-api.md").unwrap();
    let normal = d.find("(normal, recommended)").unwrap();
    let v3 = d.find("-x86-64-v3` |").unwrap();
    assert!(normal < v3);
    assert!(d.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    assert!(d.contains("A program stops on a processor below the level"));
}

fn public_headers() -> Vec<String> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("include");
    let mut names: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| {
            std::path::Path::new(n)
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("h"))
        })
        .collect();
    names.sort();
    names
}

fn stages_every_header(text: &str) -> bool {
    text.contains("cp capi/include/*.h \"$package/include/\"")
}

fn compares_header_list(text: &str) -> bool {
    text.contains("(cd capi/include && ls *.h) | sort -u > repo-headers.txt")
        && text.contains("diff repo-headers.txt archive-headers.txt")
}

#[test]
fn archive_holds_each_public_header() {
    let w = workflow().unwrap();
    assert_ne!(public_headers().len(), 0, "no public headers found");
    assert!(
        stages_every_header(&w),
        "staging must copy capi/include/*.h"
    );
    assert!(
        compares_header_list(&w),
        "test step must compare the header lists"
    );
    for h in public_headers() {
        assert!(
            !w.contains(&format!("cp capi/include/{h}")),
            "{h} staged by name"
        );
    }
}

#[test]
fn headers_compile_alone_and_together() {
    let w = workflow().unwrap();
    assert!(w.contains("-std=c99 -Wall -Wextra -Werror -pedantic"));
    assert!(w.contains("c++ -std=c++11 -Wall -Wextra -Werror -pedantic"));
    assert!(w.contains("target/all-headers.c \"$PACKAGE/lib/$STATIC\""));
}

#[test]
fn check_detects_missing_header() {
    let w = workflow().unwrap();
    let left_out = w.replace(
        "cp capi/include/*.h \"$package/include/\"",
        "cp capi/include/ricemath_teos10.h \"$package/include/\"",
    );
    assert!(!stages_every_header(&left_out));
    let no_compare = w.replace("diff repo-headers.txt archive-headers.txt", "true");
    assert!(!compares_header_list(&no_compare));
}
