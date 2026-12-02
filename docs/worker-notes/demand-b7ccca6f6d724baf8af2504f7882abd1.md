Implement the JavaScript wrapper and handwritten types for the existing WebAssembly ABI.
Read the repository plan, provenance, ABI, and lint configuration before implementation.
Validate named calls, error details, profiles, and memory growth with Node, then run the project gate.
Keep changes within the four task files plus this required worker record; leave git writes to the launcher.
- 2026-12-02T13:40:12Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-b7ccca6f6d724baf8af2504f7882abd1.md.
Implemented the wrapper table, declarations, package metadata, and documentation; checking strict JSDoc typing and compiling the wasm module next.
