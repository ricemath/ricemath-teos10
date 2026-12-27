//! Proves that the source package build carries the licence files once, and that no workflow job
//! runs `maturin sdist` directly (`tools/python/build_sdist.sh` is the only way to build it).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LICENCE_FILES: [&str; 3] = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"];

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

// The unpacked crate package has no build tooling or workflows (they are not in the package), so
// these tests run only in the repository, where the gate and `cargo test` see the real files.
fn repo_tree_present() -> bool {
    let present = repo_root().join("tools/python/build_sdist.sh").is_file();
    if !present {
        eprintln!("no repository tree here (packaged crate): skipped");
    }
    present
}

// Given the three licence copies are in python/, when the script builds the source package,
// then it exits 0, the archive has each file once at its root, and the copies are back afterwards.
#[test]
fn build_sdist_script_keeps_copies_out_of_the_archive_and_restores_them() {
    if !repo_tree_present() {
        return;
    }
    let root = repo_root();
    let python = root.join("python");
    let work = std::env::temp_dir().join(format!("build-sdist-test-{}", std::process::id()));
    let out = work.join("out");
    fs::create_dir_all(&work).expect("create temp work folder");

    // Put the copies in python/ as the gate and the workflow did before the script existed.
    let mut created_notice = false;
    for name in LICENCE_FILES {
        if name == "NOTICE" && !python.join(name).exists() {
            created_notice = true;
        }
        fs::copy(root.join(name), python.join(name)).expect("copy licence file into python/");
    }

    let status = Command::new("bash")
        .arg(root.join("tools/python/build_sdist.sh"))
        .arg(&out)
        .current_dir(&root)
        .status()
        .expect("run build_sdist.sh");

    // The copies must be back, byte for byte, even when the build ran.
    for name in LICENCE_FILES {
        let copy = fs::read(python.join(name));
        let original = fs::read(root.join(name)).expect("read root licence file");
        assert_eq!(
            copy.expect("copy is back in python/"),
            original,
            "{name} restored"
        );
    }
    if created_notice {
        fs::remove_file(python.join("NOTICE")).expect("remove test NOTICE copy");
    }

    assert!(status.success(), "build_sdist.sh exits 0");

    let archive = fs::read_dir(&out)
        .expect("read output folder")
        .map(|entry| entry.expect("output entry").path())
        .find(|path| path.to_string_lossy().ends_with(".tar.gz"))
        .expect("source package archive exists");
    let listing = Command::new("tar")
        .arg("-tzf")
        .arg(&archive)
        .output()
        .expect("list archive");
    assert!(listing.status.success(), "tar lists the archive");
    let names: Vec<String> = String::from_utf8_lossy(&listing.stdout)
        .lines()
        .map(|line| line.trim_end_matches('/').to_string())
        .collect();

    for name in LICENCE_FILES {
        let count = root_entry_count(&names, name);
        assert_eq!(
            count, 1,
            "{name} appears once at the archive root, found {count}"
        );
    }

    let _ = fs::remove_dir_all(&work);
}

// Counts archive entries that are `<top folder>/<name>`, that is the file at the root of the package.
fn root_entry_count(names: &[String], name: &str) -> usize {
    names
        .iter()
        .filter(|entry| {
            let mut parts = entry.splitn(2, '/');
            let top = parts.next().unwrap_or("");
            !top.is_empty() && parts.next() == Some(name)
        })
        .count()
}

// Given the workflow files, when any job builds the source package,
// then it calls tools/python/build_sdist.sh and no line runs `maturin sdist` directly.
#[test]
fn no_workflow_job_runs_maturin_sdist_directly() {
    if !repo_tree_present() {
        return;
    }
    let dir = repo_root().join(".github/workflows");
    let mut checked = 0;
    for entry in fs::read_dir(&dir).expect("read workflows folder") {
        let path = entry.expect("workflow entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        checked += 1;
        let text = fs::read_to_string(&path).expect("read workflow file");
        for (number, line) in text.lines().enumerate() {
            let code = line.trim_start();
            if code.starts_with('#') {
                continue;
            }
            assert!(
                !code.contains("maturin sdist"),
                "{}:{} runs maturin sdist directly; use tools/python/build_sdist.sh",
                display(&path, &dir),
                number + 1
            );
        }
    }
    assert!(checked > 0, "at least one workflow file was read");
}

fn display(path: &Path, dir: &Path) -> String {
    path.strip_prefix(dir).unwrap_or(path).display().to_string()
}
