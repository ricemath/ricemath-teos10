//! Compile and run each C example of docs/c-api.md and compare its output with the page.

use std::path::{Path, PathBuf};
use std::process::Command;

struct Example {
    code: String,
    expected: String,
}

/// Remove `indent` leading spaces from each line of `lines`.
fn dedent(lines: &[&str], indent: usize) -> String {
    let mut text = String::new();
    for line in lines {
        text.push_str(line.get(indent..).unwrap_or(""));
        text.push('\n');
    }
    text
}

/// Return each ```c block with the ```text block that follows it.
fn examples(page: &str) -> Vec<Example> {
    let lines: Vec<&str> = page.lines().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let indent = lines[i].len() - lines[i].trim_start().len();
        if lines[i].trim() != "```c" {
            i += 1;
            continue;
        }
        let start = i + 1;
        let mut end = start;
        while lines[end].trim() != "```" {
            end += 1;
        }
        let mut next = end + 1;
        while lines[next].trim().is_empty() {
            next += 1;
        }
        // A c block that has no text block after it is a declaration, not an example.
        if lines[next].trim() == "```text" {
            let mut stop = next + 1;
            while lines[stop].trim() != "```" {
                stop += 1;
            }
            found.push(Example {
                code: dedent(&lines[start..end], indent),
                expected: dedent(&lines[next + 1..stop], indent),
            });
            i = stop + 1;
        } else {
            i = end + 1;
        }
    }
    found
}

fn library(root: &Path) -> PathBuf {
    for profile in ["release", "debug"] {
        let path = root.join("target").join(profile).join("libricemath_teos10_capi.a");
        if path.exists() {
            return path;
        }
    }
    panic!("no libricemath_teos10_capi.a under target/release or target/debug");
}

#[test]
fn page_examples_print_the_text_that_follows_them() {
    // Given each C example of docs/c-api.md, when it is compiled and run, then its output is the
    // text block that follows the example.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let page = std::fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    let all = examples(&page);
    // 2 quick start programs and 1 example for each of the 38 functions.
    assert_eq!(all.len(), 40, "number of examples");
    let dir = std::env::temp_dir().join(format!("c_page_examples_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let lib = library(&root);
    for (n, example) in all.iter().enumerate() {
        let source = if example.code.contains("int main") {
            example.code.clone()
        } else {
            let body: String = example.code.lines().map(|l| format!("    {l}\n")).collect();
            format!(
                "#include \"ricemath_teos10.h\"\n#include <stdio.h>\nint main(void)\n{{\n{body}    return 0;\n}}\n"
            )
        };
        let src = dir.join(format!("e{n}.c"));
        let exe = dir.join(format!("e{n}"));
        std::fs::write(&src, source).unwrap();
        let build = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root.join("capi/include"))
            .arg(&src)
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()
            .unwrap();
        assert!(
            build.status.success(),
            "example {n} does not compile: {}",
            String::from_utf8_lossy(&build.stderr)
        );
        let run = Command::new(&exe).output().unwrap();
        assert!(run.status.success(), "example {n} fails");
        assert_eq!(
            String::from_utf8_lossy(&run.stdout),
            example.expected,
            "example {n}: {}",
            example.code
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
