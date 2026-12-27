# demand-735f173e2c384dee9dae9799dffff71a worker notes
- Plan: add a helper in capi/tests/ that runs cargo build --offline --locked --release -p capi with --target-dir <repo>/target/capi-tests, env CARGO_BUILD_TARGET removed.
- Point the C page examples test at target/capi-tests/release instead of target/release or target/debug.
- Test: run capi tests with and without CARGO_TARGET_DIR set to an empty temp dir.
- Then gate-relevant checks only (no full gate).
- turn: wrote capi/tests/capi_library/mod.rs helper; next edit c_page_examples.rs
- 2026-12-27T02:04:26Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: CHANGELOG.md, capi/tests/c_page_examples.rs, capi/tests/capi_library/mod.rs, docs/worker-notes/demand-735f173e2c384dee9dae9799dffff71a.md.
- turn: edits done, running c_page_examples test both ways
- fmt checked; committing
- final: c_page_examples passes with and without CARGO_TARGET_DIR; full gate not run (time limit); committed.
