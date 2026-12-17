# TEOS10-X64-GEOSTROPHIC-DYNAMIC-HEIGHT-F-GO

The Go geostrophy and frazil ports already exist and the expansion doc lists them. The retained gate finding was staticcheck QF1001; the current sources already use the De Morgan form. The post-check is bloat: 688 lines against a 400-line budget, reuse digest empty.

Plan: measure which files the budget counts, cut comments and duplicated helpers in go/geostrophy.go, go/frazil.go and their tests until the four files are under 400 lines, keep oracle agreement, then run the Go tests and staticcheck.

- start: four Go files sum to 673 lines (150+225+215+83). Next: confirm the diff the budget counts and the remaining staticcheck hits.
