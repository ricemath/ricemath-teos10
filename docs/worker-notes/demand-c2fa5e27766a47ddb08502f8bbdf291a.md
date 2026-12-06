Plan: tests only (finding F3). Add to capi/tests/replay.rs a test that calls every header function missing by name (f64 and f32) and compares bits with the Rust core.
Then name the same functions in go/cgo/teos10cgo_test.go and python/tests, and check error kind 3 (NoConvergence) in C, Go and Python tests.
No source file is changed.
- 2026-12-06T23:56:51Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-c2fa5e27766a47ddb08502f8bbdf291a.md.
