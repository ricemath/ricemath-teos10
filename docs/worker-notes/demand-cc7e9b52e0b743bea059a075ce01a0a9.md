This attempt addresses the 400-line author post-check budget.
I will inspect the existing Go implementation and tests, then reduce duplication within the six task files.
I will preserve numerical behavior and fixture coverage, run focused Go tests, and run the project gate.
The index contains no symbols; local inspection showed duplicated property tests and Newton-result handling. I retained all fixture replay routes and consolidated result validation and replay checks.
Focused race tests pass for all 19 functions, including all 654 values rows and 390 conversion rows per float type. Removing repeated validation delegated to checked entry points, then running the full gate.
The six Go files now total 387 lines. The gate passed Rust, C, Python and WebAssembly checks, then found a test parameter shadowing the errors package; renamed it and reran validation.
The focused tests pass after restoring the errors import. Full validation reached Go lint but its default cache is read-only; retrying with process-local cache paths under /tmp.
Completed: the six Go files total 388 lines, all 19 functions retain both-type fixture replays, focused race tests pass, and tools/gate.sh exits 0 with GATE GREEN using writable lint caches. Separate Rust property-test ports were omitted under the packet budget exception; the pre-existing AGENTS.md change was not edited.
