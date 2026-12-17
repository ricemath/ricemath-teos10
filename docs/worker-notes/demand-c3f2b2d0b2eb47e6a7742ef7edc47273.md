# TEOS10-X64-GEOSTROPHIC-DYNAMIC-HEIGHT-F-GO

The Go geostrophy and frazil ports are already in go/. The review failed because tools/gate.sh exits 1: staticcheck QF1001 (De Morgan) on three range checks in geostrophy.go and frazil.go. I will rewrite those checks so NaN is still rejected, then rerun staticcheck, the Go tests, and tools/gate.sh.

- 2026-12-16 start: read AGENTS.md, the expansion doc, and the three `!(a && b)` checks. Next: rewrite them and run staticcheck.
- Rewrote the three checks as `isNaN || out of range` (same form as freezing.go) so NaN stays an input error. Running staticcheck and the Go tests.
