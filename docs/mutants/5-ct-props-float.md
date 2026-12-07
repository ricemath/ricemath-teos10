Mutants not caught before this row: 9; killed by this row: 1; listed as equivalent: 8.

# Mutants of src/ct_props.rs and src/float.rs

## Killed

| Location | Mutation | Test |
|---|---|---|
| src/ct_props.rs:734 col 11 (`sa_from_rho`) | `rho < pure` to `rho <= pure` | `sa_from_rho_density_equal_to_pure_water_is_zero_salinity` in `tests/mutants_5_ct_props_float.rs`: at `rho == pure` the real code returns `Ok(+0)` and the mutant returns `NoValue`. |

## Equivalent

| Location | Mutation | Why no test can see it |
|---|---|---|
| src/ct_props.rs:782 col 14 (`ct_maxdensity`) | `left > 0.0` to `left >= 0.0` | Line 776 returns early when `left == 0.0` (also for `-0.0`), and `alpha` returns an error for a nonfinite value, so `left` is never zero here and `>` equals `>=`. |
| src/ct_props.rs:782 col 31 (`ct_maxdensity`) | `right > 0.0` to `right >= 0.0` | Line 779 returns early when `right == 0.0`, so `right` is never zero here and `>` equals `>=`. |
| src/ct_props.rs:793 col 20 (`ct_maxdensity`) | `at_mid > 0.0` to `at_mid >= 0.0` | Line 789 returns when `at_mid == 0.0`, so `at_mid` is never zero at line 793. |
| src/ct_props.rs:793 col 36 (`ct_maxdensity`) | `left > 0.0` to `left >= 0.0` | `left` starts nonzero (line 776) and is only set to an `at_mid` that passed the zero check of line 789, so it is never zero. |
| src/float.rs:168 col 25 (`<f32 as Float>::from_f64`) | `0x7f80_0000 \| (fraction >> 29)` to `^` | `fraction` has 52 bits, so `fraction >> 29` occupies bits 0 to 22 only and shares no bit with `0x7f80_0000` (bits 23 to 30); OR equals XOR on disjoint bits. |
| src/float.rs:175 col 40 (`<f32 as Float>::from_f64`) | `fraction \| (1 << 52)` to `^` | `fraction` is masked to bits 0 to 51 at line 164, so it shares no bit with `1 << 52`. |
| src/float.rs:177 col 37 (`<f32 as Float>::from_f64`) | `exponent < 897` to `exponent <= 897` | At `exponent == 897` both branches give the same shift: `926 - 897 == 29`. |
| src/float.rs:188 col 44 (`<f32 as Float>::from_f64`) | `sign \| magnitude` to `^` | `sign` is bit 31 only, and `magnitude` is at most `0x7fff_ffff` (NaN branch) or `255 << 23` (rounded branch with exponent at most 1150), so the two share no bit. |

The tests `ct_maxdensity_result_is_at_the_sign_change_of_alpha`,
`f32_from_f64_matches_the_language_conversion_at_field_limits` and
`f32_from_f64_keeps_nan_sign_and_high_payload` check the same code at its limits (root within one
ulp, the least normal binary32 value, overflow to infinity, ties, subnormals, NaN payload and sign);
they pass with the real code and with each equivalent mutant above.
