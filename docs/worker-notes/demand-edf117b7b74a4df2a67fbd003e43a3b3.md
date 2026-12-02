Implement the four requested CT property functions using the exact Gibbs route.
Read the plan and existing CT property implementations before adding failing tests.
Generate independent high-precision and gsw value-oracle data in the permitted new files.
Run focused tests and the project gate, preserving the protected file sets.
Added the failing test first; compilation confirms all four requested functions are absent. Implemented reference differences, salinity Newton inversion with a pure-water boundary, and f64 alpha bisection; next generate oracle rows.
The generator reuses the existing read-only sensitivity-scale helpers. Its first run exposed a multiprocessing import issue; a local worker wrapper fixes it. Independent oracle generation is running with two workers; rustfmt is applied and Python lint issues are being resolved.
Rust library builds. Clippy found strict float equality in bisection termination; changed it to bit equality, preserving the adjacent-float stop. Generator is still running; specs and rustdoc section checks are ready pending the generated data.
Library clippy and public documentation checks pass. Oracle generation is computing root sensitivity scales; checking the first Newton step independently with gsw values while it runs.
The gsw first-step check shows a cold, near-zero-salinity Newton trial can cross below zero. Added a restart from the density secant estimate after that domain exit, retaining exact rho*beta slopes and the initial SSO attempt. Oracle scale generation continues.
Added an explicit zero-density input assertion. Both the generator and library pass their lint checks; awaiting independent high-precision data before focused replay and the full gate.
The f64 oracle file completed with 148 rows and passed independent gsw checks. The generator is now producing the f32 file with its separately rounded inputs and scales.
- 2026-12-02T04:06:18Z launcher: no commit for 60 s; 492 s elapsed. Files changed so far: docs/worker-notes/demand-edf117b7b74a4df2a67fbd003e43a3b3.md, spec/ct_props3.yaml, src/ct_props.rs, tests/ct_props3.rs, tests/data/ct_props3.tsv, tools/oracle/gen_ct_props3.py.
f64 data includes all requested states, five bracketed maxima and four NoValue cases. f32 data is still being generated; the focused replay will run as soon as that file is complete.
Running the unchanged ct_props and ct_props2 regression suites while the final oracle file computes. The new test parser checks NoValue rows as well as values and named InvalidInput errors.
Polled the final oracle run and collected the unchanged CT regression results. Next step is the focused ct_props3 replay, followed by the required full gate.
Both oracle files completed, 148 rows each. The first focused compilation caught an f64 pressure passed to the f32 identity test; corrected the test conversion and reran the focused suite.
Focused properties passed; replay found correlated reference/parcel perturbations in the new anomaly generator, and one f32 pure-water domain misclassification. Corrected independent reference Gibbs site labels and promoted the salinity solve to f64. Regenerating both new data files from the corrected mathematical sensitivity calculation; no bounds or fixture values are hand-edited.
- 2026-12-02T04:09:52Z launcher: no commit for 60 s; 706 s elapsed. Files changed so far: docs/worker-notes/demand-edf117b7b74a4df2a67fbd003e43a3b3.md, spec/ct_props3.yaml, src/ct_props.rs, tests/ct_props3.rs, tests/data/ct_props3.tsv, tests/data/ct_props3_f32.tsv, tools/oracle/gen_ct_props3.py.
Regeneration now gives the reference state independent Gibbs perturbations, as required by the stated method. Salinity uses f64 Newton evaluations for both public float types; collecting lint and round-trip checks while regeneration runs.
The corrected oracle run is still computing the independent sensitivity scales with two workers. All Rust target lints and the density round-trip property pass; waiting to replay the regenerated files.
Both regenerated files and all five focused tests pass. Starting the full required gate, including no_std, lint, documentation and unchanged regression suites.
All five ct_props3 tests pass in 0.51 seconds, including all 296 oracle rows. Checked the protected source, fixture and plan paths against the pre-run base; collecting the full gate result before handoff.
