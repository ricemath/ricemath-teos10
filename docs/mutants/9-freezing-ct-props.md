Mutants not caught before this row: 17; killed by this row: 1; listed as equivalent: 16.

Killed: src/ct_props.rs sa_from_rho, `sa < 0.0` to `<=`, by test `pure_water_density_gives_exactly_zero_salinity` (the root for pure-water density is exactly 0.0).

| Location | Mutation | Reason |
|---|---|---|
| src/ct_props.rs ct_maxdensity, `(left > 0.0) == (right > 0.0)` (2 mutants) | `>` to `>=` | A value of 0.0 for `left` or `right` returns in the two `== 0.0` checks before this line. |
| src/ct_props.rs ct_maxdensity, `(at_mid > 0.0) == (left > 0.0)` (2 mutants) | `>` to `>=` | `at_mid == 0.0` returns earlier in the loop, and `left` is never 0.0 (checked before the loop, and later set only from a nonzero `at_mid`). |
| src/float.rs f32 from_f64, `0x7f80_0000 \| (fraction >> 29)` | `\|` to `^` | `fraction >> 29` has at most 23 bits and 0x7f80_0000 has only bits 23 to 30, so the bits never overlap. |
| src/float.rs f32 from_f64, `fraction \| (1_u64 << 52)` | `\|` to `^` | `fraction` is masked to 52 bits, so bit 52 is never set in it. |
| src/float.rs f32 from_f64, `exponent < 897` | `<` to `<=` | At exponent 897 the shift is `926 - 897 = 29`, the same value as the other branch. |
| src/float.rs f32 from_f64, `sign \| magnitude` | `\|` to `^` | `sign` is bit 31 only and `magnitude` is at most 0x7f80_0000, so the bits never overlap. |
| src/freezing.rs sa_freezing_from_t, `root < T::ZERO` (2 mutants) | `<` to `<=`, `<` to `==` | The pure-water check above rejects every t that could give a negative root, and Newton fails with NoConvergence for t at or just below the pure-water point, so the guard sees no root of zero or less. |
| src/freezing.rs ct_freezing_first_derivatives, `* powu(p ..., k)` after `powu(t ..., j)` | `*` to `/` | Every SALINE row with i == 1 has k == 0, so `powu(p ..., k)` is exactly 1.0 and dividing by 1.0 gives the same bits. |
| src/freezing.rs ct_freezing_first_derivatives, `p * T::from_f64(1e-4)` (2 mutants) | `*` to `+`, `*` to `/` | Every SALINE row with i == 1 has k == 0, so `powu` ignores its base and returns 1.0. |
| src/freezing.rs sa_freezing_from_ct, `root < T::ZERO` (2 mutants) | `<` to `<=`, `<` to `==` | The checks above return an error above the pure-water limit and zero within the slack, so Newton runs only below the limit and its root is positive. |
| src/freezing.rs pressure_freezing_ct, `root < -1e-6` | `<` to `<=` | The two forms differ only for a root exactly equal to -1e-6, which no input of the checked range gives. |
