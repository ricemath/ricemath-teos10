The root Cargo.toml is already version 0.1.2 but retains its publication guard.
Remove only the guard comment and publish = false from that manifest.
Leave other manifests, release history, and the task plan unchanged.
Run the repository gate and verify the exact manifest diff; this note is required by the run instructions.
Verified the exact two-line manifest removal and unchanged version; prerequisite, package, fixture, spec, and release-version checks passed; the full gate continues.
- 2026-12-20T18:01:38Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-25512066c87f4da0b79be0abf8e4b2fe.md.
The full repository gate is still running; no additional source changes made. Continue awaiting its result.
The full repository gate is still running; no additional source changes made. Continue awaiting its result.
The full repository gate is still running; no additional source changes made. Continue awaiting its result.
The full repository gate is still running; no additional source changes made. Continue awaiting its result.
The full repository gate is still running; no additional source changes made. Continue awaiting its result.
Gate failed at python/tests/test_bdd_pyo3_package.py::test_workspace_excludes_the_pyo3_package: its historical Cargo.toml comparison permits only exclude, version, and repository changes, so rejects the requested guard removal. The other 13 native-module tests passed.
Final: retain the authorized two-line guard removal and required worker note; do not alter the historical-comparison test outside scope. Full gate is not green.
