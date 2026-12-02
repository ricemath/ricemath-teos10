Implement the JavaScript wrapper and handwritten types for the existing WebAssembly ABI.
Read the repository plan, provenance, ABI, and lint configuration before implementation.
Validate named calls, error details, profiles, and memory growth with Node, then run the project gate.
Keep changes within the four task files plus this required worker record; leave git writes to the launcher.
- 2026-12-02T13:40:12Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-b7ccca6f6d724baf8af2504f7882abd1.md.
Implemented the wrapper table, declarations, package metadata, and documentation; checking strict JSDoc typing and compiling the wasm module next.
Focused Node checks passed: 39 38; sa_from_sp: 35.16504; rho_t: 1031.43276276798; invalid salinity code=257 kind=1 position=0 field=sa; unknown name code=100. Profiles, input forms, result copies, and memory growth passed. Running the full gate next.
All 74 named scalar precision calls match the raw ABI; wrong counts and no-call rejection passed. A 4096-bottle typed profile forced internal memory growth and returned correct lengths and midpoint.
The full gate passed JavaScript syntax and strict TypeScript checks, workspace tests, and the validation-report comparison; no_std and final build checks are still running.
The gate passed no_std tests, rustdoc, the microcontroller core build, and the C smoke test (199 checks). Final C builds continue; cargo reported a nonfatal global-cache lock warning.
Finished: wasm release build and all focused Node checks passed; tools/gate.sh exited 0 with final line GATE GREEN. Wrapper, declarations, package metadata, documentation, and required worker notes are ready for the launcher.
