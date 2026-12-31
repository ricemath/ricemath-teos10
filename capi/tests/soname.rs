//! Linux only: the shared library has the SONAME lib<name>.so, and a program linked with its full path needs only the short name.
//! On musl (Alpine) and on a cross-built target the shared library may not exist; then the tests print one line and end.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_teos10_capi.so";

type TestResult = Result<(), String>;

/// The folders that may hold the built library, in search order: the folder of this test binary
/// (with the target triple folder when there is one), then `CARGO_TARGET_DIR` or `target/` of the workspace.
fn library_folders() -> Vec<PathBuf> {
    let mut bases = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        bases.extend(exe.ancestors().map(Path::to_path_buf));
    }
    if let Some(dir) = std::env::var_os("CARGO_TARGET_DIR") {
        bases.push(PathBuf::from(dir));
    }
    bases.push(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target"),
    );
    let mut folders = Vec::new();
    for base in bases {
        for profile in ["release", "debug"] {
            folders.push(base.join(profile));
        }
        folders.push(base);
    }
    folders
}

/// True when this test binary is built for a target triple folder (`target/<triple>/...`), which is a
/// cross build, or when the C library is built for musl. Only then may a missing library skip the test.
fn may_skip_when_missing() -> bool {
    if cfg!(target_env = "musl") {
        return true;
    }
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    exe.ancestors().any(|dir| {
        let triple = dir.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let under_target = dir
            .parent()
            .and_then(|p| p.file_name())
            .is_some_and(|n| n == "target");
        under_target && triple.matches('-').count() >= 2
    })
}

/// Finds the built shared library. Returns None (after one line of output) when the library is missing
/// on musl or on a cross-built target; any other missing library is an error.
/// Run `cargo build --release -p ricemath-teos10-capi` first; the CI jobs do that.
fn shared_library() -> Result<Option<PathBuf>, String> {
    for dir in library_folders() {
        let lib = dir.join(SHORT);
        if lib.is_file() {
            return Ok(Some(lib));
        }
    }
    if may_skip_when_missing() {
        use std::io::Write;
        let _ = writeln!(
            std::io::stdout(),
            "SKIP: {SHORT} is not built on this musl or cross-built system; soname tests not run"
        );
        return Ok(None);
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
    let Some(lib) = shared_library()? else {
        return Ok(());
    };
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
    let Some(lib) = shared_library()? else {
        return Ok(());
    };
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
