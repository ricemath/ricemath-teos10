# Worker notes: TEOS10-MUTANTS-5-CT-PROPS-FLOAT

Plan: read src/ct_props.rs (sa_from_rho, ct_maxdensity) and src/float.rs (f32 from_f64),
write tests in tests/mutants_5_ct_props_float.rs that kill the 9 missed mutants, list any
equivalent ones in docs/mutants/5-ct-props-float.md, then run cargo mutants and tools/gate.sh.

- start: reading the code.
