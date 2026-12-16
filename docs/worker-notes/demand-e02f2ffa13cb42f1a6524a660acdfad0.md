Plan: fix sverif `documentation_binding_inventory_evidence` (7 new C names change the counts 89->96, wasm 66->73).
Why: the C/wasm exports are built; only the recorded inventory is stale. Then run tools/gate.sh to GATE GREEN.
- 1: put geo_strf names in the wasm table! invocation, update tests/sverif.rs counts, report.md, go.md.
