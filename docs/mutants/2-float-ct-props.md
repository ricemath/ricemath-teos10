Previously uncaught: 36; killed: pending verification; equivalent: 4 proven so far.

The four comparisons below are equivalent for every reachable finite value.
`alpha` returns an error for nonfinite results, so NaNs cannot reach them.

| Location | Mutation | Reason |
|---|---|---|
| `src/ct_props.rs:674:14`, `ct_maxdensity` | `left > 0` to `left >= 0` | The preceding `left == 0` return excludes either signed zero before this comparison. |
| `src/ct_props.rs:674:31`, `ct_maxdensity` | `right > 0` to `right >= 0` | The preceding `right == 0` return excludes either signed zero before this comparison. |
| `src/ct_props.rs:685:20`, `ct_maxdensity` | `at_mid > 0` to `at_mid >= 0` | The preceding `at_mid == 0` return excludes either signed zero before this comparison. |
| `src/ct_props.rs:685:36`, `ct_maxdensity` | `left > 0` to `left >= 0` | `left` starts nonzero and is only replaced with an `at_mid` that passed the zero return. |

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

Verification is in progress; the full 608-mutant invocation was started and
interrupted because its measured runtime exceeds the session budget. A focused
invocation selects all 36 original mutations and runs the unit tests and the
mutation regression integration test.
