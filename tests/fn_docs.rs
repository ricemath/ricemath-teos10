//! Given/When/Then checks for the public-function documentation gate.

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
fn given_public_functions_when_checked_then_missing_sections_are_reported() {
    let root = std::env::temp_dir().join(format!("teos10-fn-docs-{}", std::process::id()));
    let lint = root.join("tools/lint");
    fs::create_dir_all(&lint).expect("create temporary checker directory");
    fs::create_dir_all(root.join("src/nested")).expect("create temporary source directory");
    let script = lint.join("check_fn_docs.py");
    fs::copy("tools/lint/check_fn_docs.py", &script).expect("copy the checker under test");
    let docs = "/// # Usage\n/// Use the function.\n/// # Examples\n/// An example.\n/// # See also\n/// Related functions.\n";
    for (source, missing) in [
        ("pub fn bare() {}".to_owned(), "# Usage, # Examples, # See also"),
        (format!("{docs}pub fn fallible() -> Result<(), Error> {{ Ok(()) }}"), "# Errors"),
        (format!("{docs}pub fn fine() {{}}"), ""),
        (format!("{docs}/// # Errors\n#[inline]\npub fn fine<T>(\n)\n -> core::result::Result<T, Error> {{}}"), ""),
        ("pub(crate) fn private() {}\nfn internal() {}".to_owned(), ""),
        ("// pub fn comment() {}\n/*\npub fn block_comment() {}\n*/\nconst TEXT: &str = r#\"\npub fn text() {}\n\"#;".to_owned(), ""),
        ("/// ```\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn misleading() {}".to_owned(), "# Usage, # Examples, # See also"),
        (format!("{docs}pub fn first() {{}}\npub fn second() {{}}"), "# Usage, # Examples, # See also"),
        (format!("{docs}pub fn first() {{}}\n/// # Usage notes\n/// # Example\n/// ## See also\npub fn second() {{}}"), "# Usage, # Examples, # See also"),
    ] {
        // Given a nested Rust source, when checked, then only real item headings count.
        fs::write(root.join("src/nested/sample.rs"), source).expect("write temporary source");
        let Some(output) = check(&script) else {
            fs::remove_dir_all(root).expect("clean temporary files");
            return;
        };
        let diagnostics = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.success(), missing.is_empty(), "{diagnostics}");
        if !missing.is_empty() {
            assert_eq!(output.status.code(), Some(1));
            assert!(diagnostics.contains("src/nested/sample.rs:"), "{diagnostics}");
            assert!(diagnostics.contains(missing), "{diagnostics}");
        }
    }
    fs::remove_dir_all(root).expect("clean temporary sources");
}

#[test]
fn given_crate_when_gate_runs_then_function_docs_and_links_are_checked() {
    let Some(output) = check(std::path::Path::new("tools/lint/check_fn_docs.py")) else {
        return;
    };
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let gate = fs::read_to_string("tools/gate.sh").expect("read the project gate");
    assert!(gate.contains("python3 -I tools/lint/check_fn_docs.py"));
    assert!(gate.contains("RUSTDOCFLAGS=\"-D warnings\" cargo doc"));
    assert!(gate.contains("--no-deps"));
}
