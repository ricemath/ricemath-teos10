//! Python and R user pages: plain call first, uncertain section later, examples that run.

use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

const PAGES: [(&str, &str, &str, &str); 3] = [
    ("python/README.md", "python", "## Quick start", "rm."),
    ("docs/python.md", "python", "## First call", "rm."),
    ("r/README.md", "r", "## Quick start", "rho_t("),
];

fn read(rel: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)).unwrap()
}

/// The text of the section that starts at `heading` and ends at the next `## ` line.
fn section(text: &str, heading: &str) -> String {
    let start = text.find(&format!("\n{heading}\n")).unwrap() + 1;
    let rest = &text[start + heading.len()..];
    let end = rest.find("\n## ").unwrap_or(rest.len());
    rest[..end].to_string()
}

/// Every (code block, text block that follows it) of `lang` in `text`.
fn pairs(text: &str, lang: &str) -> Vec<(String, String)> {
    let open = format!("```{lang}\n");
    let mut out = Vec::new();
    for part in text.split(&open).skip(1) {
        let (code, after) = part.split_once("```\n").unwrap();
        let expected = after
            .trim_start()
            .strip_prefix("```text\n")
            .and_then(|e| e.split_once("```"))
            .map(|(e, _)| e.to_string());
        if let Some(e) = expected {
            out.push((code.to_string(), e));
        }
    }
    out
}

#[test]
fn plain_call_comes_first() {
    // Given the three pages, when read from the top, then a plain call comes before the first
    // word about uncertainty and a later section shows both calls.
    for (rel, lang, heading, call) in PAGES {
        let text = read(rel);
        let first_word = text.to_lowercase().find("uncertain").unwrap();
        let (code, _) = &pairs(&section(&text, heading), lang)[0];
        assert!(code.contains(call), "{rel}: no plain call in {heading}");
        let plain_at = text.find(code.as_str()).unwrap();
        assert!(
            plain_at < first_word,
            "{rel}: a word about uncertainty comes first"
        );
        let later = section(&text, "## Uncertain numbers");
        assert!(text.find("\n## Uncertain numbers\n").unwrap() > plain_at);
        let (both, _) = &pairs(&later, lang)[0];
        assert!(both.contains("plain") && both.to_lowercase().contains("measured"));
    }
}

#[test]
fn pages_say_that_plain_calls_do_not_change() {
    // Given the three pages, when searched, then each has the sentence.
    for (rel, ..) in PAGES {
        assert!(read(rel).contains("Plain calls do not change."), "{rel}");
    }
}

#[test]
fn section_names_the_limits() {
    // Given the uncertainty section of each page, then it names the three limits and the unit.
    for (rel, ..) in PAGES {
        let text = section(&read(rel), "## Uncertain numbers");
        for word in [
            "near_limit",
            "unavailable",
            "type error",
            "std_dev",
            "difference",
        ] {
            assert!(text.contains(word), "{rel}: section lacks {word}");
        }
    }
}

fn lib_path() -> Option<PathBuf> {
    let lib =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target/release/libricemath_teos10_capi.so");
    lib.exists().then_some(lib)
}

fn run_python(code: &str, lib: &Path, dir: &Path) -> String {
    let script = dir.join("page_example.py");
    std::fs::write(&script, code).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("python3")
        .arg("-B")
        .arg(&script)
        .env("PYTHONPATH", root.join("python"))
        .env("RICEMATH_TEOS10_LIB", lib)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// Install a copy of the R package into `dir`; None when R is not installed.
fn install_r(lib: &Path, dir: &Path) -> Option<PathBuf> {
    if !tool_present("R", "--version") || !tool_present("Rscript", "--version") {
        return None;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let copy = dir.join("r");
    let status = Command::new("cp")
        .arg("-r")
        .arg(root.join("r"))
        .arg(&copy)
        .status()
        .ok()?;
    assert!(status.success());
    // The copy gets a maintainer address so that R accepts the DESCRIPTION file.
    let desc = copy.join("DESCRIPTION");
    let text = std::fs::read_to_string(&desc).unwrap();
    std::fs::write(
        &desc,
        text.replace(
            "\"Rice\", role",
            "\"Rice\", email = \"maintainer@example.invalid\", role",
        ),
    )
    .unwrap();
    let library = dir.join("library");
    std::fs::create_dir_all(&library).unwrap();
    let out = Command::new("R")
        .args(["CMD", "INSTALL", "--no-docs"])
        .arg(format!("--library={}", library.display()))
        .arg(&copy)
        .env(
            "RM_ROOT",
            lib.parent().unwrap().parent().unwrap().parent().unwrap(),
        )
        .output()
        .ok()?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Some(library)
}

#[test]
fn page_examples_run() {
    // Given the examples of the pages, when run offline, then each result is the printed one.
    let Some(lib) = lib_path() else {
        eprintln!("skipped: build target/release/libricemath_teos10_capi.so first");
        return;
    };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("uncertain_docs");
    std::fs::create_dir_all(&dir).unwrap();
    let python = tool_present("python3", "--version");
    let r_library = install_r(&lib, &dir);
    for (rel, lang, heading, _) in PAGES {
        let text = read(rel);
        for h in [heading, "## Uncertain numbers"] {
            for (code, expected) in pairs(&section(&text, h), lang) {
                let got = if lang == "python" {
                    if !python {
                        continue;
                    }
                    run_python(&code, &lib, &dir)
                } else if let Some(library) = &r_library {
                    let script = dir.join("page_example.R");
                    std::fs::write(&script, &code).unwrap();
                    let out = Command::new("Rscript")
                        .arg(&script)
                        .env("R_LIBS", library)
                        .output()
                        .unwrap();
                    assert!(
                        out.status.success(),
                        "{}",
                        String::from_utf8_lossy(&out.stderr)
                    );
                    String::from_utf8(out.stdout).unwrap()
                } else {
                    continue;
                };
                assert_eq!(got, expected, "{rel}: {h}");
            }
        }
    }
}

#[test]
fn pages_keep_the_standard() {
    // Given the changed pages, when the page check runs, then it exits 0.
    if !tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let scope = read("docs/uncertainty-scope.md");
    assert!(
        scope.contains("Python and R"),
        "scope doc lacks the bindings paragraph"
    );
    assert!(read("CHANGELOG.md").contains("Python and R: the pages"));
}
