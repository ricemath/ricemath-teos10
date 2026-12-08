# Worker notes: TEOS10-MUTANTS-6-FREEZING-CT-PROPS-FLOAT

Plan: read the 18 missed mutant sites in freezing.rs, ct_props.rs, float.rs; write boundary tests in
tests/mutants_6_freezing_ct_props.rs (public fns) or cfg(test) modules (private fns); list
equivalent mutants in docs/mutants/6-freezing-ct-props.md; run cargo mutants on the three files and tools/gate.sh.
Why: the mutation run left 18 mutants alive; tests must pin the boundaries and operators.

- Start: reading sites.
