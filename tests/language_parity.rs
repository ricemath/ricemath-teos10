//! Regression tests for independent language gap files and strict coverage checks.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn Error>>;
const HEADER: &str = "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

#[derive(Debug)]
struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Result<Option<Self>, Box<dyn Error>> {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
        if !source.is_file() {
            assert!(!Path::new(env!("CARGO_MANIFEST_DIR")).join(".git").exists());
            return Ok(None);
        }
        let tree = Self(std::env::temp_dir().join(format!(
            "teos10_language_gaps_{name}_{}", std::process::id()
        )));
        fs::create_dir_all(tree.0.join("tools"))?;
        fs::copy(source, tree.0.join("tools/check_language_functions.py"))?;
        tree.write("capi/include/example.h", "void rm_example_alpha(void);\nvoid rm_example_beta(void);\n")?;
        tree.write("go/api.go", "package example\n")?;
        tree.write("java/Api.java", "class Api {}\n")?;
        Ok(Some(tree))
    }

    fn write(&self, path: &str, text: &str) -> TestResult {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().ok_or("path has no parent")?)?;
        fs::write(path, text)?;
        Ok(())
    }

    fn run(&self, args: &[&str]) -> Result<Output, Box<dyn Error>> {
        Ok(Command::new("python3").arg("-I")
            .arg(self.0.join("tools/check_language_functions.py")).args(args).output()?)
    }

    fn git(&self, args: &[&str]) -> TestResult {
        let out = Command::new("git").arg("-C").arg(&self.0)
            .args(["-c", "user.name=Gap test", "-c", "user.email=gap@example.invalid",
                "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"])
            .args(args).output()?;
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        Ok(())
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn good(out: &Output) {
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn two_languages_get_sorted_separate_files() -> TestResult {
    // Given two languages missing the same functions, when initialized, then each has its own list.
    let Some(tree) = Tree::new("separate")? else { return Ok(()) };
    good(&tree.run(&["--write"])?);
    for language in ["go", "java"] {
        assert_eq!(fs::read_to_string(tree.0.join(format!("tools/language_gaps/{language}.txt")))?,
            format!("{HEADER}alpha\nbeta\n"));
    }
    good(&tree.run(&[])?);
    Ok(())
}

#[test]
fn completed_function_changes_only_its_language_file() -> TestResult {
    // Given existing lists, when Go gains alpha, then it is reported and only Go's list changes.
    let Some(tree) = Tree::new("isolated")? else { return Ok(()) };
    good(&tree.run(&["--write"])?);
    let other = tree.0.join("tools/language_gaps/java.txt");
    tree.write("tools/language_gaps/java.txt", &format!("{HEADER}# preserve bytes\nalpha\nbeta\n"))?;
    let bytes = fs::read(&other)?;
    let modified = fs::metadata(&other)?.modified()?;
    tree.write("go/api.go", "package example\nfunc Alpha() {}\n")?;
    let out = tree.run(&[])?;
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("go: alpha is there: run --write"));
    good(&tree.run(&["--write"])?);
    assert_eq!(fs::read_to_string(tree.0.join("tools/language_gaps/go.txt"))?, format!("{HEADER}beta\n"));
    assert_eq!(fs::read(&other)?, bytes);
    assert_eq!(fs::metadata(&other)?.modified()?, modified);
    tree.write("go/api.go", "package example\nfunc Alpha() {}\nfunc Beta() {}\n")?;
    good(&tree.run(&["--write"])?);
    assert!(!tree.0.join("tools/language_gaps/go.txt").exists());
    good(&tree.run(&["--write"])?);
    assert!(!tree.0.join("tools/language_gaps/go.txt").exists());
    Ok(())
}

#[test]
fn write_never_adds_a_gap_to_an_existing_folder() -> TestResult {
    // Given initialized lists, when new gaps appear, then write refuses to add their names or files.
    let Some(tree) = Tree::new("shrink")? else { return Ok(()) };
    tree.write("go/api.go", "package example\nfunc Alpha() {}\nfunc Beta() {}\n")?;
    good(&tree.run(&["--write"])?);
    tree.write("go/api.go", "package example\n")?;
    tree.write("capi/include/example.h", "void rm_example_alpha(void);\nvoid rm_example_beta(void);\nvoid rm_example_gamma(void);\n")?;
    let before = fs::read(tree.0.join("tools/language_gaps/java.txt"))?;
    let out = tree.run(&["--write"])?;
    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("go: alpha is absent") && text.contains("java: gamma is absent"));
    assert!(!tree.0.join("tools/language_gaps/go.txt").exists());
    assert_eq!(fs::read(tree.0.join("tools/language_gaps/java.txt"))?, before);
    Ok(())
}

#[test]
fn wrong_filename_and_legacy_file_are_errors_before_writes() -> TestResult {
    // Given invalid storage, when checking or writing, then reject it with recovery instructions.
    for filename in ["unknown.txt", "go.csv"] {
        let Some(tree) = Tree::new(filename)? else { return Ok(()) };
        tree.write(&format!("tools/language_gaps/{filename}"), "alpha\n")?;
        for args in [&[][..], &["--write"][..]] {
            let out = tree.run(args)?;
            assert!(!out.status.success());
            assert!(String::from_utf8_lossy(&out.stderr).contains(filename));
        }
        assert!(!tree.0.join("tools/language_gaps/java.txt").exists());
    }
    let Some(tree) = Tree::new("legacy")? else { return Ok(()) };
    tree.write("tools/language_gaps.txt", "alpha: go java\n")?;
    for args in [&[][..], &["--write"][..]] {
        let out = tree.run(args)?;
        assert!(!out.status.success());
        let text = String::from_utf8_lossy(&out.stderr);
        assert!(text.contains("git rm tools/language_gaps.txt"));
        assert!(text.contains("python3 -I tools/check_language_functions.py --write"));
    }
    assert!(!tree.0.join("tools/language_gaps").exists());
    Ok(())
}

#[test]
fn exception_checks_remain_strict() -> TestResult {
    // Given forbidden or unnecessary exceptions, when checking, then preserve the original errors.
    let Some(tree) = Tree::new("exceptions")? else { return Ok(()) };
    good(&tree.run(&["--write"])?);
    tree.write("docs/language-coverage.md", "| go | alpha | later |\n| java | unknown | technical reason |\n")?;
    let out = tree.run(&[])?;
    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("go: alpha: this is no reason: later"));
    assert!(text.contains("java: unknown: the exception is not necessary"));
    Ok(())
}

#[test]
fn different_languages_finishing_same_function_merge_cleanly() -> TestResult {
    // Given two independent language changes, when Git merges them, then both removals survive.
    if Command::new("git").arg("--version").output().is_err() { return Ok(()) }
    let Some(tree) = Tree::new("merge")? else { return Ok(()) };
    good(&tree.run(&["--write"])?);
    tree.git(&["init", "-q"])?;
    tree.git(&["add", "."])?;
    tree.git(&["commit", "-qm", "Initial lists"])?;
    tree.git(&["checkout", "-qb", "first"])?;
    tree.write("go/api.go", "package example\nfunc Alpha() {}\n")?;
    good(&tree.run(&["--write"])?);
    tree.git(&["add", "."])?;
    tree.git(&["commit", "-qm", "Complete one language"])?;
    tree.git(&["checkout", "-qb", "second", "HEAD~1"])?;
    tree.write("java/Api.java", "class Api { void alpha() {} }\n")?;
    good(&tree.run(&["--write"])?);
    tree.git(&["add", "."])?;
    tree.git(&["commit", "-qm", "Complete another language"])?;
    tree.git(&["merge", "--no-edit", "first"])?;
    for language in ["go", "java"] {
        assert_eq!(fs::read_to_string(tree.0.join(format!("tools/language_gaps/{language}.txt")))?, format!("{HEADER}beta\n"));
    }
    good(&tree.run(&[])?);
    Ok(())
}
