Continue the existing C release workflow and preserve its acceptance criteria.
Read the repository rules and release files before making changes.
Resolve the retained retired macOS runner finding with supported runner labels.
Run the focused workflow tests and tools/gate.sh, then record the results.
The existing workflow uses retired macos-14 runners; the wheel workflow already uses macos-15-intel and macos-15. Added a focused regression test before changing the runner assignments.
The runner regression test failed on the original workflow and now all six focused tests pass. Updated both macOS runners and enabled the existing smoke check for the now-native Intel build. The full gate is running.
The full gate passed the retired-runner check, then exposed a pre-existing clippy expect_used error in the workflow test reader. Replaced expect with an explicit read-error panic; rerunning focused tests and the gate.
Clippy also disallows panic in non-test helper functions. Changed the file-reading helpers to return io::Result, leaving assertions in the test functions; validating this correction before the next gate run.
Focused clippy and all six workflow tests pass after the helper correction. The fresh full gate has cleared action pins, runner checks, fixture integrity, specs and formatting; workspace checks are continuing.
The full gate passed workspace clippy and lint standard v1. It is progressing through the C build and integration checks; no additional source changes are needed so far.
The gate cleared C, JavaScript, Python and shell lint stages and moved through workspace tests. Continuing the required full validation without changing its checks.
Workspace fixture replay and documentation checks continue to pass. Waiting for the remaining gate stages and final GATE GREEN result.
Workspace tests and 90 Rust doctests passed; the validation report matches. The gate is now checking no_std mode and the remaining language bindings.
The no_std fixture and property tests are passing. No new failure has appeared; waiting for cross-target builds and binding checks to complete.
The no_std suite, microcontroller builds, 539 C smoke checks and documented static/shared C examples passed. Python ctypes checks passed (157 tests); pyo3 and package validation are continuing.
The pyo3 build and all 13 pyo3 tests passed. The gate is building and replaying the installed wheel before the remaining bindings.
Installed wheel checks passed (14 tests), and WebAssembly replay matched all 10,190 fixture rows bit for bit. Go binding validation is now running.
The gate stopped at Go staticcheck because its default cache is read-only in this sandbox. Rerunning the unchanged gate with writable cache locations under target/gate-cache.
The final gate rerun uses only writable task-local caches. Previously completed source, lint, fixture and binding checks remain unchanged.
The writable-cache rerun has passed the initial workflow and lint checks and is progressing through the complete test suites again.
The rerun passed all six C release workflow tests, workspace and no_std suites, and the C build and examples. It is returning to the language binding stages with writable caches.
Writable caches resolved the Go lint failure; staticcheck and golangci-lint report zero issues. The full gate is continuing through Go race tests and the remaining bindings.
Go race tests and benchmark checks passed. The gate is checking the cross-build matrix before the remaining binding suites.
Go cross builds are still running with no new error output. Waiting for the gate to finish; no source changes were made during validation.
The gate passed Go cross builds, then failed because git archive supplied an invalid tar stream for the standalone Go-module check. Investigating the launcher Git command behavior before deciding how to rerun this existing check.
Confirmed the launcher Git shim truncates git archive binary output; /usr/bin/git archive produces a valid 56-member archive. Rerunning the unchanged gate with a shell function that routes only archive to /usr/bin/git and keeps writable caches.
The gate is rerunning with the two verified environment corrections: writable caches and intact binary Git archives. Source and workflow changes remain limited to the reviewed runner fix and its test support.
The environment-corrected gate continues to pass its early stages and workspace tests. No repository configuration or gate check was weakened for the sandbox workarounds.
The latest full run passed the workflow regression tests, Rust suites, no_std builds and C examples again. Python and WebAssembly checks are repeating successfully before Go validation.
Python, installed-wheel, WebAssembly replay and Go lint checks passed in the latest run. Waiting for Go race/cross builds and the corrected standalone archive check.
Go race tests, cross builds and the standalone module check all passed with intact archive output. Perl syntax and lint checks passed, and Perl integration tests are progressing.
All 1,987 Perl tests passed. MATLAB generated-file and lint checks passed; MEX and Octave tests are running before the Excel checks.
MATLAB and Octave tests completed with zero failures and zero differences across 8,268 replay rows. Excel metadata and TypeScript checks are now running.
All 32 Excel tests and the add-in build passed. Windows C static-library compilation passed; XLL cross-build checks are running.
The Windows XLL cross build and static analysis checks passed. The gate is running the XLL UDF harness under Wine.
The final Wine harness hit a read-only /run/user runtime directory. Testing a task-local XDG_RUNTIME_DIR before one final complete gate rerun; no gate or product changes are required for this sandbox restriction.
Wine still uses the read-only /run/user/1000/wine directory when XDG_RUNTIME_DIR and TMPDIR point inside the checkout. All preceding gate checks passed; checking the launcher setting before recording the remaining sandbox limitation.
Final result: replaced retired macOS runners with macos-15-intel and macos-15, enabled the native Intel smoke check, added a failing-then-passing runner regression test, and corrected test helper error propagation for clippy. All six focused tests and clippy pass. The complete gate passed every stage through XLL build/lint, but its last Wine harness cannot create /run/user/1000/wine/server-* in this read-only sandbox; GATE GREEN was not reached. No publication or Git write was performed.
