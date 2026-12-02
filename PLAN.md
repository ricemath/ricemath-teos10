# PLAN: ricemath-teos10

Status 2026-12-01: all rows of 0.1 done, waiting for the owner's publish.
Release 0.1.0 is not published; `publish = false` remains in place.
Owner release steps: `docs/release-checklist-0.1.md`.
Plan source: the owner's `ricemathplan` directory (domains/thermo-thermo-chem.md
row THERMO-6; 08-owner-decisions.md; 14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Scope of release 0.1

TEOS-10 seawater thermodynamics from the Gibbs functions, for `f32` and `f64`:

- The Gibbs function of seawater `g(SA, t, p)` (pure water part and saline part) and its derivatives up
  to the second order; the potential temperature at any reference pressure.
- From `(SA, t, p)`: in-situ density, specific volume, thermal expansion, haline contraction, isentropic
  and isothermal compressibility, sound speed, entropy, enthalpy, internal energy, isobaric heat
  capacity, the chemical potential of water, the relative chemical potential, the dilution coefficient.
- Conservative Temperature: potential enthalpy, CT from potential or in-situ temperature, and the
  inverses.
- From `(SA, CT, p)`: density, specific volume, expansion and contraction coefficients, sound speed,
  `sigma0`.
- Salinity: Reference Salinity from Practical Salinity and back; Absolute Salinity from Practical
  Salinity with a caller-given anomaly `delta_sa`, and back.
- The Gibbs function of ice Ih and its derivatives, the density of ice; the freezing temperature of
  air-free seawater (in-situ and Conservative); the buoyancy frequency `N^2` of two bottles and of a
  profile.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; dependency `libm` only, no dev-dependency, no other ricemath crate; lint standard v1.

Adjustments to the plan row (2026-12-01):

1. Gibbs function route only. The 75-term polynomial of the specific volume (the fast form of the GSW
   toolboxes) is not in 0.1: no source text of its 75 coefficients was read, and route X of each
   `(SA, CT, p)` function uses the exact Gibbs route. A later release can add it after a session reads
   the paper.
2. No Absolute Salinity Anomaly atlas (`delta_SA` from longitude, latitude and pressure). It is a large
   data file; the caller gives `delta_sa` (0 gives the Reference Salinity).
3. The freezing temperature is of air-free seawater (`saturation_fraction = 0` of the GSW toolboxes). The
   air-saturated correction is later.
4. `n_squared` takes the gravity from the caller (no latitude formula in 0.1).
5. The GSW-C source is on the source denylist (licence forbids modification). The gsw Python package is
   run only as a value oracle (route X); its source was not read.

Later, not in 0.1: the 75-term polynomial, the `delta_SA` atlas, air-saturated freezing, gravity from
latitude, geostrophic and dynamic height functions, ice-seawater equilibrium (melting, frazil), the
Python package and calculator pages, the platform matrix of the owner decision of 2026-11-28.

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `NAN`, `EPSILON`, `MAX`, `MANTISSA_DIGITS`) and operations the functions need (`abs`, `min`, `max`, `sqrt`, `exp`, `ln`, `ln_1p`, `atan2`, `hypot`, `is_nan`, `is_finite`, `from_f64`, `to_f64`). All math goes through `libm`. Crate-internal: `powu`, `from_u32`. |
| C2 | Units of TEOS-10: `sa` in g/kg, temperatures in degrees C (ITS-90), sea pressure `p` in dbar (absolute minus 10.1325 dbar). Results in SI units; a pressure derivative is per Pa. Constants in `src/constants.rs`: `SSO`, `UPS`, `CP0`, `T0`, `P0`, `DBAR_TO_PA`. |
| C3 | `Error` (`#[non_exhaustive]`, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`, `NoConvergence { reason }`. Input checks first, in the order of the arguments: `crate::error::check_state(sa, t, p)` (sa finite and >= 0, t finite, p finite and >= 0), `check_finite`, `check_non_negative`, `check_positive`; a function with an SA derivative needs `sa > 0`. A non-finite result is `NoValue` (`crate::error::value`). |
| C4 | Free functions in one module per row; function names follow the GSW names in snake case (`rho_t` is in-situ density from `t`, `rho` is from `CT`). The report row re-exports them at the crate root. |
| C5 | `crate::gibbs::gibbs_unchecked(ns, nt, np, sa, t, p)` is the one evaluation of the seawater Gibbs function: rows call it for every derivative they need (no copy of the polynomial). The coefficient tables are generated (`src/generated/coefficients.rs`). |
| C6 | The private Newton iteration `crate::solve::newton(f, x0)`: `f` gives the residual and the slope; at most 50 steps; stop when the step is at most `2 EPSILON max(|x|, 1)`, or when it is at most `sqrt(EPSILON) max(|x|, 1)` and not less than half the last step (rounding noise). `NoConvergence` for a zero slope or a non-finite step. |
| C7 | Forms. Entropy `-g_t`; potential temperature: root of `g_t(SA, pt, p_ref) = g_t(SA, t, p)`; potential enthalpy `h0 = g(SA, pt, 0) - (T0 + pt) g_t(SA, pt, 0)`, `CT = h0 / CP0`; the `(SA, CT, p)` functions go through `t = pt_from_t(SA, pt_from_ct(SA, CT), 0, p)`; freezing: root of `g - SA g_s = g_ice`. Each stub doc states its exact forms. |
| C8 | Ice Ih: the complex-coefficient Gibbs function of IAPWS-06, written with a private complex type in `src/ice.rs` (no complex crate). |
| C9 | Accuracy. Each fixture row holds its bound: `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`). `scale = |o| + sum over the arguments of |a do/da| + sum over the Gibbs evaluations of the method of |do/dg| times the sum of the absolute values of its terms`, measured in mpmath by perturbations of relative size 1e-20. `k = 16` for a function without a root, 32 with a root. The one-step lapse-rate form of the potential temperature fails these bounds (`tests/replay_guard.rs`). |
| C10 | Fixtures: one file pair `tests/fixtures/values.tsv` and `values_f32.tsv` for all 37 functions with rows (4134 rows each), columns `function variant a1 .. a7 error o o_dec scale k x`. States: SA 0, 0.01, 10, 35.16504, 42 g/kg; t -2, 0, 4, 15, 30, 40 degrees C; p 0, 1000, 4000, 10^4 dbar; plus (1e-6, 10, 0), (120, 25, 0), (50, 70, 0), (35.16504, -5, 0). A smaller grid for the CT functions; ice t -30 to 0, p 0 to 10^4; input error rows for every argument. |
| C11 | One public module per row (`density`, `energy`, `conservative`, `salinity`, `chemical`, `ice`, `ct_props`, `freezing`, `stability`), declared in the seed. A stub holds only its doc (row, signatures, method). Only the seed functions are re-exported at the crate root now. |

## Sources and validation routes

No source text was read in the seed session and nothing was downloaded. The coefficients of the
pure-water part (41), the saline part (64) and the ice Gibbs function were written from memory and then
checked against the gsw package: `gsw.gibbs` and `gsw.gibbs_ice` at all derivative orders agree with
route O to about 1e-15 relative. Each spec cites IAPWS-08, IAPWS-09, IAPWS-06 and the TEOS-10 manual
with `read: none` and no locator (`PROVENANCE.md`).

| Route | What | Where |
|---|---|---|
| O | The definitions of each function on the Gibbs functions, in mpmath at 60 digits; roots by Newton steps in mpmath | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: Horner form of the Gibbs value with `mp.diff` derivatives, secant roots from another start (f64 rows, every 1st to 8th row). The generator stops when O and S differ by more than 1e-40 scale (largest: 2.9e-63) | the generator only |
| X | The gsw package 3.6.23 in float64 at the same inputs (the exact Gibbs functions: generator stops above 1e-12 scale, largest 6.3e-16); for `alpha`, `beta` and `n_squared` central differences of gsw densities (coarse; a value farther than 1e-6 scale is dropped) | the `x` column |
| P | Properties: central differences of the Gibbs derivatives, signs (`g_p > 0`, `g_tt < 0`), round trips, `pt` falls with depth, f32 near f64, checks first | the test files |

Hard cases in the fixtures (checked by `tests/fixtures.rs`): the reference state `(SSO, 0, 0)` where `g`,
the entropy and the enthalpy are near 0; SA = 1e-6 (the SA derivatives of `x^2 ln x`); SA = 0 (pure water);
p = 10^4 dbar; the extended states (120, 25, 0) and (50, 70, 0); the potential temperature from 10^4 dbar;
the freezing of pure water at 10^4 dbar; the f32 file with its own rounded inputs.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The bounds are set from the
sensitivity of each result to the rounding of its inputs and of the Gibbs term sums of the stated method,
not from the code of the row. If a row cannot meet a bound with the stated method, the author does not
change the fixture and writes in the commit message: the function, the fixture rows (variant, arguments),
the largest measured error in units of the bound, and the method used. The owner then decides on a new
generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, Newton iteration, `gibbs`, `potential`, oracle, fixtures, stubs, specs, gate | - |
| DENSITY-T | `density`: 7 functions of `(SA, t, p)` | - |
| ENERGY-T | `energy`: 4 functions | - |
| CONSERVATIVE-TEMPERATURE | `conservative`: 5 functions | - |
| SALINITY | `salinity`: 4 functions | - |
| CHEMICAL-POTENTIALS | `chemical`: 3 functions | - |
| ICE-GIBBS | `ice`: 2 functions | - |
| CT-PROPERTIES | `ct_props`: 6 functions of `(SA, CT, p)` | conservative temperature row |
| FREEZING | `freezing`: 2 functions | ice row, conservative temperature row |
| N-SQUARED | `stability`: 2 functions | CT properties row |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 38 functions in f64 and f32, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | WebAssembly module `wasm/` with a plain C ABI, JavaScript wrapper `wasm/js/` with `.d.ts`, types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec file and creates its own test file, so the six
rows without a dependency run in parallel without conflicts.

## Not measured or not done in the seed

- The bounds of the stub functions are not yet met by crate code (no code exists); the seed tests prove
  that the replay helper rejects wrong values (`tests/replay_guard.rs`). The factor `k` is not measured
  by a float mirror; the seed functions `gibbs` and `pt_from_t` use at most a few units of their bound
  (the test log prints the worst error).
- `n_squared_profile` has no fixture rows: its row tests it against `n_squared` of each pair.
- No comparison with printed check values of the IAPWS releases or of the TEOS-10 manual (not read).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
