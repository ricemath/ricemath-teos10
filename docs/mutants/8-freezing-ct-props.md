Mutants not caught before this row: 17; killed by this row: 0; listed as equivalent: 17.

Locations are at the head of this row. Cargo-mutants could not be re-run in this session, so each entry was checked by reading the code (the two `ct_freezing_first_derivatives` mutants of the `*` kind were also applied by hand and the tests passed).

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/ct_props.rs 734 `sa_from_rho` | `sa < 0.0` to `<=` | The only exact-zero root has `rho` bit-equal to pure water, and the check on `to_bits` returns `Ok(0.0)` before the solver runs; one ulp above gives a root near 1e-13, never exactly 0. |
| src/ct_props.rs 782 `ct_maxdensity` (col 14, col 31) | `left > 0.0` and `right > 0.0` to `>=` | `left == 0.0` and `right == 0.0` return earlier, so both values are nonzero here and `>` equals `>=`. |
| src/ct_props.rs 793 `ct_maxdensity` (col 20, col 36) | `at_mid > 0.0` and `left > 0.0` to `>=` | `at_mid == 0.0` returns earlier in the loop and `left` is nonzero (checked before the loop, and only set to a nonzero `at_mid`), so `>` equals `>=`. |
| src/float.rs 168 `f32::from_f64` | `\|` to `^` (first) | `0x7f80_0000` and `fraction >> 29` (23 bits) share no set bit, so OR equals XOR. |
| src/float.rs 175 | `\|` to `^` | `fraction` has only the low 52 bits and `1 << 52` is a different bit, so OR equals XOR. |
| src/float.rs 177 | `exponent < 897` to `<=` | At `exponent == 897` the shift is `926 - 897 = 29`, the same as the other branch. |
| src/float.rs 188 | `sign \| magnitude` `\|` to `^` | `sign` is bit 31 only and `magnitude` stays below `0x8000_0000` (largest value `0x7f80_0000`), so OR equals XOR. |
| src/freezing.rs 492 `sa_freezing_from_t` (`<=`, `==`) | `root < ZERO` | The pure-water check before it rejects warmer `t`; for `t` just below it the solver reports `NoConvergence`, and above 0.01 K below it the root is positive, so no input found gives a zero or negative root. |
| src/freezing.rs 694 `ct_freezing_first_derivatives` (col 25 `/`; col 34 `+`, `/`) | `*` operators in the `i == 1` term | Only the two coefficients `(1,0,0)` and `(1,1,0)` have `i == 1`, both with `k == 0`, and `powu(x, 0)` is 1 for any finite `x`. |
| src/freezing.rs 765 `sa_freezing_from_ct` (`<=`, `==`) | `root < ZERO` | The guards before it return `0` when `ct >= limit - slack`; below that the root is about `slack/slope` (1e-11 or more) and positive, so no input found gives a zero or negative root. |
| src/freezing.rs 818 `pressure_freezing_ct` | `root < -1e-6` to `<=` | It differs only if the root is bit-equal to `-1e-6`; the guards return `0` for `ct >= limit - slack` and the root is positive below that, so it never nears the limit. |
