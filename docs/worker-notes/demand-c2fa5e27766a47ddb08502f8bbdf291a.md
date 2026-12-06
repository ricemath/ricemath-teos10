Plan: tests only (finding F3). Add to capi/tests/replay.rs a test that calls every header function missing by name (f64 and f32) and compares bits with the Rust core.
Then name the same functions in go/cgo/teos10cgo_test.go and python/tests, and check error kind 3 (NoConvergence) in C, Go and Python tests.
No source file is changed.
