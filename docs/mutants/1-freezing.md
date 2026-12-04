Previously uncaught: 25; killed: 19; equivalent: 3; unresolved: 3.

Validation uses cargo-mutants 27.1.0. Production code and generated fixtures
are unchanged. The unresolved cases are retained explicitly rather than
classified as equivalent from passing tests alone.

## Equivalent mutations

| Location in src/freezing.rs | Mutation | Code fact |
|---|---|---|
| 468:25, ct_freezing_first_derivatives | `*` to `/` | The enclosing `i == 1` branch has two SALINE rows, both with `k == 0`, so `powu` returns one regardless of its pressure argument. |
| 468:34, ct_freezing_first_derivatives | `*` to `+` | Both `i == 1` coefficients have pressure exponent zero, making this changed pressure argument irrelevant to `powu`. |
| 468:34, ct_freezing_first_derivatives | `*` to `/` | Both `i == 1` coefficients have pressure exponent zero, and `powu(x, 0)` returns one even when the changed argument overflows. |

## Unresolved surviving mutations

| Location in src/freezing.rs | Mutation | Current evidence |
|---|---|---|
| 290:13, sa_freezing_from_t | `<` to `<=` | The changed outcome requires an exactly zero Newton result; sampled pure-water roots were nonzero or errors. |
| 533:13, sa_freezing_from_ct | `<` to `==` | Negative Newton results would change the status, but the tested inputs either produced nonnegative roots or failed before this guard. |
| 533:13, sa_freezing_from_ct | `<` to `<=` | The pure-water tolerance returns zero before Newton; no exactly zero Newton result was found outside that tolerance. |

These observations do not prove equivalence over every accepted finite input.
The row remains incomplete until these three cases are killed or proved equivalent.

## Killed mutations

Every test named below is in `tests/mutants_1_freezing.rs`.

| Location in src/freezing.rs | Mutation | Regression evidence |
|---|---|---|
| 82:31, t_freezing | `-` to `+` | `extended_salinity_round_trip_f64` and `extended_salinity_round_trip_f32` check freezing inversion at extended salinities. |
| 82:36, t_freezing | `*` to `+` | The same extended-salinity round trips expose the wrong Newton slope. |
| 275:10, sa_freezing_from_t | `>` to `>=` | `pure_water_temperature_inverse_boundary` checks that equality does not report above-pure-water temperature. |
| 290:13, sa_freezing_from_t | `<` to `==` | `in_situ_pure_water_root_sign_f64` rejects successful negative salinity results across pure-water boundary inputs. |
| 516:67, sa_freezing_from_ct | `+` to `*` | `ct_tolerance_edges_f64` and `ct_tolerance_edges_f32` check both documented slack endpoints. |
| 516:67, sa_freezing_from_ct | `+` to `-` | The same CT tolerance tests check the full absolute-temperature slack. |
| 517:11, sa_freezing_from_ct | `>` to `>=` | The CT tolerance tests require zero at the exact upper endpoint. |
| 529:41, sa_freezing_from_ct | `+` to `-` | The CT tolerance tests require a positive salinity just below the lower endpoint. |
| 529:51, sa_freezing_from_ct | `*` to `/` | The same below-tolerance inputs exercise continuation through a negative Newton iterate. |
| 561:67, pressure_freezing_ct | `+` to `*` | The CT tolerance tests check pressure inversion at both slack endpoints. |
| 561:67, pressure_freezing_ct | `+` to `-` | The same pressure boundary checks require the documented absolute-temperature slack. |
| 562:11, pressure_freezing_ct | `>` to `>=` | The CT tolerance tests require zero pressure at the exact upper endpoint. |
| 575:61, pressure_freezing_ct | `*` to `+` | The CT boundary tests exercise pressure iteration below surface freezing. |
| 575:61, pressure_freezing_ct | `*` to `/` | `pressure_inverse_at_depth` checks pressure recovery at 10000 and 20000 dbar. |
| 576:50, pressure_freezing_ct | `+` to `-` | `negative_pressure_root_is_rejected` requires the specific negative-pressure error after continuation. |
| 576:60, pressure_freezing_ct | `*` to `/` | The same error-status test distinguishes incorrect continuation from the real root rejection. |
| 580:13, pressure_freezing_ct | `<` to `<=` | `exact_negative_pressure_tolerance_returns_zero` checks the inclusive -1e-6 dbar endpoint. |
| 580:13, pressure_freezing_ct | `<` to `==` | `negative_pressure_root_is_rejected` checks roots below the allowed negative tolerance. |
| 580:27, pressure_freezing_ct | delete `-` | The CT boundary tests check small positive pressure below the surface-freezing tolerance. |

## Validation

Given either precision and CT at the documented slack endpoints, when the CT
inverses run, then the result is zero; above the upper endpoint it is `NoValue`,
and below the lower endpoint it is positive (`ct_tolerance_edges_f64` and
`ct_tolerance_edges_f32`). Given the negative pressure tolerance endpoint,
when pressure inversion runs, then the result has positive-zero bits
(`exact_negative_pressure_tolerance_returns_zero`).

A full sweep examined 247 mutations against the freezing, freezing2, freezing3,
melting, and mutants_1_freezing test targets; an iteration then tested survivors
with the full package test suite. Commands retain two workers and a two-task
jobserver limit to obey the repository CPU limit. The cumulative result is 218 caught, 23 unviable, and six missed: the three
proven equivalents and three unresolved guards above; no timeout was reported.
The final gate exited zero with `GATE GREEN`, including all 14 new tests,
Clippy, fixture integrity, the full workspace suite, and no_std tests.

No fixture values were added. Expectations use exact zero, error values,
documented tolerance boundaries, continuity, and inverse properties. The
endpoint test records input bits found by selecting a public derivative value
whose negative extrapolation reaches exactly -1e-6 dbar; it copies no solver
formula into the regression test.


The sweep command was `CARGO_NET_OFFLINE=true nice -n 10 cargo mutants
-p ricemath-teos10 -f src/freezing.rs --no-shuffle -j 2 --jobserver-tasks 2
-o target/mutants-freezing-selected -C --test=freezing -C --test=freezing2
-C --test=freezing3 -C --test=melting -C --test=mutants_1_freezing`.
The subsequent full-package command used the same options and output directory,
removed every `-C --test=...` selection, and added `--iterate`; it examined all
seven remaining survivors, caught the exact pressure endpoint mutation, and
left the six entries documented above.
