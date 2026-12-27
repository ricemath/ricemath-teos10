//! Linux only: the shared library has the SONAME lib<name>.so, and a program linked with its full path needs only the short name.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_teos10_capi.so";

/// Finds the built shared library in the target folder of this build (debug or release).
/// Run `cargo build --release -p ricemath-teos10-capi` first; the gate does that.
fn shared_library() -> PathBuf {
    let exe = std::env::current_exe().expect("test binary path");
    for dir in exe.ancestors() {
        for profile in ["release", "debug"] {
            let lib = dir.join(profile).join(SHORT);
            if lib.is_file() {
                return lib;
            }
        }
    }
    panic!("shared library {SHORT} not built; run cargo build --release -p ricemath-teos10-capi");
}

fn needed(path: &Path) -> Vec<String> {
    let out = Command::new("readelf").arg("-d").arg(path).output().expect("run readelf");
    assert!(out.status.success(), "readelf failed on {}", path.display());
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1)?.split(']').next().map(str::to_owned))
        .collect()
}

#[test]
fn shared_library_has_soname() {
    let lib = shared_library();
    let out = Command::new("readelf").arg("-d").arg(&lib).output().expect("run readelf");
    let text = String::from_utf8_lossy(&out.stdout);
    let soname = text
        .lines()
        .find(|l| l.contains("(SONAME)"))
        .and_then(|l| l.split('[').nth(1)?.split(']').next().map(str::to_owned));
    assert_eq!(soname.as_deref(), Some(SHORT));
}

#[test]
fn program_linked_by_full_path_needs_short_name() {
    let lib = shared_library();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let src = root.join("capi/tests/smoke.c");
    let out_dir = std::env::temp_dir().join(format!("soname-{}", std::process::id()));
    std::fs::create_dir_all(&out_dir).unwrap();
    let exe = out_dir.join("smoke-full-path");
    let status = Command::new("cc")
        .args(["-std=c99", "-I"])
        .arg(root.join("capi/include"))
        .arg(&src)
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .status()
        .expect("run cc");
    assert!(status.success(), "link with full path failed");
    let names = needed(&exe);
    let _ = std::fs::remove_dir_all(&out_dir);
    assert!(names.iter().any(|n| n == SHORT), "NEEDED is {names:?}");
    assert!(
        names.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {names:?}"
    );
}
