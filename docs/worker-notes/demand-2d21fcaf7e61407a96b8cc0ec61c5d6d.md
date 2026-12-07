Plan: run tools/gate.sh, fix the gate failures (clippy too_many_lines in capi/tests/replay.rs, gofumpt/goimports on go/cgo/teos10cgo.go, python ANN401/E501).
Then check the NoConvergence kind-3 checks in C, Go and Python tests.
