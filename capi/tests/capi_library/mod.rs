//! Build the C library of capi/ into <repository>/target/capi-tests and return its path there.

use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult<T> = Result<T, Box<dyn core::error::Error>>;

/// Build the capi package with its own target folder and return the static library.
///
/// The place of the library does not depend on the environment: the target folder is always
/// `<root>/target/capi-tests`, and `CARGO_BUILD_TARGET` is removed from the environment of the
/// build. A failed build is an error, so a test that needs the library fails with the build text.
pub(crate) fn build(root: &Path) -> TestResult<PathBuf> {
    let target = root.join("target").join("capi-tests");
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .current_dir(root)
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-teos10-capi",
            "--target-dir",
        ])
        .arg(&target)
        .env_remove("CARGO_BUILD_TARGET")
        .output()?;
    if !out.status.success() {
        return Err(format!(
            "cargo build of the C library failed: {}",
            String::from_utf8_lossy(&out.stderr)
        )
        .into());
    }
    let lib = target.join("release").join("libricemath_teos10_capi.a");
    if !lib.exists() {
        return Err(format!("no {} after the build", lib.display()).into());
    }
    Ok(lib)
}
