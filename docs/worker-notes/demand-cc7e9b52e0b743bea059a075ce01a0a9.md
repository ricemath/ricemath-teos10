Port the potential, salinity, and conservative temperature functions to Go.
Keep Rust validation order and floating-point operation order.
Write fixture and property tests first; run focused Go tests and the project gate.
Only the six assigned Go files and this required progress note will change.
Read Rust implementations, tests, replay helper, and gate. CodeGraph index has no symbols; direct repository reads are necessary.
Wrote fixture replay and property tests first for all three modules; checking expected missing-symbol failure before implementation.
- 2026-12-02T20:00:56Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-cc7e9b52e0b743bea059a075ce01a0a9.md, go/conservative_test.go, go/potential_test.go, go/salinity_test.go.
Confirmed tests fail on missing exports. Implemented all 19 functions with existing helpers and explicit product rounding.
All six files formatted: 758 lines. Running all Go race tests before the gate.
Go race build is still running. Gate passed fixtures, specs, Rust docs, formatting, clippy, and lint checks so far.
All Go race tests pass in 3.291 seconds. Added enthalpy inverse property using the existing EnthalpyT API through TFromCt.
Focused race tests cover the required command and enthalpy inverse properties. Gate has passed Rust workspace tests; no_std and language bindings remain.
Verified 654 main-fixture rows, 286 derivative rows, and 104 entropy rows per precision. Focused race command passes. Required notes are the only added path outside the six Go files; AGENTS.md differs from dependency head before this work.
Added the Rust entropy monotonicity starting point (-5 C) and explicit float32 potential-temperature error checks. No Rust property-test ports omitted.
Gate reached Go lint after all Rust, C, Python, and Wasm checks passed, then staticcheck could not write its read-only home cache. Rerunning the unchanged gate with temporary cache paths.
Final diff against checkout base contains only the six assigned Go files and required progress note. Whitespace checks pass; all Rust property-test ports fit within the cap.
Temporary cache paths resolved the environment failure. Go staticcheck and golangci-lint report zero issues; gate is running race tests and cross builds.
Final verification: project gate exited 0 with GATE GREEN; all 19 functions and fixture/property test ports are complete. Go race tests pass, lint reports zero issues, and all cross builds pass.
