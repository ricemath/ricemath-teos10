Inspect the five listed lint files against the pinned base.
Fix remaining sites without changing signatures or arithmetic order.
Run focused Go, JavaScript, TypeScript and Rust lint checks; leave the full gate to the factory.
The base TypeScript check passes, but listed ABI/type sites remain; six Go sites remain. The baseline already contains only src/lib.rs, so no matching counts can be lowered.
Fixed six Go sites and added explicit WebAssembly ABI and option types; no arithmetic or public declaration changed. Running focused validation next.
Go tests pass; fixture MANIFEST and lint baseline checks pass. Corrected a temporary JS parameter-name collision before validation; now running Clippy, Go vet/lint, and direct JS type checking.
Clippy passed. Go tests pass after edits. JavaScript changes now preserve original runtime option handling exactly, using JSDoc narrowing. Building the WASM module for fixture, uncertainty and bulk replay.
Go lint found the added parse checks pushed the reference test over 40 statements. Extracted checked conversion into a test helper; rerunning tests and lint without exemptions.
Focused Rust tests pass (5 tests); WASM release build passed. Native fixture-results build and JavaScript declaration/reference/uncertainty/bulk tests are running.
Go vet, full Go tests and golangci-lint pass (0 issues); gofmt, gofumpt and goimports print nothing. All JS declaration, reference, uncertainty, bulk/statistics and README tests pass.
Final review: only the five authorized lint files plus this required worker note changed. Baseline entries for all five files were already absent on the pinned base and remain absent; public Rust/C/TypeScript declarations match the base.
Complete: all 25 listed sites addressed; no lint exemptions added and no arithmetic changed. Final Clippy, TypeScript (configured and direct strict checks), Go vet/tests/race/lint/formatting, Rust guard tests and JS tests pass. Native/WASM replay: 11,936 rows bit-identical, 38 wrapper checks. Fixture manifest unchanged. Full tools/gate.sh deliberately deferred to the factory under the session budget rule.
