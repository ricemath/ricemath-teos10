# Worker notes: TEOS10-MUTANTS-6-FREEZING-CT-PROPS-FLOAT

Plan: read the 18 missed mutant sites in freezing.rs, ct_props.rs, float.rs; write boundary tests in
tests/mutants_6_freezing_ct_props.rs (public fns) or cfg(test) modules (private fns); list
equivalent mutants in docs/mutants/6-freezing-ct-props.md; run cargo mutants on the three files and tools/gate.sh.
Why: the mutation run left 18 mutants alive; tests must pin the boundaries and operators.

- Start: reading sites.
- Killed EnergySum::div `+`→`-` with a tie remainder (1,2^-106)/(1,-2^-53); confirmed by hand mutation.
- cargo mutants run refused by session permissions; worked by hand as the task allows.
- Wrote docs/mutants/6-freezing-ct-props.md: 1 killed, 11 equivalent, 6 unresolved Newton zero-root guards.
- Next: tools/gate.sh.
- Last: tools/gate.sh exit 0, GATE GREEN. 6 Newton zero-root guards stay unresolved (no input found).
- 2026-12-08T08:54:15Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: docs/mutants/6-freezing-ct-props.md, docs/worker-notes/demand-6ddfddd9dbfd4770b6cd109a6c4ff4e5.md, src/freezing.rs.
- 2026-12-08T08:55:15Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/mutants/6-freezing-ct-props.md, docs/worker-notes/demand-6ddfddd9dbfd4770b6cd109a6c4ff4e5.md, src/freezing.rs.
- 2026-12-08T08:56:16Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: docs/mutants/6-freezing-ct-props.md, docs/worker-notes/demand-6ddfddd9dbfd4770b6cd109a6c4ff4e5.md, src/freezing.rs.
- 2026-12-08T08:57:16Z launcher: no commit for 60 s; 421 s elapsed. Files changed so far: docs/mutants/6-freezing-ct-props.md, docs/worker-notes/demand-6ddfddd9dbfd4770b6cd109a6c4ff4e5.md, src/freezing.rs.
