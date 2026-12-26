//! Checks that release-ci.yml tests the crate package as a user gets it, in the jobs native,
//! musl (Alpine) and emulated, and that `.github/cross.toml` has one table for each target.
#![cfg(test)]

use std::fs;
use std::path::PathBuf;

fn read(rel: &str) -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    fs::read_to_string(root.join(rel)).unwrap_or_default()
}

/// The text of one job: from its `  name:` line to the next job or the end.
fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    let Some(start) = text.find(&head) else {
        return "";
    };
    let body = &text[start + head.len()..];
    let end = body
        .lines()
        .skip(1)
        .scan(0usize, |pos, line| {
            let at = *pos;
            *pos += line.len() + 1;
            Some((at, line))
        })
        .find(|(_, l)| l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':'))
        .map_or(body.len(), |(at, _)| at + 1);
    &body[..end]
}

fn check(text: &str) -> Result<(), String> {
    let need = |job_name: &str, parts: &[&str]| -> Result<(), String> {
        let j = job(text, job_name);
        if j.is_empty() {
            return Err(format!("no job {job_name}"));
        }
        for p in parts {
            if !j.contains(p) {
                return Err(format!("job {job_name} lacks `{p}`"));
            }
        }
        Ok(())
    };
    let common = [
        "cargo package --no-verify --allow-dirty --locked",
        "patch.crates-io.ricemath-core.path=",
        "--exclude \"$LIB_CRATE\"",
        "vendor/generated/num-core",
        "exactly one",
        "This copy is only for this test",
    ];
    need(
        "native",
        &[
            &common[..],
            &["cygpath -u", "cargo test --release --config"],
        ]
        .concat(),
    )?;
    need(
        "musl",
        &[
            &common[..],
            &[
                "${CARGO_TARGET_DIR:-target}/package",
                "cargo test --release --config",
            ],
        ]
        .concat(),
    )?;
    need(
        "emulated",
        &[
            &common[..],
            &[
                "cross test --release --target ${{ matrix.target }} --config",
                "CROSS_CONFIG=\"$root/.github/cross.toml\"",
            ],
        ]
        .concat(),
    )
}

#[test]
fn given_release_ci_when_the_jobs_are_read_then_each_tests_the_unpacked_package() {
    assert_eq!(check(&read(".github/workflows/release-ci.yml")), Ok(()));
}

#[test]
fn given_the_ci_template_copy_when_it_is_read_then_it_has_the_same_package_test() {
    let text = read("docs/sources/ci-template/release-ci.yml");
    if !text.is_empty() {
        assert_eq!(check(&text), Ok(()));
    }
}

#[test]
fn given_a_job_without_the_package_test_when_checked_then_it_fails() {
    let text = "\n  native:\n    steps:\n      - run: cargo test\n  musl:\n    x: 1\n";
    assert!(check(text).is_err());
}

#[test]
fn given_cross_toml_when_it_is_read_then_each_target_has_a_table() {
    let toml = read(".github/cross.toml");
    let workflow = read(".github/workflows/release-ci.yml");
    let targets: Vec<&str> = workflow
        .lines()
        .filter_map(|l| l.trim().strip_prefix("- "))
        .filter(|t| t.ends_with("-linux-gnu") || t.ends_with("-linux-gnueabihf"))
        .collect();
    assert_eq!(targets.len(), 5);
    for t in targets {
        let table = format!("[target.{t}]");
        let at = toml.find(&table);
        assert!(at.is_some(), "no table for {t}");
        let rest = &toml[at.unwrap_or(0) + table.len()..];
        let block = rest.split('[').next().unwrap_or("");
        let native = block.contains("runner = \"native\"");
        let wants = t.starts_with("s390x") || t.starts_with("powerpc64le");
        assert_eq!(native, wants, "runner of {t}");
    }
}
