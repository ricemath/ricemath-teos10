Plan: fix sverif `documentation_binding_inventory_evidence` (7 new C names change the counts 89->96, wasm 66->73).
Why: the C/wasm exports are built; only the recorded inventory is stale. Then run tools/gate.sh to GATE GREEN.
- 1: put geo_strf names in the wasm table! invocation, update tests/sverif.rs counts, report.md, go.md.
- 2: tools/gate.sh call needs approval (not retried); ran component checks one at a time.
- 3: header was hand-edited: taught gen_capi.py export_strf, regenerated header and MATLAB bindings, documented them.
- 4: added reference rows and inputs for the Python header test; pytest call needs approval, NOT run.
- Last: workspace tests 472 pass, clippy and wasm replay pass. Full gate, pytest, Perl, Go, XLL, Octave run_tests not run.
- 2026-12-16T06:43:05Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/expansion/x64-geostrophic-dynamic-height-f.md, docs/go.md, docs/sverif/report.md, docs/worker-notes/demand-e02f2ffa13cb42f1a6524a660acdfad0.md, tests/sverif.rs, wasm/src/lib.rs.
- 2026-12-16T06:44:05Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: docs/expansion/x64-geostrophic-dynamic-height-f.md, docs/go.md, docs/sverif/report.md, docs/worker-notes/demand-e02f2ffa13cb42f1a6524a660acdfad0.md, tests/sverif.rs, wasm/src/lib.rs.
- 2026-12-16T06:47:39Z launcher: no commit for 60 s; 395 s elapsed. Files changed so far: capi/include/ricemath_teos10.h, capi/src/lib.rs, capi/tests/replay.rs, docs/expansion/x64-geostrophic-dynamic-height-f.md, docs/go.md, docs/matlab.md, docs/sverif/report.md, docs/worker-notes/demand-e02f2ffa13cb42f1a6524a660acdfad0.md, matlab/generated/+ricemath/+teos10/coriolis.m, matlab/generated/+ricemath/+teos10/geostrophic_velocity.m, matlab/generated/ricemath_teos10_mex_table.h, python/tests/test_header_functions.py.
