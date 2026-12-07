Plan: fix clippy too_many_lines (100/80) in capi/tests/replay.rs by splitting the test.
Then add missing header functions to go/cgo/teos10cgo.go (product change, owner answer) and test them in go/cgo tests.
Check python tests and NoConvergence in each binding. Run tools/gate.sh.
