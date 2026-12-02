Implement the JavaScript wrapper and handwritten types for the existing WebAssembly ABI.
Read the repository plan, provenance, ABI, and lint configuration before implementation.
Validate named calls, error details, profiles, and memory growth with Node, then run the project gate.
Keep changes within the four task files plus this required worker record; leave git writes to the launcher.
- 2026-12-02T13:40:12Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-b7ccca6f6d724baf8af2504f7882abd1.md.
Implemented the wrapper table, declarations, package metadata, and documentation; checking strict JSDoc typing and compiling the wasm module next.
Focused Node checks passed: 39 38; sa_from_sp: 35.16504; rho_t: 1031.43276276798; invalid salinity code=257 kind=1 position=0 field=sa; unknown name code=100. Profiles, input forms, result copies, and memory growth passed. Running the full gate next.
