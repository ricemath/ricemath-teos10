//! Checks the optional C uncertainty header: layout, shared guards, note text, packaging.

use std::ffi::CStr;
use std::path::PathBuf;
use std::process::Command;

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

type R = Result<(), Box<dyn core::error::Error>>;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[cfg(unix)]
fn compile(compiler: &str, std: &str, name: &str, code: &str) -> R {
    if !tool_present(compiler, "--version") {
        return Ok(());
    }
    let dir = std::env::temp_dir().join(format!("uncertain_abi_{}_{name}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let ext = if compiler == "cc" { "c" } else { "cpp" };
    let src = dir.join(format!("{name}.{ext}"));
    std::fs::write(&src, code)?;
    let out = Command::new(compiler)
        .args([
            std,
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-fsyntax-only",
            "-I",
        ])
        .arg(root().join("capi/include"))
        .arg(&src)
        .output()?;
    assert!(
        out.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    std::fs::remove_dir_all(&dir)?;
    Ok(())
}

fn note(n: i32) -> String {
    // SAFETY: the function returns a static NUL-terminated string.
    unsafe { CStr::from_ptr(ricemath_teos10_capi::rm_teos10_note_text(n)) }
        .to_string_lossy()
        .into_owned()
}

#[test]
fn plain_header_is_generated_and_unchanged() -> R {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let out = Command::new("python3")
        .args(["-I", "tools/gen_capi.py", "--check"])
        .current_dir(root())
        .output()?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let plain = std::fs::read_to_string(root().join("capi/include/ricemath_teos10.h"))?;
    assert!(!plain.contains("rm_measured") && !plain.contains("note_text"));
    Ok(())
}

#[cfg(unix)]
#[test]
fn frozen_layouts() -> R {
    let code = r#"#include <stddef.h>
#include "ricemath_teos10_uncertain.h"
#define CHECK(n, c) typedef char n[(c) ? 1 : -1]
CHECK(a1, sizeof(rm_measured) == 16 && offsetof(rm_measured, std_dev) == 8);
CHECK(a2, sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16);
CHECK(a3, sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4);
CHECK(a4, sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8);
CHECK(a5, offsetof(rm_measured, value) == 0 && offsetof(rm_measured_out_f32, value) == 0);
int main(void) { return 0; }
"#;
    compile("cc", "-std=c99", "layout", code)?;
    Ok(())
}

#[cfg(unix)]
#[test]
fn shared_guards_either_order() -> R {
    let other = r"#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
";
    let ours = "#include \"ricemath_teos10_uncertain.h\"\n";
    for (compiler, std) in [("cc", "-std=c99"), ("c++", "-std=c++11")] {
        for first in [true, false] {
            let (a, b) = if first { (ours, other) } else { (other, ours) };
            let code = format!(
                "#include <stdint.h>\n{a}{b}\nint main(void) {{ rm_measured m = {{1.0, 2.0}}; (void)m; return 0; }}\n"
            );
            compile(compiler, std, "shared", &code)?;
        }
    }
    Ok(())
}

#[test]
fn note_text_decodes() {
    assert_eq!(note(0), "no note");
    assert_eq!(note(1), "near_limit");
    assert_eq!(note(2), "unavailable");
    assert_eq!(note(1 + 256 * 3), "near_limit: input 2");
    assert_eq!(note(2 + 256), "unavailable: input 0");
    assert_eq!(note(2 + 256 * 40), "unavailable: input above 9");
    assert_eq!(note(77), "unknown note");
    assert_eq!(note(-1), "unknown note");
}

#[test]
fn new_error_numbers_and_packaging() -> R {
    assert_ne!(
        ricemath_teos10_capi::RM_TEOS10_INVALID_STD_DEV,
        ricemath_teos10_capi::RM_TEOS10_UNKNOWN_ERROR
    );
    assert_eq!(ricemath_teos10_capi::RM_TEOS10_STD_DEV_UNAVAILABLE, 8);
    let header = root().join("capi/include/ricemath_teos10_uncertain.h");
    let workflow = root().join(".github/workflows/c-release.yml");
    if !header.is_file() || !workflow.is_file() {
        return Ok(());
    }
    let h = std::fs::read_to_string(header)?;
    assert!(h.contains("#define RM_TEOS10_INVALID_STD_DEV 7"));
    assert!(h.contains("#define RM_TEOS10_STD_DEV_UNAVAILABLE 8"));
    let w = std::fs::read_to_string(workflow)?;
    assert!(w.contains("cp capi/include/*.h \"$package/include/\""));
    assert!(w.contains("grep -q \"include/$LIB_UNCERTAIN_HEADER\" listing.txt"));
    Ok(())
}
