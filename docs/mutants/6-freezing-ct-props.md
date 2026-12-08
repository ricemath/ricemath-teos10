Mutants not caught before this row: 18; killed by this row: 1; listed as equivalent: 11 (6 more are unresolved, see below).

# Mutation row 6: `src/freezing.rs`, `src/ct_props.rs`, `src/float.rs`

Line and column numbers are those of the base of this row (cargo-mutants 27.1.0 list of the row).
cargo-mutants could not be run in this session (the command was refused by the session
permissions), so each mutant was checked by hand: the change was made, the tests were run,
and the change was undone.

## Killed

| Location | Mutation | Test |
| --- | --- | --- |
| `src/freezing.rs:95` col 47, `EnergySum::div` | `remainder.hi + remainder.lo` to `-` | `freezing::tests::div_adds_a_low_remainder_at_a_power_of_two` |

The test divides the pair (1, 2^-106) by (1, -2^-53). The remainder is the pair (2^-53, 2^-106):
2^-53 + 2^-106 is a tie that rounds to the even value 2^-53, but 2^-53 - 2^-106 is a double.
So the real code gives the quotient pair (1, 2^-53) and the mutant gives (1, 2^-53 - 2^-106).
The exact quotient is 1 + 2^-53 + 2^-105 + O(2^-159), so the real result is the nearer one.
With the mutation made by hand this test fails and the five other tests of the module pass.

## Equivalent

| Location | Mutation | Why it is equal |
| --- | --- | --- |
| `src/ct_props.rs:782` col 14, `ct_maxdensity` | `left > 0.0` to `>=` | Line 776 returns early when `left == 0.0` (also `-0.0`) and `alpha` returns an error for a nonfinite value, so `left` is never zero here. |
| `src/ct_props.rs:782` col 31, `ct_maxdensity` | `right > 0.0` to `>=` | Line 779 returns early when `right == 0.0`, so `right` is never zero here. |
| `src/ct_props.rs:793` col 20, `ct_maxdensity` | `at_mid > 0.0` to `>=` | Line 790 returns when `at_mid == 0.0`, so `at_mid` is never zero at line 793. |
| `src/ct_props.rs:793` col 36, `ct_maxdensity` | `left > 0.0` to `>=` | `left` starts nonzero (line 776) and is only set to an `at_mid` that passed the zero check of line 790. |
| `src/float.rs:168` col 25, `<f32 as Float>::from_f64` | `0x7f80_0000 \| (fraction >> 29)` to `^` | `fraction >> 29` uses bits 0 to 22 only and `0x7f80_0000` uses bits 23 to 30, and OR equals XOR on disjoint bits. |
| `src/float.rs:175` col 40, `<f32 as Float>::from_f64` | `fraction \| (1 << 52)` to `^` | `fraction` is masked to bits 0 to 51 at line 164, so it has no bit in common with `1 << 52`. |
| `src/float.rs:177` col 37, `<f32 as Float>::from_f64` | `exponent < 897` to `<=` | At `exponent == 897` both branches give the same shift, because `926 - 897 == 29`. |
| `src/float.rs:188` col 44, `<f32 as Float>::from_f64` | `sign \| magnitude` to `^` | `sign` is bit 31 only and `magnitude` is below `2^31` in every branch (at most `0x7fff_ffff`, or `253 << 23` plus a 24-bit significand), so they have no bit in common. |
| `src/freezing.rs:694` col 25, `ct_freezing_first_derivatives` | `*` to `/` | Both `SALINE` terms with `i == 1` have `k == 0` (`src/generated/coefficients.rs` lines 54, 55), so the factor is `powu(_, 0) = 1`. |
| `src/freezing.rs:694` col 34, `ct_freezing_first_derivatives` | `*` to `+` | The same `k == 0` makes `powu(p + 1e-4, 0) = 1`, so the base has no effect. |
| `src/freezing.rs:694` col 34, `ct_freezing_first_derivatives` | `*` to `/` | The same `k == 0` makes `powu(p / 1e-4, 0) = 1`, so the base has no effect. |

## Unresolved

These mutants change only the result for a Newton root that is exactly zero (or negative).
`solve::newton` returns the iterate after its last step without a new evaluation, so the
code alone does not exclude such a root; no input that gives one was found.

| Location | Mutation | Why no test was written |
| --- | --- | --- |
| `src/ct_props.rs:734` col 11, `sa_from_rho` | final `sa < 0.0` to `<=` | `rho == pure` returns at line 713 before the solve, and for `rho > pure` the root is at least about `ulp(rho) / (rho beta)`, near 1e-13 g/kg; a returned exact zero needs a last step equal to the iterate. |
| `src/freezing.rs:492` col 13, `sa_freezing_from_t` | `root < 0` to `<=` | The residual is NaN for a negative salinity, so a zero or negative result can only come from the last step; at and just below `t_freezing(0, p)` the solve ends in `NoConvergence` (see the note below). |
| `src/freezing.rs:492` col 13, `sa_freezing_from_t` | `root < 0` to `==` | Same reason: no input was found that gives a negative root. |
| `src/freezing.rs:765` col 13, `sa_freezing_from_ct` | `root < 0` to `<=` | A `ct` at or above `limit - slack` returns 0 before the solve; below it the extended residual is positive for every negative salinity, and the root is at least about `slack / abs(slope)`, near 5e-11 g/kg. |
| `src/freezing.rs:765` col 13, `sa_freezing_from_ct` | `root < 0` to `==` | Same reason: the root is positive, so neither check fires for the inputs found. |
| `src/freezing.rs:818` col 13, `pressure_freezing_ct` | `root < -1e-6` to `<=` | The root is `u * 1e4` with `u` from the solve, and below the zero band it is at least about 5e-9 dbar, so it was never exactly `-1e-6`. |

## Note on the real code

`sa_freezing_from_t(t_freezing(0, p), p)` gives `NoConvergence`, while the exact answer is
SA = 0 (also written in `docs/mutants/4-freezing.md`). This row does not change the code.
