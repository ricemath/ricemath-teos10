# Owner release checklist: 0.1.0

Release 0.1.0 is not published. This row prepared documentation and metadata only;
it did not tag, push or publish anything. Commands below are future owner actions,
run from the repository root, in order. Stop if a check fails.

1. Review provenance and notices: `cat PROVENANCE.md NOTICE LICENSE-MIT LICENSE-APACHE`.
   Check the licences and source restrictions. The seawater and ice coefficients were
   written from memory and checked against gsw values; no GSW source was read.
   Value agreement does not replace a digit-by-digit comparison with the standards.
2. Review remaining owner decisions: `cat PLAN.md`.
   Check the design points and the historical “Not measured or not done in the seed”
   section against the completed rows and validation report. Decide whether the unread
   standards, coefficient audit, MSRV build, CI, speed measurements and deferred scope
   permit this release. Do not imply those checks have been completed.
3. Review release contents: `git diff`; `git status --short`;
   `cat Cargo.toml Cargo.lock CITATION.cff CHANGELOG.md README.md docs/validation-report.json`.
   Check version 0.1.0 in all three metadata files, the 38-function table and its error
   units, the unpublished changelog heading, and the absence of unexpected changes.
4. Run the offline gate: `nice -n 10 tools/gate.sh`.
   Check exit status 0 and final line `GATE GREEN`. Review any skipped optional checks;
   the gate does not generate fixtures or establish that the crate has been published.
5. Enable publishing only when ready: `vi Cargo.toml`.
   Set `publish = true` or remove `publish = false`. Check that this is the only intended
   manifest change and that the package version stays 0.1.0. This row leaves the guard intact.
   After the release documentation and metadata are committed, run `git add Cargo.toml`;
   `git commit -m "Prepare 0.1.0 for publication"`; `git status --short`.
   Check that the publishing change is committed and the working tree is clean before packaging.
6. Check the package: `cargo package --list`; `nice -n 10 cargo publish --dry-run --locked -j 2`.
   Check the packaged files, licence and README, dependency resolution, and successful
   package verification. This command must not upload the crate. Resolve registry metadata
   or packaging issues before continuing. This row has not run either command.
7. Tag the verified release: `git status --short`;
   `git tag -a v0.1.0 -m "ricemath-teos10 0.1.0"`; `git show --stat v0.1.0`.
   Check the tree is clean and the tag names the exact commit verified by the dry run,
   with the publishing guard removed or enabled. Do not replace an existing tag.
8. Publish only with the owner's release approval: `nice -n 10 cargo publish --locked -j 2`.
   Check the command succeeds and the registry exposes ricemath-teos10 version 0.1.0.
   Only after confirmed publication should release status text be updated. No upload,
   tag, push or repository setting change is part of this row.

## crates.io package

The `include` key of `Cargo.toml` sets the package files. The gate step
`crates.io package: file list and size` fails when `cargo package --list` names a path
outside that set, or when the gzip archive is larger than 5000000 bytes.

Output line of the gate step on this repository (gate run of 2026-12-07):
`crates.io package: 127 files, archive 544873 bytes`

Extra paths of the `include` list (tuple `EXTRA` of the gate step) and the test that reads each:

- `docs/guide/`: `tests/doc_examples.rs` (`include_str!` of the guide pages, `read_dir` of the folder).
- `spec/`: `tests/sverif.rs` (`read_dir` and `read_to_string` of each spec file).
- `tools/gate.sh`: `tests/fn_docs.rs` (reads the gate text).
- `tools/lint/`: `tests/lint_standard.rs` (`include_str!` of `ruff.toml`, runs `check_lints.py`)
  and `tests/fn_docs.rs` (runs `check_fn_docs.py`).

Trusted publishing, owner steps after the first publish by hand:

1. crates.io: crate `ricemath-teos10`, Settings, Trusted Publishing, add GitHub:
   repository `ricemath/ricemath-teos10-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub: repository Settings, Environments, add `crates-io` with required reviewers.
3. Later versions: set the version in `Cargo.toml`, commit, push the tag `v<version>`.
   The workflow publishes nothing for a version that is already on crates.io.
   The pin of `rust-lang/crates-io-auth-action` (v1.0.6) comes from the task text; check it
   against the upstream tag before the first tag push.

Proof of the packed folder (step 7, run once, not a gate step):

- `cargo package --allow-dirty --offline`: not run by this row. The session tool policy
  refused direct `cargo` calls outside `tools/gate.sh`.
- `cargo test --offline` in a copy of `target/package/ricemath-teos10-0.1.0/` outside the
  repository: not run, same reason. The owner runs both before the first publish and adds
  to the `include` list any file that a failing test cannot find.
