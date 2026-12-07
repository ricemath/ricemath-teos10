# Worker notes: TEOS10-MUTANTS-5-CT-PROPS-FLOAT

Plan: read src/ct_props.rs (sa_from_rho, ct_maxdensity) and src/float.rs (f32 from_f64),
write tests in tests/mutants_5_ct_props_float.rs that kill the 9 missed mutants, list any
equivalent ones in docs/mutants/5-ct-props-float.md, then run cargo mutants and tools/gate.sh.

- start: reading the code.
- analysis: 1 mutant killable (sa_from_rho rho == pure boundary); the 8 others are equivalent (disjoint bits, early zero returns, equal shift at exponent 897). Wrote tests and docs/mutants/5-ct-props-float.md.
- first gate run: clippy rejected `as f32` and hex grouping; replaced with expected bits from exact binary arithmetic.
- last: tools/gate.sh ends GATE GREEN, 4 new tests pass in 0.11 s. cargo-mutants could not be run (cargo not on PATH of this shell; full path needs approval).
- 2026-12-07T22:44:59Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/mutants/5-ct-props-float.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-17069e6fafcc434c8dec2dc811b76df3.md, tests/mutants_5_ct_props_float.rs.
- 2026-12-07T22:47:30Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/mutants/5-ct-props-float.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-17069e6fafcc434c8dec2dc811b76df3.md, tests/mutants_5_ct_props_float.rs.
- 2026-12-07T22:48:30Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/mutants/5-ct-props-float.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-17069e6fafcc434c8dec2dc811b76df3.md, tests/mutants_5_ct_props_float.rs.
- 2026-12-07T22:49:30Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/mutants/5-ct-props-float.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-17069e6fafcc434c8dec2dc811b76df3.md, tests/mutants_5_ct_props_float.rs.
