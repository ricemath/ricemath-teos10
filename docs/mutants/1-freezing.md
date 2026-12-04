Previously uncaught: 25; killed: 13; equivalent: 3; unresolved: 9.

The focused run uses cargo-mutants 27.1.0 and the regression test target
`mutants_1_freezing`; final validation is still in progress.
Only tests and this report change; production code and fixtures remain unchanged.

## Equivalent mutations

| Location in src/freezing.rs | Mutation | Code fact |
|---|---|---|
| 468:25, ct_freezing_first_derivatives | `*` to `/` | This expression belongs to `i == 1`, whose two SALINE rows both have `k == 0`, so `powu` returns one regardless of its pressure argument. |
| 468:34, ct_freezing_first_derivatives | `*` to `+` | Both `i == 1` coefficients have pressure exponent zero, making this changed pressure argument irrelevant to `powu`. |
| 468:34, ct_freezing_first_derivatives | `*` to `/` | Both `i == 1` coefficients have pressure exponent zero, and `powu(x, 0)` returns one even when the changed argument overflows. |

## Surviving mutations requiring further analysis

These are not classified as equivalent merely because the tests pass.

| Location in src/freezing.rs | Mutation | Current evidence |
|---|---|---|
| 290:13, sa_freezing_from_t | `<` to `==` | Pure-water roots can be affected by Gibbs cancellation; root-sign tests are being validated. |
| 290:13, sa_freezing_from_t | `<` to `<=` | The changed outcome requires an exactly zero Newton result; the sampled pure-water roots were nonzero or errors. |
| 533:13, sa_freezing_from_ct | `<` to `==` | The pure-water tolerance returns before Newton, and the tested lower CT values produce positive roots. |
| 533:13, sa_freezing_from_ct | `<` to `<=` | The tolerance returns zero before Newton, so the tested Newton roots are strictly positive. |
| 575:61, pressure_freezing_ct | `*` to `/` | This changes the derivative evaluation pressure and can change convergence; deeper pressure inversions are being validated. |
| 576:50, pressure_freezing_ct | `+` to `-` | The continuation term vanishes when `u == q`, which holds on the tested Newton paths. |
| 576:60, pressure_freezing_ct | `*` to `/` | The continuation term vanishes when `u == q`, and the checked slope is finite and nonzero on tested paths. |
| 580:13, pressure_freezing_ct | `<` to `==` | The changed outcome requires a negative returned root; tested admissible CT values produced positive roots. |
| 580:13, pressure_freezing_ct | `<` to `<=` | The changed outcome requires a root exactly equal to -1e-6 dbar, outside the tested positive-root paths. |

## Regression coverage

Given CT at either documented tolerance edge, when either CT inverse runs,
then it returns exact zero; above the upper edge it returns `NoValue`, and
below the lower edge it returns a positive result (`ct_tolerance_edges_f64`
and `ct_tolerance_edges_f32` in `tests/mutants_1_freezing.rs`).

Given dilute or concentrated seawater, when freezing and inversion run,
then the derivative joins its pure-water limit and the salinity round trip
holds in both precisions (the derivative and extended-salinity tests).
The pure-water in-situ tests also check the upper-limit error reason and
ensure every successful salinity result is nonnegative.

No fixture values were added or copied; expectations use exact zero,
documented tolerance boundaries, continuity, and inverse properties.
