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
    release_workflow("wheels.yml")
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

// Read at runtime: the crate archive deliberately omits repository workflows.
fn release_workflow(name: &str) -> Option<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join(".github").is_dir() {
        eprintln!("no repository workflows here (packaged crate): skipped");
        return None;
    }
    Some(fs::read_to_string(root.join(".github/workflows").join(name)).expect("release workflow"))
}

// Extract only the LIB_ identifiers, retaining enough syntax to recognize definitions.
fn lib_names(text: &str) -> Vec<(&str, &str)> {
    text.match_indices("LIB_")
        .filter_map(|(start, _)| {
            let tail = text.get(start..)?;
            let end = tail
                .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
                .unwrap_or(tail.len());
            Some((tail.get(..end)?, tail.get(end..)?))
        })
        .collect()
}

fn prerequisite_errors(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let (global, jobs) = text.split_once("\njobs:\n").unwrap_or(("", text));
    for job in job_blocks(jobs) {
        let definitions: Vec<_> = lib_names(&format!("{global}\n{job}"))
            .into_iter()
            .filter(|(_, tail)| tail.starts_with(':') || tail.starts_with('='))
            .map(|(name, _)| name.to_owned())
            .collect();
        for (name, _) in lib_names(&job) {
            if !definitions.iter().any(|defined| defined == name) {
                errors.push(format!("undefined ${name}"));
            }
        }
        let mut earlier = String::new();
        for step in step_blocks(&job) {
            if step.contains("cpanm --")
                && !(earlier.contains("apt-get install -y cpanminus")
                    && earlier.contains("PERL5LIB=$HOME/perl5/lib/perl5")
                    && earlier.contains("GITHUB_ENV")
                    && earlier.contains("$HOME/perl5/bin")
                    && earlier.contains("GITHUB_PATH"))
            {
                errors.push("cpanm requires an earlier installation and Perl environment".into());
            }
            // Image builds install pytest inside the same shell script before running it.
            for (position, _) in step.match_indices("-m pytest") {
                let before = format!("{earlier}{}", step.get(..position).unwrap_or_default());
                if !before
                    .lines()
                    .any(|line| line.contains("pip install") && line.contains("pytest"))
                {
                    errors.push("pytest requires an earlier pip installation".into());
                }
            }
            let java = step.lines().any(|line| {
                let line = line.trim().strip_prefix("- ").unwrap_or(line.trim());
                let command = line.strip_prefix("run: ").unwrap_or(line);
                ["java ", "javac ", "mvn "]
                    .iter()
                    .any(|prefix| command.starts_with(prefix))
            });
            if java
                && !(earlier
                    .contains("actions/setup-java@b6effb05e454b25005698d916606bdc6ffcbf961")
                    && earlier.contains("distribution: temurin")
                    && earlier.contains("java-version: '25'"))
            {
                errors.push("Java requires an earlier pinned setup-java for Temurin 25".into());
            }
            earlier.push_str(&step);
        }
    }
    errors
}

#[test]
fn release_jobs_define_library_names_and_install_prerequisites() {
    for name in [
        "cpan.yml",
        "maven.yml",
        "release.yml",
        "npm.yml",
        "wheels.yml",
        "nuget.yml",
        "c-release.yml",
    ] {
        let Some(text) = release_workflow(name) else {
            return;
        };
        let errors = prerequisite_errors(&text);
        assert!(errors.is_empty(), "{name}: {}", errors.join("\n"));
        if name == "maven.yml" {
            assert!(
                !text.contains("select-jdk.sh"),
                "use setup-java's JAVA_HOME"
            );
            assert!(
                !text.contains("JAVA_HOME_"),
                "no architecture-specific JDK variables"
            );
        }
    }
}

#[test]
fn maven_package_checks_versions_without_using_the_event_name() {
    let Some(text) = release_workflow("maven.yml") else {
        return;
    };
    let step = step_blocks(&text)
        .into_iter()
        .find(|step| step.contains("name: Check version and package all native libraries"))
        .expect("Maven package step");
    assert!(step.contains("python3 -I java/check_version.py"));
    assert!(!step.contains("GITHUB_EVENT_NAME"));
    assert!(
        step.contains("assert len(list(Path('java/src/main/resources/native').glob('*/*'))) == 5")
    );
    assert!(step.contains("mvn -B -f java/pom.xml -DskipTests package"));
    assert!(text.contains("tags: ['v*']"));
    let (_, publish) = text.split_once("\n  publish:").expect("publish job");
    assert!(
        publish
            .contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')")
    );
    assert!(publish.contains(
        "assert os.environ['GITHUB_REF_NAME'] == 'v' + version, 'tag/POM version mismatch'"
    ));
}

#[test]
fn undefined_library_names_fail_with_the_name() {
    let text = "jobs:\n  build:\n    steps:\n      - run: echo $LIB_MISSING ${LIB_OTHER}\n";
    let errors = prerequisite_errors(text);
    assert!(errors.iter().any(|e| e == "undefined $LIB_MISSING"));
    assert!(errors.iter().any(|e| e == "undefined $LIB_OTHER"));
    assert_eq!(
        prerequisite_errors(
            "env:\n  LIB_OK: value\njobs:\n  build:\n    steps:\n      - run: echo ${LIB_OK}\n"
        ),
        Vec::<String>::new()
    );
}

#[test]
fn missing_or_late_installations_are_rejected() {
    for command in [
        "cpanm --notest Test2::V0",
        "python -m pytest",
        "javac --release 22 Test.java",
        "java Test",
        "mvn package",
    ] {
        let text = format!("jobs:\n  test:\n    steps:\n      - run: {command}\n");
        assert!(!prerequisite_errors(&text).is_empty(), "{command}");
    }
    let late = "jobs:\n  test:\n    steps:\n      - run: python -m pytest\n      - run: python -m pip install pytest\n";
    assert!(
        !prerequisite_errors(late).is_empty(),
        "late installation must fail"
    );
}

// Only execute the version-comparison prefix: network and uploads are outside this test.
#[test]
fn cpan_tag_matches_the_tarball_with_or_without_perl_prefix() {
    let Some(text) = release_workflow("cpan.yml") else {
        return;
    };
    let step = step_blocks(&text)
        .into_iter()
        .find(|step| step.contains("name: Check tag version and CPAN release"))
        .expect("CPAN version step");
    let (_, body) = step.split_once("run: |\n").expect("shell block");
    let (comparison, _) = body
        .split_once("          status=")
        .expect("version check before lookup");
    let shell = comparison
        .lines()
        .map(|line| line.strip_prefix("          ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("cpan-version-test-{}", std::process::id()));
    fs::create_dir_all(root.join("dist")).expect("test directory");
    let archive = "Math-RiceMath-Teos10-v0.2.0.tar.gz";
    fs::write(root.join("dist").join(archive), "").expect("empty archive");
    fs::write(root.join(archive), "").expect("empty local archive");
    for script in [shell.clone(), shell.replace("find dist ", "find . ")] {
        for (tag, passes) in [("v0.2.0", true), ("perl-v0.2.0", true), ("v0.2.1", false)] {
            let output = std::process::Command::new("bash")
                .args(["-eu", "-c", &script])
                .current_dir(&root)
                .env("GITHUB_REF", format!("refs/tags/{tag}"))
                .output()
                .expect("bash version comparison");
            assert_eq!(
                output.status.success(),
                passes,
                "{tag}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
    assert!(
        body.contains("Teos10-$version"),
        "MetaCPAN uses the archive version including v"
    );
    fs::remove_dir_all(root).expect("remove test directory");
}

#[test]
fn cpan_duplicate_detection_controls_the_upload() {
    let Some(text) = release_workflow("cpan.yml") else {
        return;
    };
    let steps = step_blocks(&text);
    let check = steps
        .iter()
        .find(|step| step.contains("id: release"))
        .expect("release lookup");
    assert!(check.contains("exists=true") && check.contains("exists=false"));
    for name in ["Upload to CPAN", "Install cpanm"] {
        let step = steps
            .iter()
            .rev()
            .find(|step| step.contains(&format!("name: {name}")))
            .expect("conditional publish step");
        assert!(
            step.contains("if: steps.release.outputs.exists == 'false'"),
            "{name}"
        );
    }
}

#[test]
fn prerequisite_checks_detect_removed_setup_in_real_jobs() {
    for (file, installation) in [
        ("cpan.yml", "apt-get install -y cpanminus"),
        ("cpan.yml", "PERL5LIB=$HOME/perl5/lib/perl5"),
        ("maven.yml", "actions/setup-java@"),
        ("wheels.yml", "pip install \"maturin>=1.7,<2\" pytest"),
        ("nuget.yml", "LIB_CAPI_FILE:"),
    ] {
        let Some(text) = release_workflow(file) else {
            return;
        };
        let changed = text.replace(installation, "removed");
        let errors = prerequisite_errors(&changed);
        assert!(
            !errors.is_empty(),
            "removing {installation} from {file} must fail"
        );
    }
    let wrong_job = "jobs:\n  first:\n    env:\n      LIB_OTHER_JOB: value\n  second:\n    steps:\n      - run: echo $LIB_OTHER_JOB\n";
    assert!(
        prerequisite_errors(wrong_job)
            .iter()
            .any(|e| e == "undefined $LIB_OTHER_JOB")
    );
}
