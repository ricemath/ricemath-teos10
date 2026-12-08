# demand-98d58af39a7c47dbab8a56bfb9c1eee1 worker notes

Plan: the review failed because the branch changed only the Python test. Fix the Go lint sites
(gocritic, errcheck, govet, misspell, staticcheck) in the 8 listed Go files without changing
any arithmetic. No go toolchain is on this machine (`which go` is empty), so golangci-lint cannot
run here; fixes come from reading the code against the gocritic/errcheck default checks.
- Read the listed Go files next.
- tools/lint/baseline.txt has no go/ line and no go file has a //nolint marker, so there is no count to lower.
- Fixed govet shadow in go/freezing.go (MeltingIceIntoSeawater: h, e) and go/ct_props.go (SaFromRho closure, CtMaxdensity loop: e -> err).
- Fixed misspell "metres" -> "meters" in the go/stability.go Grav doc.
- Fixed errcheck in go/cgo/teos10cgo_test.go TestConcurrentCalls: the pure-Go RhoT error was discarded; it is now checked.
- Not done: the gocritic sites, the 2 errcheck sites in teos10cgo.go and the staticcheck site in float.go. golangci-lint cannot find them without go, and none is clear from reading.
- No arithmetic changed; only names of error variables, one comment word, and a test check.
