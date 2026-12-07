Plan: fix clippy too_many_lines (100/80) in capi/tests/replay.rs by splitting the test. DONE (clippy clean).
Then add missing header functions to go/cgo/teos10cgo.go (product change, owner answer) and test them in go/cgo/teos10cgo_more_test.go. DONE, but go is not on PATH here, so the Go tests were not run.
Next: run tools/gate.sh; check python and C NoConvergence checks.
