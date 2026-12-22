I will compare the current platform workflows with the supplied pinned templates.
I will preserve the wheel replay and publish behavior and check portable tests.
I will keep changes within the task paths and run the project gate.
The workflow evidence matches the pinned copies. Added the fetched CI document with the teos10 values; checking portable test helpers next.
Added explicit SKIP paths when python3 cannot start in three integration test files. Focused tests are compiling; next verify both available and missing Python paths.
All seven focused Rust tests passed. Running their compiled binaries with PATH=/nonexistent also passed and printed SKIP reasons. The full gate has started.
Workflow checks passed for all four structural criteria, including byte-for-byte publish-job preservation. Removed one non-template upload option; gate continues through language lint checks.
The separately named check_pypi_publish.py is absent in this checkout. The equivalent publish checks embedded in tools/gate.sh already passed; the gate is now building and running workspace tests.
- 2026-12-22T18:08:18Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/ci-template.md, docs/worker-notes/demand-94d4ec76b3be48fe98a9efa328d66fdc.md, tests/fn_docs.rs, tests/lint_standard.rs, tests/python_version.rs.
Workspace unit tests, integration tests and 102 doctests passed. Gate proceeds through SIMD and cross-platform validation; no failures reported.
SIMD tests are passing. No additional source changes are needed; waiting for the remaining required gate configurations.
The gate is still running its required platform checks; no further code edits are planned.
The gate is still running its required platform checks; no further code edits are planned.
The gate is still running its required platform checks; no further code edits are planned.
The first gate run reached Go lint, then staticcheck failed because its default cache is read-only. Rerunning with XDG_CACHE_HOME under target; Rust, C, wheel, and wasm checks passed.
The gate rerun continues with a writable cache under target; waiting for the required checks to finish.
The gate rerun continues with a writable cache under target; waiting for the required checks to finish.
The gate rerun continues with a writable cache under target; waiting for the required checks to finish.
The gate rerun continues with a writable cache under target; waiting for the required checks to finish.
The gate rerun continues with a writable cache under target; waiting for the required checks to finish.
The gate rerun continues with a writable cache under target; waiting for the required checks to finish.
The gate rerun continues with a writable cache under target; waiting for the required checks to finish.
The gate rerun continues with a writable cache under target; waiting for the required checks to finish.
The gate rerun continues with a writable cache under target; waiting for the required checks to finish.
Final result: the full gate passed with XDG_CACHE_HOME under target, exit 0 and last line GATE GREEN. The CI document and portable test updates are complete; no publication or git writes were performed.
