Add eight ice C export pairs, preserving the existing ABI and error details.
Write unit tests first; verify core-result bits, errors, and null outputs.
Update generated header, C smoke tests, replay coverage, and API documentation.
Run focused tests and the project gate; leave changes for launcher commits.
Rules and core API reviewed; empty CodeGraph index requires direct reads. Preparing failing unit tests.
Tests failed first on all 16 missing symbols. Added scalar exports, documentation, and ice fixture replay; running focused tests next.
Focused C API suite passes: 41 unit tests, 6 replay tests, 1 thread test. Header check passes; full gate started.
Gate found replay helper above lint line limit. Extracted count validation without exceptions; preserved skipped-row accounting.
Rust and C lint pass without new exceptions; sanitizer C smoke passes. Full gate is running workspace tests.
Workspace test exposed WASM header-order coupling. Moved new exports after existing exports, keeping the original header prefix intact.
New exports now follow every existing export. Header regenerated; Rust/C lint and sanitizer smoke pass again. Gate continues.
Workspace tests now pass, including WASM metadata and all C replay checks. Gate reached no_std tests.
Workspace/no_std tests and embedded builds pass. C99 smoke passes 455 checks; gate is validating remaining bindings.
Python tests pass (126); WASM replay passes 8268 bit-identical rows. Gate reached Go checks.
Gate stopped at Go staticcheck because its default cache is read-only. Rerunning with XDG_CACHE_HOME under writable /tmp; no code change needed.
Gate rerun with writable cache passes Rust, C, embedded, Python, and WASM checks; awaiting final language checks.
Go lint passes with writable cache (0 issues); gate is running Go race tests and benchmarks.
Go race tests and benchmarks pass; cross builds are still running. No source changes since the export-order fix.
Go cross builds and Perl tests pass. Gate fails at MATLAB generated-file consistency: C exports require wrappers and dispatch regeneration, forbidden by this task.
Stopped at the protected-path conflict; wrote NEEDS_OWNER.json with two scope options. All eight export pairs, unit/C tests, header, replay, and docs are written; GATE GREEN awaits owner direction.
