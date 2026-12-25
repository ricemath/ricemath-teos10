//! Compile and run each C example of docs/c-api.md and compare its output with the page.

use core::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

type TestResult<T> = Result<T, Box<dyn core::error::Error>>;

struct Example {
    code: String,
    expected: String,
}

/// Where the reader of the page is.
enum State {
    Idle,
    Code(usize, Vec<String>),
    AfterCode(String),
    Output(usize, String, Vec<String>),
}

/// Remove `indent` leading spaces from a line and end it with a newline.
fn dedent(line: &str, indent: usize) -> String {
    format!("{}\n", line.get(indent..).unwrap_or(""))
}

/// Return each ```c block with the ```text block that follows it.
fn examples(page: &str) -> Vec<Example> {
    let mut found = Vec::new();
    let mut state = State::Idle;
    for line in page.lines() {
        let indent = line.len() - line.trim_start().len();
        let fence = line.trim();
        state = match state {
            State::Code(width, mut code) => {
                if fence == "```" {
                    State::AfterCode(code.concat())
                } else {
                    code.push(dedent(line, width));
                    State::Code(width, code)
                }
            }
            State::AfterCode(code) if fence.is_empty() => State::AfterCode(code),
            // A c block that has no text block after it is a declaration, not an example.
            State::AfterCode(code) if fence == "```text" => State::Output(indent, code, Vec::new()),
            State::Output(width, code, mut out) => {
                if fence == "```" {
                    found.push(Example {
                        code,
                        expected: out.concat(),
                    });
                    State::Idle
                } else {
                    // The text block has the indent of its own fence, as the c block has.
                    out.push(dedent(line, width));
                    State::Output(width, code, out)
                }
            }
            State::Idle | State::AfterCode(_) if fence == "```c" => State::Code(indent, Vec::new()),
            State::Idle | State::AfterCode(_) => State::Idle,
        };
    }
    found
}

fn library(root: &Path) -> TestResult<PathBuf> {
    for profile in ["release", "debug"] {
        let path = root
            .join("target")
            .join(profile)
            .join("libricemath_teos10_capi.a");
        if path.exists() {
            return Ok(path);
        }
    }
    Err("no libricemath_teos10_capi.a under target/release or target/debug".into())
}

/// Return a whole program for a block that is only a list of statements.
fn program(code: &str) -> TestResult<String> {
    if code.contains("int main") {
        return Ok(code.to_string());
    }
    let mut body = String::new();
    for line in code.lines() {
        writeln!(body, "    {line}")?;
    }
    Ok(format!(
        "#include \"ricemath_teos10.h\"\n#include <stdio.h>\nint main(void)\n{{\n{body}    return 0;\n}}\n"
    ))
}

#[cfg(unix)]
#[test]
fn page_examples_print_the_text_that_follows_them() -> TestResult<()> {
    // Given each C example of docs/c-api.md, when it is compiled and run, then its output is the
    // text block that follows the example.
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("no parent folder")?
        .to_path_buf();
    let page = std::fs::read_to_string(root.join("docs/c-api.md"))?;
    let all = examples(&page);
    // 2 quick start programs, the original 38 functions, and 2 air-saturation examples.
    assert_eq!(all.len(), 43, "number of examples");
    let dir = std::env::temp_dir().join(format!("c_page_examples_{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let lib = library(&root)?;
    for (n, example) in all.iter().enumerate() {
        let src = dir.join(format!("e{n}.c"));
        let exe = dir.join(format!("e{n}"));
        std::fs::write(&src, program(&example.code)?)?;
        let build = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root.join("capi/include"))
            .arg(&src)
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()?;
        assert!(
            build.status.success(),
            "example {n} does not compile: {}",
            String::from_utf8_lossy(&build.stderr)
        );
        let run = Command::new(&exe).output()?;
        assert!(run.status.success(), "example {n} fails");
        assert_eq!(
            String::from_utf8_lossy(&run.stdout),
            example.expected,
            "example {n}: {}",
            example.code
        );
    }
    std::fs::remove_dir_all(&dir)?;
    Ok(())
}
