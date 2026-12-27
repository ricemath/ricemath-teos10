# demand-735f173e2c384dee9dae9799dffff71a worker notes
- Plan: add a helper in capi/tests/ that runs cargo build --offline --locked --release -p capi with --target-dir <repo>/target/capi-tests, env CARGO_BUILD_TARGET removed.
- Point the C page examples test at target/capi-tests/release instead of target/release or target/debug.
- Test: run capi tests with and without CARGO_TARGET_DIR set to an empty temp dir.
- Then gate-relevant checks only (no full gate).
- turn: wrote capi/tests/capi_library/mod.rs helper; next edit c_page_examples.rs
