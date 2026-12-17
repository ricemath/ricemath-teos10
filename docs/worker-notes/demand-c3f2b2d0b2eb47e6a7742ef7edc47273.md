# TEOS10-X64-GEOSTROPHIC-DYNAMIC-HEIGHT-F-GO

Gate failed on staticcheck QF1001 (De Morgan) in go/geostrophy.go and two more staticcheck issues. Author post-check also flags bloat: Go lines for this part are over the 400-line budget (measured 530, then 688).

Plan: read go/geostrophy.go, go/frazil.go and their tests; apply De Morgan and the other staticcheck fixes; cut duplicated code by reusing existing Go helpers so the added lines stay under 400; then run tools/gate.sh until the last line is GATE GREEN.

Next: open the four Go files and count lines.
