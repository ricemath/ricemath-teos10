Previously uncaught: 28; killed by this row: 19; equivalent: 6; unresolved: 3.

# Mutation row 4: `src/freezing.rs`

Tool: cargo-mutants, run as
`CARGO_NET_OFFLINE=true cargo mutants -p ricemath-teos10 -f src/freezing.rs --no-shuffle -j 4 -o target/mutants-freezing`.
Line numbers are those of the base of this row (the test module is added after line 850).

## Killed

| Location | Mutations | Test |
| --- | --- | --- |
| 65 `EnergySum::add` | `+` to `-` | `freezing::tests::add_moves_the_low_parts_into_the_high_part` |
| 87, 88 `EnergySum::mul` | `+` to `-`; `+` to `*`, `+` to `-` | `freezing::tests::mul_keeps_every_cross_term` |
| 95 `EnergySum::div` col 47 | `+` to `*` | `freezing::tests::div_keeps_the_remainder_of_one_third` |
| 99 `EnergySum::rounded` | `+` to `-` | `freezing::tests::rounded_adds_the_low_part` |
| 149, 152, 155 `IceEnergy::ln` | all 13 listed | `freezing::tests::ln_adds_the_first_order_low_correction` |

The tests use exact values: 1 + 2^-52, (2 + 1)(4 + 3) = 21, 3 fl(1/3) = 1 - 2^-54, and
dz / z = (11 + 2i) / 25 for z = 3 + 4i, dz = 1 + 2i.

## Equivalent

| Location | Mutation | Why it is equal |
| --- | --- | --- |
| 694 `ct_freezing_first_derivatives` col 25 | `*` to `/` | Every `SALINE` term with `i == 1` has `k == 0` (`src/generated/coefficients.rs` lines 54, 55), so the factor is `powu(_, 0) = 1` and multiplying or dividing by it is the same. |
| 694 col 34 | `*` to `+` | The same `k == 0` makes `powu(p + 1e-4, 0) = 1`, so the base does not matter. |
| 694 col 34 | `*` to `/` | The same `k == 0` makes `powu(p / 1e-4, 0) = 1`. |
| 765 `sa_freezing_from_ct` col 13 | `<` to `<=` | A `ct` at or above `limit - slack` returns 0 before the solve, and below it the root of the extended residual is at least about 5e-11 g/kg (`tests/mutants_4_freezing.rs`), so the root is never exactly 0. |
| 765 col 13 | `<` to `==` | For the same reason the root is never negative, so the check never fires in the real code or in the mutant. |
| 818 `pressure_freezing_ct` col 13 | `<` to `<=` | The root is `u * 1e4` with `u` from the solve, and below the zero band it is at least about 5e-9 dbar, so it never equals exactly `-1e-6`. |

## Unresolved

| Location | Mutation | Reason |
| --- | --- | --- |
| 95 `EnergySum::div` col 47 | `+` to `-` | The remainder is renormalized by `add`, so `|remainder.lo| <= ulp(remainder.hi) / 2`; the sign of it moves the correction by at most one ulp of the low word, below the 2^-106 accuracy of the pair. No exact reference was found. |
| 492 `sa_freezing_from_t` col 13 | `<` to `<=` | No input was found that makes the Newton solve return a root at or below 0: a scan of `t` from `t_freezing(0, p)` down by a few ulp (p 0 to 10^4, f64 and f32) ends in `NoConvergence`. |
| 492 col 13 | `<` to `==` | Same as above: no negative root was reached. |

## Timeouts (over 120 s)

| Location | Mutation | Loop limit |
| --- | --- | --- |
| 508 `enthalpy_parts` col 17 | `*` to `/` | The loops on this path are `solve::newton` (50 steps, `STEPS` in `src/solve.rs`) in `melting_ice_into_seawater` and the inversions in `t_from_ct` and `pt_from_ct`; the mutant changes only a value, so a long run comes from the tests, not from a loop with no limit. |
| 553 `melting_ice_sa_ct_ratio` col 21 | `/` to `*` | This line is outside any loop of `src/` and changes only the returned value; no loop of `src/` runs without a limit. |

## Note on the real code

`sa_freezing_from_t(t_freezing(0, p), p)` and a few ulp below it give `NoConvergence`, while the
pure-water point has the exact answer SA = 0. This row does not change the code.
