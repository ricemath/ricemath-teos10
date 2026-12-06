Previously uncaught: 13; killed: 2; equivalent: 7; unresolved: 4.

Production code and generated fixtures are unchanged. Equivalence below follows
from the code, not from a failure to find a distinguishing input.

| Location | Mutation | Reason |
|---|---|---|
| `src/ct_props.rs:674:14`, `ct_maxdensity` | `left > 0` to `left >= 0` | The preceding `left == 0` return excludes both signed zeros and `alpha` rejects nonfinite values. |
| `src/ct_props.rs:674:31`, `ct_maxdensity` | `right > 0` to `right >= 0` | The preceding `right == 0` return excludes both signed zeros and `alpha` rejects nonfinite values. |
| `src/ct_props.rs:685:20`, `ct_maxdensity` | `at_mid > 0` to `at_mid >= 0` | The preceding `at_mid == 0` return excludes both signed zeros and `alpha` rejects nonfinite values. |
| `src/ct_props.rs:685:36`, `ct_maxdensity` | `left > 0` to `left >= 0` | `left` starts nonzero and is only replaced by a finite `at_mid` after its zero return. |
| `src/freezing.rs:468:25`, `ct_freezing_first_derivatives` | `*` to `/` | Both `SALINE` entries with `i == 1` have `k == 0`, so the right operand is exactly one. |
| `src/freezing.rs:468:34`, `ct_freezing_first_derivatives` | `*` to `+` | Both `i == 1` entries have `k == 0`, and `powu` returns one without inspecting the changed pressure argument. |
| `src/freezing.rs:468:34`, `ct_freezing_first_derivatives` | `*` to `/` | Both `i == 1` entries have `k == 0`, and `powu` returns one even if the changed pressure argument overflows. |

The following survivors remain unresolved; sampling is not a proof of equivalence.

| Location | Mutation | Remaining question |
|---|---|---|
| `src/ct_props.rs:632:11`, `sa_from_rho` | `<` to `<=` | A zero final Newton update distinguishes these predicates, but the early pure-water return and the residual's rejection of zero do not exclude a zero updated iterate returned before another evaluation. |
| `src/freezing.rs:290:13`, `sa_freezing_from_t` | `<` to `<=` | A zero returned Newton iterate distinguishes the guards, but no successful exact-zero iterate was found in the pure-water searches. |
| `src/freezing.rs:533:13`, `sa_freezing_from_ct` | `<` to `<=` | The tolerance returns zero before Newton, but whether a final updated iterate can reach zero outside that tolerance is unresolved. |
| `src/freezing.rs:533:13`, `sa_freezing_from_ct` | `<` to `==` | A negative or zero Newton result distinguishes these predicates, but no such result outside the tolerance was found. |

The two killed mutations are `src/salinity.rs:125:11` (`sa_from_sp`, `<` to
`<=`) and `src/salinity.rs:165:11` (`sp_from_sa`, `<` to `<=`).
Given a reference salinity exactly cancelled by its anomaly, when the public
conversion runs, then it succeeds with positive-zero bits; given equal Absolute
Salinity and anomaly, the inverse also succeeds with positive-zero bits.
`tests/mutants_3_freezing_ct_props.rs` proves these outcomes in
`cancelling_anomalies_return_zero_f64` and `cancelling_anomalies_return_zero_f32`.
Expectations use exact cancellation, not typed fixture values.

An initial full 390-mutant sweep passed its baseline and was interrupted because
its projected runtime exceeded the session budget. A focused cargo-mutants
27.1.0 run selected all thirteen original locations and operators with two
workers and a two-task jobserver: 2 caught, 11 missed, no timeout or unviable
mutation. Every missed mutation is in a table above. This is not a completed
full sweep, and the four unresolved guards keep this row incomplete.

The additional signed-zero tests preserve negative-zero output bits and require
`NoValue` for a negative residual one subnormal below zero in each precision.
All four final tests finish in under 0.01 seconds total in the focused run.
The exploration covered 200000 pure-water freezing inputs in each precision,
without finding an exact-zero Newton result; those exploratory loops are not
part of the delivered test suite.
The adjacent-density search also checked three densities above pure water at
200000 deterministic CT/pressure pairs without finding a successful zero root;
this remains sampling evidence, not an equivalence argument.

The final targeted rerun used the new test target plus `mutants_1_freezing`,
`mutants_2_float_ct_props`, `freezing`, `freezing2`, `freezing3`, `ct_props3`
and `salinity`. All thirteen original operators were selected by location and
replacement using `-F`; the result was again 2 caught, 11 missed, no timeout
or unviable mutation, in five minutes. The unmutated baseline passed.

Validation: the four new tests pass in both standard and no_std modes, and
formatting, Clippy, lint standard v1, fixture integrity, workspace tests and
binding checks through Excel pass. Two full gate attempts reached the XLL
Wine harness and exited 1 because Wine could not create its server directory
under read-only `/run/user/1000`; neither printed `GATE GREEN`.
The second attempt set both `XDG_CACHE_HOME="$PWD/target/check-cache"` and
`XDG_RUNTIME_DIR="$PWD/target/runtime"`, but Wine still selected the read-only
runtime location. No gate configuration or protected file was changed.
