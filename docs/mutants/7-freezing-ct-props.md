Mutants not caught before: 17; killed: 0; listed as equivalent: 17 (11 by proof, 6 by argument).

`tests/mutants_7_freezing_ct_props.rs` checks the pure-water salinity derivative; it kills none of
these 17. Rows with basis "proof" follow from the code alone. Rows with basis "argument" rest on
the behaviour of the Newton iteration: no input that separates the mutant is known, but this is not
a proof.

| Location | Mutation | Basis | Reason |
| --- | --- | --- | --- |
| `src/float.rs`, `f32::from_f64`, non-finite magnitude | first `\|` to `^` | proof | `fraction >> 29` has only bits 0 to 22, which are zero in `0x7f80_0000`. |
| `src/float.rs`, `f32::from_f64`, `significand` | `\|` to `^` | proof | `fraction` is masked to bits 0 to 51, so bit 52 of `1 << 52` does not overlap it. |
| `src/float.rs`, `f32::from_f64`, `shift` | `<` to `<=` | proof | At `exponent == 897` both branches give 29, because `926 - 897 = 29`. |
| `src/float.rs`, `f32::from_f64`, `sign \| magnitude` | `\|` to `^` | proof | `sign` is bit 31 only and every branch gives a `magnitude` below `2^31`. |
| `src/ct_props.rs`, `ct_maxdensity`, bracket check, left side | `>` to `>=` | proof | `left == 0.0` has already returned, so `left > 0.0` equals `left >= 0.0`. |
| `src/ct_props.rs`, `ct_maxdensity`, bracket check, right side | `>` to `>=` | proof | `right == 0.0` has already returned. |
| `src/ct_props.rs`, `ct_maxdensity`, bisection, `at_mid` | `>` to `>=` | proof | `at_mid == 0.0` returns just before the comparison. |
| `src/ct_props.rs`, `ct_maxdensity`, bisection, `left` | `>` to `>=` | proof | `left` is the nonzero end value or an earlier nonzero `at_mid`. |
| `src/ct_props.rs`, `sa_from_rho`, last `sa < 0.0` | `<` to `<=` | argument | Only a Newton step `r / slope` equal to its trial bit for bit gives `sa == 0` (a density equal to pure water returns earlier), and a search of densities 1 to 59 ulps above pure water found none. |
| `src/freezing.rs`, `sa_freezing_from_t`, `root < 0` | `<` to `<=` | argument | The residual is not finite at a trial `s <= 0`, and near the pure-water limit the iteration ends in `NoConvergence`, so no search input gave a root at or below 0. |
| `src/freezing.rs`, `sa_freezing_from_t`, `root < 0` | `<` to `==` | argument | As in the row above: no input is known that gives a negative root. |
| `src/freezing.rs`, `sa_freezing_from_ct`, `root < 0` | `<` to `<=` | argument | `ct < limit - slack` here, so the residual is positive with a negative slope at every `s <= 0` and each step from there goes up toward a positive root. |
| `src/freezing.rs`, `sa_freezing_from_ct`, `root < 0` | `<` to `==` | argument | As in the row above: the root is never negative. |
| `src/freezing.rs`, `pressure_freezing_ct`, `root < -1e-6` | `<` to `<=` | argument | `ct < limit - slack` puts the root at a positive pressure, so a result of exactly `-1e-6` dbar would need an error far above the Newton stop tolerance. |
| `src/freezing.rs`, `ct_freezing_first_derivatives`, pure water, `dilution` term, `* powu(p ..., k)` | `*` to `/` | proof | Every `SALINE` row with `i == 1` has `k == 0`, and `powu(x, 0)` is 1 for any `x`. |
| `src/freezing.rs`, `ct_freezing_first_derivatives`, pure water, `dilution` term, `p * 1e-4` | `*` to `+` | proof | Every `SALINE` row with `i == 1` has `k == 0`, and `powu(x, 0)` is 1 for any `x`. |
| `src/freezing.rs`, `ct_freezing_first_derivatives`, pure water, `dilution` term, `p * 1e-4` | `*` to `/` | proof | Every `SALINE` row with `i == 1` has `k == 0`, and `powu(x, 0)` is 1 for any `x`. |
