//! Linux only: the shared library has the SONAME lib<name>.so, and a program linked with its full path needs only the short name.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_teos10_capi.so";

type TestResult = Result<(), String>;

/// Finds the built shared library in the target folder of this build (debug or release).
/// Run `cargo build --release -p ricemath-teos10-capi` first; the gate does that.
fn shared_library() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("test binary path: {e}"))?;
    for dir in exe.ancestors() {
        for profile in ["release", "debug"] {
            let lib = dir.join(profile).join(SHORT);
            if lib.is_file() {
                return Ok(lib);
            }
        }
    }
    Err(format!(
        "shared library {SHORT} not built; run cargo build --release -p ricemath-teos10-capi"
    ))
}

fn readelf_dynamic(path: &Path) -> Result<String, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .map_err(|e| format!("run readelf: {e}"))?;
    if !out.status.success() {
        return Err(format!("readelf failed on {}", path.display()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn tagged_names(text: &str, tag: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.contains(tag))
        .filter_map(|l| l.split('[').nth(1)?.split(']').next().map(str::to_owned))
        .collect()
}

#[test]
fn shared_library_has_soname() -> TestResult {
    let lib = shared_library()?;
    let text = readelf_dynamic(&lib)?;
    let soname = tagged_names(&text, "(SONAME)");
    if soname.len() == 1 && soname[0] == SHORT {
        Ok(())
    } else {
        Err(format!("SONAME is {soname:?}, want {SHORT}"))
    }
}

#[test]
fn program_linked_by_full_path_needs_short_name() -> TestResult {
    let lib = shared_library()?;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let src = root.join("capi/tests/smoke.c");
    let out_dir = std::env::temp_dir().join(format!("soname-{}", std::process::id()));
    std::fs::create_dir_all(&out_dir).map_err(|e| format!("make folder: {e}"))?;
    let exe = out_dir.join("smoke-full-path");
    let status = Command::new("cc")
        .args(["-std=c99", "-I"])
        .arg(root.join("capi/include"))
        .arg(&src)
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .status()
        .map_err(|e| format!("run cc: {e}"))?;
    let result = if status.success() {
        let needed = readelf_dynamic(&exe).map(|t| tagged_names(&t, "(NEEDED)"));
        needed.and_then(|names| {
            if names.iter().any(|n| n == SHORT) {
                if names.iter().any(|n| n.contains('/')) {
                    Err(format!("NEEDED has a path: {names:?}"))
                } else {
                    Ok(())
                }
            } else {
                Err(format!("NEEDED is {names:?}"))
            }
        })
    } else {
        Err("link with full path failed".to_owned())
    };
    let _ = std::fs::remove_dir_all(&out_dir);
    result
}
