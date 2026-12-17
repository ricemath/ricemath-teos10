# TEOS10-X64-GEOSTROPHIC-DYNAMIC-HEIGHT-F-GO

The Go geostrophy and frazil ports are already in go/. The review failed because tools/gate.sh exits 1: staticcheck QF1001 (De Morgan) on three range checks in geostrophy.go and frazil.go. I will rewrite those checks so NaN is still rejected, then rerun staticcheck, the Go tests, and tools/gate.sh.

- 2026-12-16 start: read AGENTS.md, the expansion doc, and the three `!(a && b)` checks. Next: rewrite them and run staticcheck.
- Rewrote the three checks as `isNaN || out of range` (same form as freezing.go) so NaN stays an input error. Running staticcheck and the Go tests.
- staticcheck exit 0, golangci-lint clean, 8 geostrophy/frazil tests passed. Home cache is not writable, so the full gate runs with caches under /tmp. Next: tools/gate.sh.
- Gate reached wasm readme tests and failed: FORCE_COLOR painted numbers, so the expected plain text did not match. Unsetting FORCE_COLOR and rerunning the gate.
- Second gate: Go staticcheck and golangci-lint reported 0 issues; race tests, cross builds and the standalone module passed. Stopped at Ada SPARK: gnatprove "failed to create semaphore: Permission denied" (sem_open is denied in this sandbox). Code fix is done.
- 2026-12-17T01:03:39Z launcher: no commit for 60 s; 217 s elapsed. Files changed so far: docs/expansion/x63-air-saturated-freezing-corre.md, docs/worker-notes/demand-c3f2b2d0b2eb47e6a7742ef7edc47273.md, go/frazil.go, go/geostrophy.go.
- 2026-12-17T01:05:40Z launcher: no commit for 60 s; 339 s elapsed. Files changed so far: docs/expansion/x63-air-saturated-freezing-corre.md, docs/worker-notes/demand-c3f2b2d0b2eb47e6a7742ef7edc47273.md, go/frazil.go, go/geostrophy.go.
- 2026-12-17T01:06:43Z launcher: no commit for 60 s; 401 s elapsed. Files changed so far: docs/expansion/x63-air-saturated-freezing-corre.md, docs/worker-notes/demand-c3f2b2d0b2eb47e6a7742ef7edc47273.md, go/frazil.go, go/geostrophy.go.
- 2026-12-17T01:07:45Z launcher: no commit for 61 s; 463 s elapsed. Files changed so far: docs/expansion/x63-air-saturated-freezing-corre.md, docs/worker-notes/demand-c3f2b2d0b2eb47e6a7742ef7edc47273.md, go/frazil.go, go/geostrophy.go.
- 2026-12-17T01:08:47Z launcher: no commit for 60 s; 525 s elapsed. Files changed so far: docs/expansion/x63-air-saturated-freezing-corre.md, docs/worker-notes/demand-c3f2b2d0b2eb47e6a7742ef7edc47273.md, go/frazil.go, go/geostrophy.go.
- 2026-12-17T01:09:49Z launcher: no commit for 60 s; 587 s elapsed. Files changed so far: docs/expansion/x63-air-saturated-freezing-corre.md, docs/worker-notes/demand-c3f2b2d0b2eb47e6a7742ef7edc47273.md, go/frazil.go, go/geostrophy.go.
- 2026-12-17T01:11:21Z launcher: no commit for 61 s; 680 s elapsed. Files changed so far: docs/expansion/x63-air-saturated-freezing-corre.md, docs/worker-notes/demand-c3f2b2d0b2eb47e6a7742ef7edc47273.md, go/frazil.go, go/geostrophy.go.
- 2026-12-17T01:12:24Z launcher: no commit for 60 s; 742 s elapsed. Files changed so far: docs/expansion/x63-air-saturated-freezing-corre.md, docs/worker-notes/demand-c3f2b2d0b2eb47e6a7742ef7edc47273.md, go/frazil.go, go/geostrophy.go.
- 2026-12-17T01:13:27Z launcher: no commit for 62 s; 806 s elapsed. Files changed so far: docs/expansion/x63-air-saturated-freezing-corre.md, docs/worker-notes/demand-c3f2b2d0b2eb47e6a7742ef7edc47273.md, go/frazil.go, go/geostrophy.go.
- 2026-12-17T01:14:28Z launcher: no commit for 60 s; 866 s elapsed. Files changed so far: docs/expansion/x63-air-saturated-freezing-corre.md, docs/worker-notes/demand-c3f2b2d0b2eb47e6a7742ef7edc47273.md, go/frazil.go, go/geostrophy.go.
- 2026-12-17T01:15:29Z launcher: no commit for 60 s; 927 s elapsed. Files changed so far: docs/expansion/x63-air-saturated-freezing-corre.md, docs/worker-notes/demand-c3f2b2d0b2eb47e6a7742ef7edc47273.md, go/frazil.go, go/geostrophy.go.
