//! Proves that every step of the release workflow that runs `maturin build` stages the licence
//! files first, and that every job that builds wheels checks them before its upload. A changed
//! copy of the workflow text (a step without the call) is refused.

use std::fs;
use std::path::PathBuf;

const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";
const BUILD: &str = "maturin build";
const UPLOAD: &str = "upload-artifact";

// The unpacked crate package has no workflows (they are not in the package), so these tests run
// only in the repository, where the gate and `cargo test` see the real file.
fn workflow_text() -> Option<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/wheels.yml");
    if !path.is_file() {
        eprintln!("no repository workflows here (packaged crate): skipped");
        return None;
    }
    Some(fs::read_to_string(path).expect("read .github/workflows/wheels.yml"))
}

// A step starts at a line with six spaces, then "- ", under a job's "steps:" list.
fn step_blocks(text: &str) -> Vec<String> {
    let mut blocks: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.starts_with("      - ") {
            blocks.push(String::new());
        }
        if let Some(block) = blocks.last_mut() {
            block.push_str(line);
            block.push('\n');
        }
    }
    blocks
}

// A job starts at a line with exactly two spaces, then a name and a colon.
fn job_blocks(text: &str) -> Vec<String> {
    let mut blocks: Vec<String> = Vec::new();
    for line in text.lines() {
        let is_job = line.len() > 2
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':');
        if is_job {
            blocks.push(String::new());
        }
        if let Some(block) = blocks.last_mut() {
            block.push_str(line);
            block.push('\n');
        }
    }
    blocks
}

// Returns the problems of the workflow text; an empty list means every rule holds.
fn licence_errors(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for step in step_blocks(text) {
        if let Some(build) = step.find(BUILD) {
            match step.find(STAGE) {
                Some(stage) if stage < build => {}
                _ => errors.push(format!(
                    "step runs `{BUILD}` without `{STAGE}` first:\n{step}"
                )),
            }
        }
    }
    for job in job_blocks(text) {
        let Some(build) = job.find(BUILD) else {
            continue;
        };
        match job.find(CHECK) {
            Some(check) if check > build => {
                if let Some(upload) = job.find(UPLOAD) {
                    if upload < check {
                        errors.push(format!("wheel job uploads before `{CHECK}`:\n{job}"));
                    }
                }
            }
            _ => errors.push(format!(
                "wheel job has no `{CHECK}` after its build:\n{job}"
            )),
        }
    }
    errors
}

#[test]
fn release_workflow_stages_and_checks_the_licences() {
    let Some(text) = workflow_text() else {
        return;
    };
    let errors = licence_errors(&text);
    assert!(errors.is_empty(), "{}", errors.join("\n---\n"));
}

#[test]
fn a_build_step_without_the_stage_call_is_refused() {
    let Some(text) = workflow_text() else {
        return;
    };
    let changed = text.replace(&format!("bash {STAGE}"), "true");
    let errors = licence_errors(&changed);
    assert!(
        !errors.is_empty(),
        "a workflow with no stage call must be refused"
    );
    assert!(errors.iter().any(|e| e.contains(STAGE)));
}

#[test]
fn a_wheel_job_without_the_check_is_refused() {
    let Some(text) = workflow_text() else {
        return;
    };
    let changed = text.replace(CHECK, "tools/python/check_wheel_licence.py");
    let errors = licence_errors(&changed);
    assert!(
        !errors.is_empty(),
        "a wheel job with no check call must be refused"
    );
    assert!(
        errors
            .iter()
            .any(|e| e.contains("no `tools/python/check_wheel_licences.py`"))
    );
}

#[test]
fn a_step_that_stages_after_the_build_is_refused() {
    let text = "jobs:\n  wheels:\n    steps:\n      - name: build\n        run: |\n          python -m maturin build\n          bash tools/python/stage_licences.sh\n";
    let errors = licence_errors(text);
    assert_eq!(
        errors.len(),
        2,
        "stage after build and missing check: {errors:?}"
    );
}
