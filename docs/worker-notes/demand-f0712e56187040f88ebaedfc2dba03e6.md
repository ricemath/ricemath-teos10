Implement the eight ice property functions within the assigned file set.
Read the plan, provenance, and existing ice conventions before editing.
Start with a failing Rust test, generate independent oracle data, then implement.
Run focused tests and the project gate; preserve protected files.
Initial Rust test fails on missing functions/data as expected; adding the independent oracle generator next.
Implemented the eight functions and spec; generator uses existing Gibbs term-sum perturbation machinery without modifying it.
Both fixture replays and route P pass in 0.01 s; gate identified missing spec signatures, now added before rerunning.
Oracle agreement and focused tests pass; fixing lint-only findings and reducing additions to the 400-line limit.
All focused properties pass; full gate underway, with protected paths unchanged and additions kept within the row limit.
Complete: final focused tests pass in 0.01 s, final gate ends GATE GREEN, protected paths match base, and additions total 400 lines outside data including these notes.
- 2026-12-02T02:04:18Z launcher: no commit for 60 s; 428 s elapsed. Files changed so far: docs/worker-notes/demand-f0712e56187040f88ebaedfc2dba03e6.md, spec/ice_props2.yaml, src/ice.rs, tests/data/ice_props2.tsv, tests/data/ice_props2_f32.tsv, tests/ice_props2.rs, tools/oracle/gen_ice_props2.py.
