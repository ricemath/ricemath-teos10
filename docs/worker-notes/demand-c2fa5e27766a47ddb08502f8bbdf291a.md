Plan: tests only (finding F3). Add to capi/tests/replay.rs a test that calls every header function missing by name (f64 and f32) and compares bits with the Rust core.
Then name the same functions in go/cgo/teos10cgo_test.go and python/tests, and check error kind 3 (NoConvergence) in C, Go and Python tests.
No source file is changed.
- Done: replay.rs tests every_header_function_matches_the_core and error_kind_functions_and_no_convergence pass.
- Done: smoke.c checks kind 3 and its name; it compiles (the run was not allowed here).
- Done: python/tests/test_header_functions.py calls the 48 unbound functions through the C library (2 tests pass). It compares f64 with f32, not with the Rust result.
- Blocked: go/cgo/teos10cgo.go has no wrapper for these functions, and a Go test file cannot import "C". The fix needs a wrapper change, outside "tests only". Go part not written.
- Not found: no real input gives NoConvergence in the current code; the tests check the code path by kind value.
