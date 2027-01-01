//! Language gap lists shrink independently and merge without conflicts.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn tree(name: &str) -> Option<PathBuf> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools");
    if !source.is_dir() {
        println!("SKIPPED: language gap test needs tools/");
        return None;
    }
    let tool = source.join("check_language_functions.py");
    if !tool.is_file() || Command::new("python3").arg("--version").output().is_err() {
        println!("SKIPPED: language gap test needs the checker and python3");
        return None;
    }
    let root = std::env::temp_dir().join(format!("rm_language_gaps_{name}_{}", std::process::id()));
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::copy(tool, root.join("tools/check_language_functions.py")).unwrap();
    put(
        &root,
        "capi/include/demo.h",
        "int rm_demo_alpha(void);\nint rm_demo_beta(void);\nint rm_demo_gamma(void);\n",
    );
    put(&root, "go/api.go", "beta gamma\n");
    put(&root, "java/Api.java", "beta gamma\n");
    Some(root)
}

fn put(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn run(root: &Path, args: &[&str]) -> (bool, String) {
    let output = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/check_language_functions.py"))
        .args(args)
        .output()
        .unwrap();
    (
        output.status.success(),
        String::from_utf8_lossy(&[output.stdout, output.stderr].concat()).into_owned(),
    )
}

fn good(root: &Path, args: &[&str]) {
    let (ok, text) = run(root, args);
    assert!(ok, "{text}");
}

#[test]
fn same_function_has_independent_files_and_writes_only_shrink() {
    let Some(root) = tree("shrink") else { return };
    good(&root, &["--write"]);
    let go = root.join("tools/language_gaps/go.txt");
    let java = root.join("tools/language_gaps/java.txt");
    assert!(fs::read_to_string(&go).unwrap().ends_with("\nalpha\n"));
    let java_bytes = fs::read(&java).unwrap();
    put(&root, "go/api.go", "alpha beta\n");
    let (ok, text) = run(&root, &[]);
    assert!(
        !ok && text.contains("go: alpha is there: run --write"),
        "{text}"
    );
    let (ok, text) = run(&root, &["--write"]);
    assert!(!ok && text.contains("go: gamma is absent"), "{text}");
    assert!(!go.exists(), "an empty gap list must be removed");
    assert_eq!(fs::read(&java).unwrap(), java_bytes);
    let (ok, text) = run(&root, &["--write"]);
    assert!(!ok && text.contains("go: gamma is absent"), "{text}");
    assert!(!go.exists(), "a missing language file must not regain gaps");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn grouped_names_keep_other_lines_and_unchanged_files() {
    let Some(root) = tree("groups") else { return };
    put(
        &root,
        "capi/include/demo.h",
        "int rm_demo_alpha_one(void);\nint rm_demo_alpha_two(void);\nint rm_demo_beta(void);\n",
    );
    put(&root, "go/api.go", "\n");
    put(&root, "java/Api.java", "\n");
    good(&root, &["--write"]);
    let go = root.join("tools/language_gaps/go.txt");
    let text = fs::read_to_string(&go).unwrap();
    assert!(text.ends_with("alpha_one alpha_two\nbeta\n"));
    let java = root.join("tools/language_gaps/java.txt");
    let modified = fs::metadata(&java).unwrap().modified().unwrap();
    put(&root, "go/api.go", "alpha_one\n");
    good(&root, &["--write"]);
    assert_eq!(
        fs::read_to_string(&go).unwrap(),
        text.replace("alpha_one ", "")
    );
    assert_eq!(fs::metadata(&java).unwrap().modified().unwrap(), modified);
    // Single-name lines and comments remain readable without regrouping on a shrinking write.
    put(
        &root,
        "tools/language_gaps/go.txt",
        "# custom\nalpha_two\n\nbeta\n",
    );
    put(&root, "go/api.go", "alpha_one alpha_two\n");
    good(&root, &["--write"]);
    assert_eq!(fs::read_to_string(&go).unwrap(), "# custom\n\nbeta\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_wrong_filename_and_old_shared_list() {
    let Some(root) = tree("invalid") else { return };
    put(&root, "tools/language_gaps/wrong.txt", "alpha\n");
    for args in [&[][..], &["--write"]] {
        let (ok, text) = run(&root, args);
        assert!(!ok && text.contains("wrong.txt"), "{text}");
    }
    fs::remove_file(root.join("tools/language_gaps/wrong.txt")).unwrap();
    put(&root, "tools/language_gaps.txt", "alpha: go java\n");
    for args in [&[][..], &["--write"]] {
        let (ok, text) = run(&root, args);
        assert!(
            !ok && text.contains("git rm tools/language_gaps.txt")
                && text.contains("python3 -I tools/check_language_functions.py --write"),
            "{text}"
        );
    }
    fs::remove_dir_all(root).unwrap();
}

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "user.name=Gap Test",
            "-c",
            "user.email=gap@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn different_languages_remove_same_function_and_merge() {
    let Some(root) = tree("merge") else { return };
    if Command::new("git").arg("--version").output().is_err() {
        println!("SKIPPED: merge regression needs git");
        fs::remove_dir_all(root).unwrap();
        return;
    }
    good(&root, &["--write"]);
    git(&root, &["init", "-q"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-qm", "initial gaps"]);
    git(&root, &["checkout", "-qb", "gap-go"]);
    put(&root, "go/api.go", "alpha beta gamma\n");
    good(&root, &["--write"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-qm", "complete go alpha"]);
    git(&root, &["checkout", "-qb", "gap-java", "HEAD~1"]);
    put(&root, "java/Api.java", "alpha beta gamma\n");
    good(&root, &["--write"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-qm", "complete java alpha"]);
    git(&root, &["merge", "--no-edit", "gap-go"]);
    assert!(!root.join("tools/language_gaps/go.txt").exists());
    assert!(!root.join("tools/language_gaps/java.txt").exists());
    good(&root, &[]);
    fs::remove_dir_all(root).unwrap();
}
