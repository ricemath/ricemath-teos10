# SVERIF report: release 0.1 checked against docs/sverif/dod.md

Method. Fresh points: tools/sverif/fresh_points.py (route O, mpmath 1.3.0; the fixtures name 1.4.1) wrote
tests/sverif/generated/fresh_points.tsv (229 rows, none equal to a fixture row after rounding to f32 or f64).
Tests: tests/sverif.rs, 30 tests (29 pass, 1 ignored, f32 and f64 for 11 function groups, 8 edge tests).
Bound per row: `k * eps * scale`; `scale` is the largest |o| of the function and variant in the file
(sigma0 plus 1000; temperatures at least 1). This is a coarser scale than the sensitivity scale of the
fixtures, so a pass here is not stronger than the fixture replay.

## Findings

| id | grade | statement | proof |
|---|---|---|---|
| F1 | C | D2.11, D3.1 | `t_freezing(41.99888610839844, 9992.611328125)` f64: oracle -11.358907804822006, got -11.358907804821893, error 1.1e-13, bound 8.07e-14 (32 eps scale). `ct_freezing(40.57279968261719, 2017.5699462890625)`: oracle -3.8605139341340553, got -3.8605139341338743, error 1.8e-13, bound 8.3e-14. Both at SA above 40, f64 only. Test `fresh_freezing_f64` (ignored). |
| F2 | B | D2.14, D6.4 | `internal_energy_t::<f32>(26.194581985473633, 3.4883720874786377, 7955.4677734375)`: oracle 11923.375451521902, got 11923.422 (error 0.047, about 48 f32 ulp). src/energy.rs `internal_energy_t` adds the Gibbs terms in the caller type, not in f64 with one rounding (rule D45). Within the spec k bound against the scale of the terms, so grade B. |
| F3 | B | D5.1 to D5.14 | By name (python read-only count): capi/tests/replay.rs does not name 31 of the 89 header functions (for example sigma1 to sigma4, turner_angle, stability_ratio, t_freezing_dp, sa_from_rho); Go cgo and Python tests do not name 48 (all functions of the ice, grav, melting and derivative rows). capi/tests/smoke.c and go/*_test.go name every function. NoConvergence is not named in capi/tests/replay.rs and python/tests. No binding lacks a function. |
| F4 | B | SKIPPED statements | Grouped, see the table. |

Edge tests that pass (non-finite names the argument, negative inputs, argument order, sa 0, extreme inputs,
p_ref equal to p, identities, profile lengths) prove D3.3 to D3.8, D3.12 to D3.14 for the functions they call
only (rho_t, t_freezing, sr_from_sp, beta_const_t, gibbs, cp_t, pt0_from_t), not for each function.

Ignored test output (`cargo test --offline --test sverif -- --ignored`): `fresh_freezing_f64 ... FAILED`,
`2 of 10 rows failed` with the two rows of F1 above, `test result: FAILED. 0 passed; 1 failed`.

## Statements

Evidence key: T = test in tests/sverif.rs, G = grep or script, S = SKIPPED.

| id | result | evidence |
|---|---|---|
| D1.1 to D1.8, D1.10 to D1.12 | yes | `pub use` lines of src/lib.rs and `pub fn` in the modules (G); calls in T |
| D1.9 | SKIPPED | gsw is not installed and the run has no network; no download tried |
| D1.13 | yes | constants read in src/constants.rs; T `identities` checks SSO 35.16504 |
| D1.14 | SKIPPED | downstream impl compile test of `Float` not written in this row |
| D1.15, D1.16 | yes | spec names found as `pub fn` in the modules; the extra functions are `pub fn` in their modules (G) |
| D1.17 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!' src/` finds no code hit |
| D2.1, D2.3, D2.4 | yes | T fresh_density, fresh_energy, fresh_chemical (f64, f32); F2 for f32 internal_energy_t |
| D2.2 | SKIPPED | route X needs gsw |
| D2.5 | yes | T fresh_gibbs, all 10 orders, 3 points each |
| D2.6 | yes | T fresh_potential, with p_ref equal to p rows |
| D2.7, D2.8, D2.9 | yes | T fresh_conservative, fresh_ct_props, fresh_salinity |
| D2.10 | yes | T fresh_ice (gibbs_ice 6 orders, rho_ice) |
| D2.11 | no | F1 |
| D2.12 | yes | T fresh_n_squared (5 two-bottle points) |
| D2.13 | SKIPPED | the 10 extra specs have no fresh points in this row |
| D2.14 | no | F2 (f32 internal_energy_t); other functions pass at the bound |
| D2.15 | no | F1 |
| D3.1 | no | F1 near SA 42 |
| D3.2, D3.9, D3.10, D3.11 | SKIPPED | not written in this row |
| D3.3, D3.4, D3.5, D3.6, D3.7, D3.8, D3.13 | yes | T, for the functions listed above |
| D3.12 | yes | T `potential_temperature_regimes` |
| D3.14 | yes | T `profile_lengths_and_values` |
| D4.1, D4.5, D4.7 (sr/sp), D4.14, D4.18 | yes | T `identities` |
| D4.2 to D4.4, D4.6, D4.8, D4.10 to D4.13, D4.15 (sign), D4.16, D4.17 | SKIPPED | not written in this row |
| D4.9 | yes | T `ice_density` (915 to 920 at -10 C; "about 917" of dod.md is loose) |
| D4.15 | yes | T: profile equals pairwise values, stable pair positive |
| D5.1 to D5.14 | no | F3 (test gaps only) |
| D5.15 | yes | surfaces present on the base: capi, wasm, go, go/cgo, python; no pyo3, no SIMD dir |
| D6.1 | yes | `python3 -I tools/lint/check_fn_docs.py`: public function sections complete |
| D6.2 to D6.7 | SKIPPED | docs not read item by item in this row |
| D7.1, D7.2, D7.5, D7.7 | SKIPPED | not run in this row |
| D7.3 | SKIPPED | not run |
| D7.4 | yes | the only `#[ignore` outside sverif has none; the one in tests/sverif.rs has a reason |
| D7.6 | yes | values.tsv has 4144 lines including 2 header lines and the generator line (4141 rows plus header lines, counted by `grep -c .`); the 4134 of dod.md is not re-counted: SKIPPED for the exact count |
| D7.8 | SKIPPED | gate exits 1 at the final XLL Wine harness: wineserver cannot create its runtime directory under read-only `/run/user/1000`; see retained review verification |

## Tools missing

- gsw (Python package): not installed, no network used; route X columns are `-`.
- `cargo public-api`: not installed; the `pub use` lines were used.
- `cargo llvm-cov`: installed but not run; coverage is not correctness evidence. SKIPPED.
- mpmath 1.3.0 locally; fixtures were made with 1.4.1.
- Wine is installed, but its required runtime directory is read-only in this checkout (F4, D7.8).

Crate grade: lowest finding grade is C (F1).

## Retained review verification

The FURB183 post-check finding is resolved by replacing the redundant f-string
with `str(mp.nstr(o, 17))`; the oracle precision and stored values are unchanged.
`refurb --disable-all --enable FURB183 tools/sverif/fresh_points.py` exits 0.
Ruff check and format check pass. The focused SVERIF tests still report 29 passed
and 1 ignored; running the ignored test reproduces the same two F1 failures.
The full gate rerun after the FURB183 fix passed every preceding stage and exited
1 at the XLL Wine harness with the same read-only runtime-directory error below;
it did not reach `GATE GREEN`.

The author post-check type-expression finding is resolved: both oracle helpers use
the `Num = Any` convention for dynamically created mpmath numeric classes, and
the oracle text column is explicitly formatted as a string.
`pyright tools/sverif/fresh_points.py`: 0 errors, 0 warnings.
Ruff and the repository lint check pass without suppressions or baseline changes.
The full gate was rerun after this repair: all preceding stages passed, then it
exited 1 at the XLL Wine harness with the same read-only runtime-directory error
quoted below. It did not reach `GATE GREEN`; D7.8 remains SKIPPED.

The generator now passes `ruff check --config tools/lint/ruff.toml
 tools/sverif/fresh_points.py` and `python3 -I tools/lint/check_lints.py`, without new
lint suppressions or baseline changes. Oracle dispatch and point planning were split into
smaller functions, annotations added, and the dynamic upstream import made explicit.
New draws use `secrets.SystemRandom`; the stored points and reference values are unchanged.
All 229 stored route O values were recomputed and match their recorded 17 significant digits;
no stored input collides with the fixtures after f32 or f64 rounding.

`cargo test --offline --locked -j 2 --test sverif`: 29 passed, 1 ignored, 0 failed.
`cargo test --offline --locked -j 2 --test sverif -- --ignored`: exits 101, with
`fresh_freezing_f64` failing on exactly the two F1 rows documented above.

The generator also ran end to end into a temporary target file: 229 rows, valid provenance
header and columns, and no rounded fixture-input collisions.

Full gate command: `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh`.
It passed the repaired lint stage, workspace and no_std tests, documentation, cross-builds,
C smoke checks, Python (126 tests), WebAssembly (10190 replay rows), Go race tests,
Perl (1865 tests), Octave (8268 replay rows, zero differences), and Excel (31 tests).
It exited 1 at the final XLL Wine harness with:

```text
wineserver: mkdir /run/user/1000/wine/server-2d-6a748b6: Read-only file system
```

Retrying the harness with local `XDG_RUNTIME_DIR`, `WINE_SERVER_DIR`, `WINE_RUNTIME_DIR`
and `WINESERVER_TMPDIR` did not change the error. D7.8 remains SKIPPED under F4:
a complete gate run requires an environment where Wine can create its runtime directory.

SVERIF: C 2026-12-06 58a6388


## Freezing f64 follow-up: TEOS10-SVERIF-FIX-1

The focused regression was reproduced before numerical changes: removing the
ignore and running `cargo test --offline --locked -j 2 --test sverif
fresh_freezing` gives one passing f32 test and one failing f64 test, with exactly
the two F1 failures above. The generated points, scales and bounds were unchanged.

Local experiments with physical initial estimates, a dimensionless temperature
variable, and bisection near the Newton result did not meet all ten freezing
reference rows. A symmetric ice-energy evaluation with a second-derivative
correction also failed the original bounds. None of those experimental changes
is retained. Newton traces near the root show temperature steps fluctuating at
roughly 1e-13 K; a smaller root interval alone did not resolve the discrepancy.
This does not establish that every possible start or stopping rule must fail.

F1 remains open and `fresh_freezing_f64` remains ignored. A validated numerical
fix and a passing run with the regression enabled are still required.

Validation of the restored implementation: the ordinary SVERIF run passes 29
tests with one ignored; the ignored-only run still fails both F1 rows. The
gate first stopped at a read-only staticcheck cache. With `XDG_CACHE_HOME` and
`TMPDIR` set to directories under `target/`, it passed every stage before the
final XLL Wine harness, then exited 1 because `/run/user/1000/wine` is read-only.
It did not print `GATE GREEN`.
