Port the four energy and eighteen ice APIs into the six authorized Go files.
Write fixture replay and property tests first, including solver behavior and error parity.
Preserve Rust arithmetic and validation order; use only the Go standard library.
Run focused Go tests, then the declared tools/gate.sh; leave commits to the launcher.
Read Rust energy, solver, ice APIs and their property tests; empty CodeGraph requires direct reads. Next: tests before implementation.
