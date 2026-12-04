Previously uncaught: 36; killed: 31; equivalent: 4; unresolved: 1.

The four comparisons below are equivalent for every reachable finite value.
`alpha` returns an error for nonfinite results, so NaNs cannot reach them.

| Location | Mutation | Reason |
|---|---|---|
| `src/ct_props.rs:674:14`, `ct_maxdensity` | `left > 0` to `left >= 0` | The preceding `left == 0` return excludes either signed zero before this comparison. |
| `src/ct_props.rs:674:31`, `ct_maxdensity` | `right > 0` to `right >= 0` | The preceding `right == 0` return excludes either signed zero before this comparison. |
| `src/ct_props.rs:685:20`, `ct_maxdensity` | `at_mid > 0` to `at_mid >= 0` | The preceding `at_mid == 0` return excludes either signed zero before this comparison. |
| `src/ct_props.rs:685:36`, `ct_maxdensity` | `left > 0` to `left >= 0` | `left` starts nonzero and is only replaced with an `at_mid` that passed the zero return. |

The following survivor is unresolved, rather than classified as equivalent.

| Location | Mutation | Reason |
|---|---|---|
| `src/ct_props.rs:632:11`, `sa_from_rho` | `sa < 0` to `sa <= 0` | Only a zero final Newton iterate distinguishes these predicates, and although the residual rejects zero through `beta`, Newton can return an updated iterate before evaluating that residual again, so this does not prove equivalence. |

Finishing this case requires an input that reaches that zero final iterate or
a proof that it is unreachable; adjacent density, adjacent temperature, and
extreme pressure probes found no distinguishing input.

The regression tests check signed-zero result bits, exact elementary identities,
NaN classification, derivative-order overflow, inverse round trips, Newton
function-evaluation counts, and exact complex quotients. No fixture was changed.

Existing production issue: in `sa_from_rho`, the first Newton trial can land
exactly at zero salinity. For CT = -2 and p = 1000, the tangent intercept from
SSO reproduces this without a stored reference value. `rho(0, ct, p)` succeeds,
but the residual then calls `beta(0, ct, p)`, which returns `InvalidInput: sa`.
Changing the residual guard from `<` to `<=` instead takes the restart path.
The error-status regression distinguishes these behaviors; this test-only row
leaves the production issue unchanged.

Existing convergence limitation: `ct_from_enthalpy` returns `NoConvergence`
for enthalpy computed at SA = 120, potential temperature = 80 and p = 10000,
and for SA = 35, CT = 10 at p = 50000 and p = 100000. The regression tests
check those error statuses rather than require a successful inverse; the
production iteration and its stop rule are unchanged.

Verification with cargo-mutants 27.1.0 selected all 36 original mutations by
location and operator, using two jobs and the library unit tests,
`tests/mutants_2_float_ct_props.rs`, and `tests/ct_props3.rs`: 31 caught and five
missed in four minutes. Every missed mutation is in a table above. The full
608-mutant invocation from the earlier attempt remains incomplete; this count
applies only to the original 36. The full gate passed with `GATE GREEN`, using
`XDG_CACHE_HOME="$PWD/target/check-cache"` because the default staticcheck cache
is not writable. The 12 regression tests pass in standard and no_std modes.
