Implement the C API fixture replay test for f64 and f32 within the assigned scope.
Read the repository plan, API, fixture headers and existing test conventions first.
Check output bits, error codes, error details and exact coverage counts.
Demonstrate detection of a rho_t mutation, restore it, then run the project gate.
The launcher records commits; no git writes will be performed.
- 2026-12-02T11:09:09Z launcher: no commit for 60 s; 94 s elapsed. Files changed so far: docs/worker-notes/demand-45d1994b56c34bd29d3a2ebf67e3fb9f.md.
Read the plan, provenance, C exports, fixture reader and headers; wrote one macro-driven replay table with all 37 scalar functions and shared comparison of bits, codes and details.
Initial replay passed both files: 4134 rows and 237 errors each (235 InvalidInput, 2 NoValue), exact per-function counts; test runtime 1.00 s. Checking lint compliance before the deliberate mutation.
Clippy rejected helper unwraps, indexing and print macros; converted helpers to return errors, used checked field access and Write output, and made output pointers explicit. No lint suppression or configuration change.
Focused clippy passed. Deliberately redirected the rho_t C export to specvol_t: replay failed for both types with 124 output-bit differences per file, explicitly naming rho_t. Restored capi/src/lib.rs in finally; no production change remains.
Mutation verification completed and restoration confirmed; full tools/gate.sh is running. Final test file has 280 lines and no dependency or fixture changes.
Restored focused replay passed in 1.60 s with unchanged counts. Gate has passed fixture integrity, specs, format, workspace clippy, lint checks and C lint; workspace tests are running.
Workspace tests and doctests passed, and the validation report matches. Gate is compiling the required no-default-features test pass; final diff against the dependency head contains only replay.rs and this required notes file.
- 2026-12-02T11:13:17Z launcher: no commit for 62 s; 341 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-45d1994b56c34bd29d3a2ebf67e3fb9f.md.
No-default-features tests, docs, microcontroller core build, generated header check and C99 smoke (182 checks) passed. The final no_std C static-library build is running.
COMPLETE: tools/gate.sh exited 0 with last line GATE GREEN, including no_std C static-library build. Replay is 280 lines; both files cover 4134 rows, 237 errors (235 InvalidInput, 2 NoValue); focused restored test runtime 1.60 s. Mutation failed as required and production C source is restored. Launcher commit summary should include these counts, runtime and the rho_t mutation result.
