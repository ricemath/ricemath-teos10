Plan: fix sverif `documentation_binding_inventory_evidence` (7 new C names change the counts 89->96, wasm 66->73).
Why: the C/wasm exports are built; only the recorded inventory is stale. Then run tools/gate.sh to GATE GREEN.
- 1: put geo_strf names in the wasm table! invocation, update tests/sverif.rs counts, report.md, go.md.
- 2026-12-16T06:43:05Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/expansion/x64-geostrophic-dynamic-height-f.md, docs/go.md, docs/sverif/report.md, docs/worker-notes/demand-e02f2ffa13cb42f1a6524a660acdfad0.md, tests/sverif.rs, wasm/src/lib.rs.
- 2026-12-16T06:44:05Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: docs/expansion/x64-geostrophic-dynamic-height-f.md, docs/go.md, docs/sverif/report.md, docs/worker-notes/demand-e02f2ffa13cb42f1a6524a660acdfad0.md, tests/sverif.rs, wasm/src/lib.rs.
