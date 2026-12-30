//! Given a small sample repository, when `tools/bibliography.py --check` runs, then each rule of
//! the register fails with the name of the function and what to write.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const WORKS: &str = "[ref1973]\nkind = \"paper\"\nauthors = [\"A. Author\"]\ntitle = \"T\"\nyear = 1973\nchecked = \"no\"\n";
const FUNCS: &str = "[\"one\"]\nkind = \"definition\"\nmethod = \"docs/methods/a.md#one\"\nrefs = [{ work = \"ref1973\", locator = \"missing\", read = \"none\", role = \"see-also\" }]\n\n[\"two\"]\nkind = \"algorithm\"\nmethod = \"docs/methods/a.md#two\"\nrefs = [{ work = \"ref1973\", locator = \"missing\", read = \"none\", role = \"formula\" }]\n";
const METHODS: &str =
    "# Methods of a.rs\n\n## one\n\nDefinition: one is x.\n\n## two\n\nSource: none.\n";
const SRC: &str = "/// One.\npub fn one() {}\n\n/// Two.\npub fn two() {}\n";

fn sample(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("bibtest-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    for d in [
        "src",
        "docs/bibliography",
        "docs/methods",
        "docs/pages",
        "spec",
    ] {
        fs::create_dir_all(dir.join(d)).unwrap();
    }
    put(&dir, "src/a.rs", SRC);
    put(&dir, "README.md", "# Sample\n\nText.\n");
    put(&dir, "docs/bibliography/works.toml", WORKS);
    put(&dir, "docs/bibliography/functions.toml", FUNCS);
    put(&dir, "docs/methods/a.md", METHODS);
    put(&dir, "docs/missing-citations.txt", "two\tno read source\n");
    put(&dir, "docs/bibliography/first-gaps.txt", "two\n");
    let (code, _) = run(&dir, "--write");
    assert_eq!(code, 0);
    dir
}

fn put(dir: &Path, rel: &str, text: &str) {
    fs::write(dir.join(rel), text).unwrap();
}

fn run(dir: &Path, mode: &str) -> (i32, String) {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let mut found = None;
    for exe in [
        "python3",
        "python",
        "/usr/bin/python3",
        "/usr/local/bin/python3",
    ] {
        match Command::new(exe)
            .arg("-I")
            .arg(&tool)
            .arg(mode)
            .arg("--root")
            .arg(dir)
            .output()
        {
            Ok(o) => {
                found = Some(o);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => panic!("{exe} runs: {e}"),
        }
    }
    let out = found.expect("a python interpreter (python3 or python) is on the path");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn fails(dir: &Path, needle: &str) {
    let (code, err) = run(dir, "--check");
    assert_ne!(code, 0, "the check passed but should fail with {needle:?}");
    assert!(err.contains(needle), "message {err:?} lacks {needle:?}");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn given_a_good_sample_when_the_check_runs_then_it_passes() {
    let dir = sample("good");
    let (code, err) = run(&dir, "--check");
    assert_eq!((code, err.as_str()), (0, ""));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn given_a_new_public_function_with_no_entry_when_the_check_runs_then_it_names_it() {
    let dir = sample("noentry");
    put(&dir, "src/a.rs", &format!("{SRC}\npub fn three() {{}}\n"));
    fails(&dir, "three: no entry");
}

#[test]
fn given_an_incomplete_function_not_in_the_gap_list_when_the_check_runs_then_it_fails() {
    let dir = sample("notlisted");
    put(&dir, "docs/missing-citations.txt", "");
    fails(&dir, "two: is not complete");
}

#[test]
fn given_a_complete_function_in_the_gap_list_when_the_check_runs_then_it_fails() {
    let dir = sample("complete");
    put(&dir, "docs/missing-citations.txt", "one\tx\ntwo\ty\n");
    put(&dir, "docs/bibliography/first-gaps.txt", "one\ntwo\n");
    fails(&dir, "one: is complete");
}

#[test]
fn given_a_gap_name_not_in_first_gaps_when_the_check_runs_then_it_fails() {
    let dir = sample("firstgaps");
    put(&dir, "docs/bibliography/first-gaps.txt", "");
    fails(&dir, "two: not in docs/bibliography/first-gaps.txt");
}

#[test]
fn given_a_name_not_in_src_when_the_check_runs_then_it_fails() {
    let dir = sample("nosrc");
    put(&dir, "docs/missing-citations.txt", "two\tx\nghost\tx\n");
    put(&dir, "docs/bibliography/first-gaps.txt", "two\nghost\n");
    fails(
        &dir,
        "ghost: in docs/missing-citations.txt but not a public function",
    );
}

#[test]
fn given_a_ref_to_an_unknown_work_when_the_check_runs_then_it_fails() {
    let dir = sample("nowork");
    put(
        &dir,
        "docs/bibliography/functions.toml",
        &FUNCS.replace(
            "ref1973\", locator = \"missing\", read = \"none\", role = \"see-also",
            "nobody\", locator = \"missing\", read = \"none\", role = \"see-also",
        ),
    );
    fails(&dir, "names work 'nobody'");
}

#[test]
fn given_a_via_ref_without_via_when_the_check_runs_then_it_fails() {
    let dir = sample("novia");
    put(
        &dir,
        "docs/bibliography/functions.toml",
        &FUNCS.replace(
            "locator = \"missing\", read = \"none\", role = \"formula\"",
            "locator = \"p. 3\", read = \"via\", role = \"formula\"",
        ),
    );
    fails(&dir, "two: read via needs `via`");
}

#[test]
fn given_a_missing_heading_when_the_check_runs_then_it_fails() {
    let dir = sample("noheading");
    put(
        &dir,
        "docs/methods/a.md",
        "# Methods\n\n## one\n\nDefinition: x.\n",
    );
    fails(&dir, "two: heading #two is missing");
}

#[test]
fn given_a_direct_ref_without_locator_when_the_check_runs_then_it_fails() {
    let dir = sample("nolocator");
    put(
        &dir,
        "docs/bibliography/functions.toml",
        &FUNCS.replace(
            "locator = \"missing\", read = \"none\", role = \"formula\"",
            "locator = \"missing\", read = \"direct\", role = \"formula\"",
        ),
    );
    fails(&dir, "two: a direct or via ref to ref1973 needs a locator");
}

#[test]
fn given_a_made_file_that_differs_when_the_check_runs_then_it_writes_it_and_passes() {
    let dir = sample("written");
    put(&dir, "docs/bibliography/works.bib", "changed\n");
    let (code, err) = run(&dir, "--check");
    assert_eq!((code, err.as_str()), (0, ""));
    let bib = fs::read_to_string(dir.join("docs/bibliography/works.bib")).unwrap();
    assert!(bib.contains("@article{ref1973"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn given_a_spec_citation_that_says_more_than_the_register_when_the_check_runs_then_it_fails() {
    let dir = sample("spec");
    put(
        &dir,
        "spec/a.yaml",
        "citations:\n  - source: \"x\"\n    work: ref1973\n    locator: \"p. 1\"\n    read: direct\n",
    );
    fails(&dir, "says read: direct but the register says less");
}
