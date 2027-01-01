# SVERIF recheck 1: release 0.1

Checked 2026-12-06 against docs/sverif/dod.md, base
`5873143d3086ce5b0c1754500b5a5482b3a16e62`. This replaces the earlier report;
merged task status alone is not evidence that a finding is closed.

Method: recomputed all 229 stored rows through tools/sverif/fresh_points.py and
its independent tools/oracle formulas, using mpmath 1.4.1 at 60 digits. All match
the stored 17 significant digits; zero inputs collide with either fixture file
(after f32 rounding too). No generated data or bounds changed. These points use
`k * eps * scale`, with scale the largest oracle magnitude per function/variant
(temperatures at least 1, sigma0 adds 1000). This is coarser than the fixture
sensitivity scale and does not establish every spec bound over its whole range.

## Findings

| id | grade | status | evidence |
|---|---|---|---|
| F1 | C | open: D2.11, D2.15, D3.1 | Enabling `fresh_freezing_f64` still fails exactly 2 of 10 rows. Details below; ignore restored. |
| F2 | A | closed: f32 internal energy | `internal_energy_t_f32_f2_point` passes the original 4 eps relative bound; `fresh_energy_f32` passes. `src/energy.rs` sums enthalpy and internal energy in f64 and rounds once. Function-doc requirements remain under F4. |
| F3 | B | open, partially repaired: D5 | C added `every_header_function_matches_the_core` and error kind/name checks. Go added scalar, array and profile comparisons and a public solver error scan. Python's new unbound-header test compares f64 against f32 at 1e-3 relative, not against Rust or pure Go. Its error-kind test decodes constructed codes, not a failing public solver call. These are weaker than the original follow-up criteria. |
| F4 | B | open: incomplete evidence and documentation | Each remaining SKIPPED or qualified statement is listed below. Fresh route X is unavailable; existing tests do not establish all quantified claims. Missing per-function citation/f32 docs are confirmed below. Gate result is recorded at the end. |
| F5 | A | closed: verification definitions D4.4, D7.7 corrected | D4.4 and D7.7 as first written were contradicted by route O and by the positive tolerance. Both definitions are corrected in dod.md; the counterexample and the numeric bounds are kept. No core defect is inferred. |

F1 reproduction: `nice -n 10 cargo test --offline --locked -j 2 --test sverif
fresh_freezing_f64 -- --ignored` exits 101. Original inputs and bounds:

| function | SA | p | oracle | actual | bound |
|---|---|---|---|---|---|
| t_freezing | 41.99888610839844 | 9992.611328125 | -11.358907804822006 | -11.358907804821893 | 8.070989426884983e-14 |
| ct_freezing | 40.57279968261719 | 2017.5699462890625 | -3.8605139341340553 | -3.8605139341338743 | 8.309503917522394e-14 |

F5 reproduction: `cargo test --offline --locked -j 2 --test sverif
recheck_potential -- --ignored` exits 101, reporting
`pt0_from_t(0.5, -1, 4321) = -0.9846704075747926`, greater than -1.
Route O gives `-0.9846704075747924366756441`. The test `recheck_potential_falls_with_depth` now checks the corrected D4.4: it agrees with route O to 1e-13 and keeps the counterexample (result above -1). It has no ignore.
For D7.7, the first rho_t fixture (SA 0, t -2, p 0) permits
7.103834218979282e-12 absolute error, while one ulp is
1.1368683772161603e-13. A one-ulp change from its oracle is inside the bound.
Existing `tests/replay_guard.rs` rejects meaningful larger changes, not every ulp. The corrected D7.7 requires rejection beyond the tolerance only; `recheck_replay_rejects_beyond_tolerance_only` checks this.

Fixture coverage gaps (F4, still open, found by `recheck_fixture_inventory_covers_spec_functions`): these spec-named functions have no row in `tests/fixtures/values.tsv`: `ct_first_derivatives`, `ct_first_derivatives_wrt_t`, `pt_first_derivatives`, `ct_from_enthalpy`, `sigma1`, `sigma2`, `sigma3`, `sigma4`, `enthalpy`, `internal_energy`, `kappa`, `alpha_on_beta`, `specvol_anom_standard`, `dynamic_enthalpy`, `sa_from_rho`, `ct_maxdensity`, `entropy_from_pt`, `pt_from_entropy`, `entropy_from_ct`, `ct_from_entropy`, `t_freezing_dsa`, `t_freezing_dp`, `latentheat_melting`, `sa_freezing_from_t`, `ct_freezing_first_derivatives`, `sa_freezing_from_ct`, `pressure_freezing_ct`, `pot_enthalpy_ice_freezing`, `entropy_ice`, `enthalpy_ice`, `internal_energy_ice`, `cp_ice`, `specvol_ice`, `alpha_wrt_t_ice`, `kappa_t_ice`, `pt0_from_t_ice`, `kappa_ice`, `sound_speed_ice`, `adiabatic_lapse_rate_ice`, `pressure_coefficient_ice`, `helmholtz_energy_ice`, `chem_potential_water_ice`, `pt_from_t_ice`, `t_from_pt0_ice`, `melting_ice_sa_ct_ratio`, `melting_ice_equilibrium_sa_ct_ratio`, `melting_ice_into_seawater`, `n_squared_profile`, `turner_angle`, `stability_ratio`, `turner_profile`, `grav`.

## Statement recheck

T means tests/sverif.rs; other test paths are named explicitly. A qualified yes
applies only to the stated functions/grid. SKIPPED remains an open F4 obligation,
not a claim that the code is incorrect. Original yes statements retain their
limited evidence; grouped statements below split every previous no/SKIPPED item.

| id | result | evidence / remaining limit |
|---|---|---|
| D1.1 to D1.8, D1.10 to D1.13, D1.15 to D1.17 | yes | Existing calls/reexports; `tools/check_specs.py`: 21 specs, 89 functions, 89 implemented, all consistent. |
| D1.9 | SKIPPED | Both `python3 -I` and the isolated oracle interpreter fail `import gsw` with ModuleNotFoundError. No source fetched or read. |
| D1.14 | yes by inspection | src/float.rs has private Sealed with only f32/f64 impls; src/error.rs is non_exhaustive with all three variants, Display and core::error::Error. Downstream compile-fail test remains absent. |
| D2.1, D2.3 to D2.10, D2.12 | yes, route O subset | All existing fresh groups pass; 229 rows total, generally 5 points/function, not the proposed 20. Route X portions remain SKIPPED. |
| D2.2 | SKIPPED | gsw import fails in both interpreters; no fresh X comparison. |
| D2.11 | no | F1 f64; f32 freezing passes. Route X unavailable. |
| D2.13 | SKIPPED for fresh O/X | Existing extra-module fixture/property tests pass in workspace tests; the stored fresh file still contains only 37 function names. No fresh evidence for every extra function. |
| D2.14 | yes for stored rows | All f32 fresh groups and the stricter F2 regression pass; extra-spec fresh coverage remains under D2.13. |
| D2.15 | no | F1; every other stored f64 fresh group passes. |
| D3.1 | no | F1. Existing fixture range ends pass, but do not prove every extra spec end with fresh O. |
| D3.2 | yes, partial | Existing module `checks_come_first` and fixture error rows pass. T argument_matrix_names_first_invalid_input now runs NaN/inf in every argument of all 37 functions (f64 and f32) and first-argument naming. The per-spec outside-end matrix is still SKIPPED. Coverage ranges are not hard input limits (e.g. spec/energy.yaml). |
| D3.3 to D3.8, D3.13 | yes, partial | T checks rho_t, t_freezing, sr_from_sp, beta_const_t, gibbs, cp_t, pt0_from_t; existing module error tests also pass. Not a universal per-argument matrix. |
| D3.9 | yes, partial | T extreme_inputs_never_give_nan and extreme_pressure_f32_matches_f64_or_errors: 20 pressure functions at f32 p=1e10 and 3e38 give an error or a finite value; at 1e10 f32 is within 1e-3 relative (plus 1e-13 absolute) of f64. The reference is f64 of the crate, not route O. |
| D3.10 | yes | T recheck_public_error_variants reaches all three Error variants through public calls, including a bounded 384-state t_from_ct scan. |
| D3.11 | yes by code/unit tests | src/solve.rs has STEPS=50 and rejects zero slope/non-finite steps; solve::tests::errors and stop-rule tests pass. A public zero-slope trigger/iteration-count observation remains SKIPPED. |
| D3.12 | yes, partial | T potential_temperature_regimes covers p_ref=p and pt0 equivalence; T freezing_regime_is_continuous checks t_freezing/ct_freezing continuity in SA and p, and rho_t/pt0_from_t across the line (20 states, step 1e-6). |
| D3.14 | yes, tested profiles | T profile_lengths_and_values and tests/stability.rs length/pair checks; tests/turner.rs also runs. |
| D4.1, D4.5, D4.14, D4.18 | yes, partial | Existing T identities; purity checked for rho_t only. |
| D4.2, D4.3 | yes on bounded grid | T recheck_grid_properties: 27 states, SA 0.5/20/42, t -1/10/39, p 0/4321/10000. g_p positive, g_tt negative, density increases with SA. Existing density/energy sign tests also pass. |
| D4.4 | yes, corrected (cold low-SA exception) | F5: independent route O agrees with the crate at the counterexample above. |
| D4.6 | yes on bounded grid | T recheck_grid_properties round-trips pt_from_ct(ct_from_pt); tests/conservative.rs also passes. |
| D4.7 | yes, partial | sr/sp in T identities; tests/salinity.rs round_trips covers anomaly conversions. |
| D4.8 | yes, partial | tests/freezing.rs freezing_falls_with_salinity_and_pressure and chemical_potentials_agree_at_root pass; residual uses a loose property bound, not the fresh oracle tolerance. |
| D4.9 | yes | T ice_density passes. |
| D4.10, D4.12, D4.13 | yes on bounded grid | T recheck_grid_properties checks energy identities, sound-speed composition and sigma0 surface density. |
| D4.11 | yes, partial | T grid checks CT/enthalpy scaling; tests/energy.rs reference state and existing conservative fixture replay pass. No new fresh SSO oracle point. |
| D4.15 | yes, partial | T stable profile/pair equality; T n_squared_both_signs_match_density_difference checks two stable and two unstable pairs against g^2 d(rho)/dp (1e-2 relative) and a mixed-sign profile. |
| D4.16 | yes, partial | T pressure_finite_difference_matches_kappa_const_t: dbar central difference of ln rho_t divided by DBAR_TO_PA matches kappa_const_t (isothermal) to 1e-5 relative on 9 states. kappa_t (isentropic) is checked only to be smaller. |
| D4.17 | yes, partial | Existing module f32_agrees_with_f64 tests pass; some use coarse property bounds (e.g. density/energy 1e-4). T f32_agrees_with_f64_on_whole_grid: 11 functions on the 27-state grid within 64 eps(f32) relative. Not every function. |
| D5.1 to D5.14 | partial, F3/F4 | Improved C/Go coverage and existing binding replay run in the gate. Python's unbound-header comparisons are not independent references. Fresh-point agreement for every binding remains unproved; passing fixture replays are not that proof. |
| D5.15 | yes | Present surfaces include capi, wasm, go/cgo and python; no new absent binding requested. |
| D6.1 | yes, structural | tools/lint/check_fn_docs.py passes; does not itself check each unit word. |
| D6.2 | yes, partial | Read energy docs against energy range_note: coverage and actual input constraints agree. Exhaustive comparison for all 89 functions remains SKIPPED. |
| D6.3 | no | entropy_t, enthalpy_t and internal_energy_t function docs have no citation/read value; spec/energy.yaml names unread sources with missing locators. No unread citation locator invented. |
| D6.4 | no | enthalpy_t/internal_energy_t now sum in f64, but their public function docs still omit the f32 rule. F2 numerical fix is closed; documentation is under F4. |
| D6.5 | yes | Workspace doctests: 90 passed; public-function section checker passes. Includes all energy examples. |
| D6.6 | SKIPPED for exhaustive claim | README's named Go/Python surfaces exist; docs/doc_examples tests pass. No exhaustive prose-name audit of every docs page. |
| D6.7 | no, stale plan text | PLAN.md “Later, not in 0.1” still lists the Python package and gravity from latitude; python/ and stability::grav exist. Protected files unchanged. |
| D7.1 | yes for provenance/integrity | tools/check_fixtures.py: 7 files match MANIFEST; tools/oracle formulas supply references, not crate calls. Does not independently establish every formula. |
| D7.2 | yes | Fixture header gives generator 1.0, Python 3.14.4, mpmath 1.4.1, numpy 2.5.5, gsw 3.6.23, date 2026-12-01; next header specifies 60 digits and eps. |
| D7.3 | SKIPPED for universal claim | Fixture replay retains stored bounds. Property tests include looser checks (energy f32 relative 1e-4; freezing residual 1e-9*abs(ice)+1); these do not replace fixture tolerances. No universal per-spec tolerance proof. |
| D7.4 | yes | Only F1 ignored in tests/sverif.rs, each reason names its open finding. |
| D7.5 | yes for paths | All spec validation test paths exist; check_specs passes. Extra specs use their own generated tables, so values.tsv alone is not a universal function inventory. |
| D7.6 | yes for count/set | Standard-library parse excluding comments/header: exactly 4134 rows and 37 functions in each file, 237 error rows each. Existing tests/fixtures.rs checks function sets and hard cases. Universal every-argument error coverage still requires a matrix. |
| D7.7 | yes, corrected (beyond tolerance) | F5 one-ulp counterexample above; existing replay_guard's four meaningful-corruption tests pass. |
| D7.8 | SKIPPED, environment blocked | Gate exits 1 at the final XLL Wine harness: wineserver cannot create its runtime directory on a read-only filesystem. No GATE GREEN. |

## Tool availability and commands

- `python3 -I -c 'import mpmath'`: version 1.3.0; the isolated oracle environment
  provides mpmath 1.4.1 and numpy 2.5.5. All 229 values were recomputed there.
- `import gsw` fails in both environments. D1.9 and fresh route X remain SKIPPED.
- No external formula source read; citations remain `read: none`, locator missing.
- `cargo public-api` is not required for this recheck; source signatures and the
  21-spec checker supply the function inventory. Coverage tooling is not proof
  of numerical correctness and was not rerun.
- Focused command: `nice -n 10 cargo test --offline --locked -j 2 --test sverif`:
  32 passed, 2 ignored, 0 failed, 0.17 seconds. Each new test is below 5 seconds.
- `cargo clippy --offline --locked -j 2 --test sverif -- -D warnings`: exit 0.
- First gate attempt encountered the new blanket D4.4 assertion during no_std
  tests. It was split into the retained ignored F5 test; ordinary grid checks pass.
- Final gate command uses local folders:
  `mkdir -p target/sverif-tmp target/sverif-cache` then
  `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh`.

Final gate result: exit 1 at `XLL: UDF harness under wine`. The runtime-directory
creation failed with `Read-only file system`; `GATE GREEN` was not reached.
Every preceding stage passed: lint/fmt/clippy, workspace and no_std tests,
90 doctests, documentation, embedded and Windows cross builds, C smoke/example
checks, Python 128 tests, wasm 10190 equal-bit rows, Go race tests and cross
builds, Perl 1865 tests, Octave 8268 rows with zero differences, Excel 31 tests,
and XLL cross-build/static analysis. No service or protected configuration was
changed to bypass the environment restriction. D7.8 remains under F4.
The final ignored-only run exits 101 with exactly F1 and F5 failing; the ordinary
focused run passes 32 tests with those two documented ignores.
Scope comparison against the stated base confirms only this report, follow-ups,
tests/sverif.rs and the required worker notes changed. Protected implementation,
fixtures, shared test helpers and generated data are unchanged.

Overall grade C: F1 remains C; F3, F4 and F5 remain B. F2 is closed.
Core numerical grade C; C, Go, wasm and Python verification remain B where
fresh/per-function obligations are incomplete. Passing a binding replay alone
is not an A assessment of every D5 claim.

## Binding inventory evidence (tests/sverif.rs `documentation_binding_inventory_evidence`)

The header declares 98 C functions (the f64 entry points, without the `_f32` variants and `error_kind`); `wasm/src/lib.rs` lists 93 Wasm functions; `docs/python.md` documents 88 documented Python functions.

Claims that name the narrower 38-function surface and that the test re-reads:

- README.md: "all 38 C-library functions" (narrower than the 96 declared C functions).
- docs/wasm.md: "all 38 C-library thermodynamic functions".
- docs/go.md: "38 C functions" (the full Rust inventory is separate from this cgo claim).

Stale PLAN.md text, recorded and not edited: "the Python package and calculator pages", "gravity from latitude", "ice-seawater equilibrium (melting, frazil)", "no code exists".

## Recheck 2 (after fix rows R2-1 to R2-6)

Base commit `9009e97308a26a4ab281982eafa0439c40ba998e`. tests/sverif.rs holds no
`#[ignore]`. `cargo test --offline --locked -j 2 --test sverif`: 48 passed, 0 failed,
0 ignored, 0.59 seconds.

| id | grade | status | evidence |
|---|---|---|---|
| F1 | A | closed: D2.11, D2.15, D3.1 (f64 freezing) | `fresh_freezing_f64` and `fresh_freezing_f32` pass without ignore at the original bounds. D2.11 and D2.15 are yes for route O; route X stays SKIPPED (F4). |
| F2 | A | closed | `internal_energy_t_f32_f2_point` and `fresh_energy_f32` pass. |
| F3 | B | open, repaired, run pending | Fix R3-1 added python/tests/test_fresh_points.py. `test_header_calls_match_fresh_oracle[f64-...]` and `[f32-...]` call the C header twin of every row of tests/sverif/generated/fresh_points.tsv through ctypes and require `abs(y - o) <= k * eps * scale` against the stored oracle digits (no f64-against-f32 check). `test_fresh_bound_rejects_a_moved_result` is the guard. `test_public_solver_error_has_rust_kind` calls the public `rm.t_from_ct`, `rm.ct_from_t` and their `_f32` twins with failing inputs and requires `err.kind` to equal the kind that capi/tests/replay.rs writes from the Rust core error (no constructed code). The test file passes ruff check and ruff format. The first gate run failed both precision cases. Seven ice rows (kappa_ice, sound_speed_ice, adiabatic_lapse_rate_ice, pressure_coefficient_ice, helmholtz_energy_ice, chem_potential_water_ice, t_from_pt0_ice) carry a third generator input column that the header does not take. tests/sverif.rs passes only the leading inputs, and the Python test required an exact count. The Python test now also passes the leading header inputs and fails when a row has too few. That fix was not run here (no Rust toolchain in that session), so F3 stays open at B until the gate runs these tests green. |
| F4 | B | open | Closed parts: D6.4 yes (`documentation_energy_f32_rule` passes); D6.3 has citation lines in src/energy.rs that state `read: none`, locator missing, so no locator was invented and the claim stays qualified. `fresh_points_cover_every_spec_function` and `fresh_extra_modules_both_precisions` pass, so D2.13 is yes for route O. Still open: D1.9 and D2.2 (route X), D7.8 (gate, see below), D6.7 (PLAN.md stale, protected), D6.6, D7.3, D3.2 per-spec matrix. |
| F5 | A | closed | `recheck_potential_falls_with_depth` and `recheck_replay_rejects_beyond_tolerance_only` pass without ignore. |

Tools: `~/.venvs/sverif/bin/python -I` was not run in this session (call refused
by the permission layer), so mpmath was not used again. `python3 -I -c 'import gsw'`
fails with ModuleNotFoundError: D1.9 and route X stay SKIPPED.
The full gate was not run in this row (the call needed approval and was refused),
so D7.8 stays SKIPPED and no GATE GREEN is claimed here.
No file of src/, capi/, wasm/, go/, python/, spec/, tests/ fixtures, tools/oracle,
README.md, PLAN.md or Cargo.toml was changed.

Overall grade B: F3 and F4 are open at B.

SVERIF: B 2026-12-06 9009e97308a26a4ab281982eafa0439c40ba998e

## Recheck 3 fix R3-2 (route X, outside-end matrix, gate)

Base commit `12b7f4d31de4dc056dd520f29703c9ac3fea92b5`. Changed: tests/sverif.rs and this report only. No fixture, generated
data, tools/ file, src/ file, spec or PLAN.md was changed.

| id | result | evidence / remaining limit |
|---|---|---|
| D1.9, D2.2 | SKIPPED, environment blocked | `python3 -c 'import gsw'` fails with ModuleNotFoundError on this box. tools/sverif/fresh_points.py already writes the gsw value into column 12 when `import gsw` works, and `replay` in T compares every non-SKIPPED route X value (crate within `bound + |X - O|`, X within 1e-12 scale of O). The stored file stays route X SKIPPED until a run with gsw regenerates it; no value was typed. |
| D3.2 | yes for every stated lower end | T outside_end_matrix_names_first_invalid_input reads each signature and range_note from spec/. For all 37 matrix functions, every argument with a stated end (sa, sp, sr, p, p_ref, p1, p2: `>= 0`; sa1, sa2, grav and sa of chem_potential_relative_t, dilution_coefficient_t, beta_const_t, beta: `> 0`) set just outside it gives InvalidInput with the spec parameter name in f64 and f32 (f32 -1e-300 rounds to -0, inside a `>= 0` end, and is exempt). With two arguments outside, the earlier one is named. Temperatures and delta_sa have only the finite end (NaN/inf matrix). No upper hard limit is stated in any spec. |
| D6.6 | SKIPPED for exhaustive claim | Not addressed in this row; unchanged from above. |
| D6.7 | no, stale plan text | PLAN.md is unchanged by the owner: `plan_staleness_recorded` still finds all four stale phrases. D6.7 is closed only after the owner edits PLAN.md. |
| D7.3 | SKIPPED for universal claim | Not addressed in this row; unchanged from above. |
| D7.8 | yes | `nice -n 10 bash tools/gate.sh` ran to the end in this session; wine created its configuration under target/xll/wine and the XLL harness reported 0 failures. Last line: `GATE GREEN`. |

Focused commands: `cargo test --offline --locked -j 2 --test sverif`: 49 passed, 0 failed,
0 ignored, 1.09 seconds; `cargo clippy --offline --locked -j 2 --test sverif -- -D warnings`
and `cargo fmt --check`: exit 0.

F4 stays B: route X (D1.9, D2.2) needs gsw on the oracle machine; D6.6, D6.7 and D7.3 stay open.

## Recheck 3 (after fix rows R3-1 and R3-2)

Base commit `6ae2c269b6e59cc54a14ff84ea969979be23edaa`. tests/sverif.rs holds no
`#[ignore]`, so no ignore was removed. `cargo test --offline --locked -j 2 --test sverif`:
49 passed, 0 failed, 0 ignored, 0.94 seconds.

| id | grade | status | evidence |
|---|---|---|---|
| F1 | A | closed | Unchanged from recheck 2; `fresh_freezing_f64` and `fresh_freezing_f32` pass. |
| F2 | A | closed | Unchanged from recheck 2. |
| F3 | A | closed: D5.1 to D5.14 Python part | The gate stage "Python: package tests under pytest" ran python/tests/ including test_fresh_points.py: `139 passed` (128 before R3-1). `test_header_calls_match_fresh_oracle[f64-...]` and `[f32-...]` compare every fresh row with the stored oracle digits inside `k * eps * scale`; `test_fresh_bound_rejects_a_moved_result` guards the bound; `test_public_solver_error_has_rust_kind` checks the error kind of failing public solver calls. |
| F4 | B | open: D1.9, D2.2, D6.6, D6.7, D7.3 | D3.2 and D7.8 closed by R3-2 (see that section). D1.9 and D2.2: `python3 -I -c 'import gsw'` fails with ModuleNotFoundError in this session, and the call of the isolated oracle interpreter was refused by the permission layer, so route X stays SKIPPED and tests/sverif/generated/fresh_points.tsv was not regenerated. D6.6 and D7.3: SKIPPED, no exhaustive audit or universal tolerance test exists yet. D6.7: no, `plan_staleness_recorded` still finds the stale PLAN.md phrases; PLAN.md is protected in this row. |
| F5 | A | closed | Unchanged from recheck 2. |

Statements still below yes after this recheck:

| id | result | evidence / remaining limit |
|---|---|---|
| D1.9, D2.2 | SKIPPED | gsw module missing (ModuleNotFoundError); isolated interpreter not reachable in this session. |
| D6.6 | SKIPPED for exhaustive claim | No test reads every docs page for binding function names. |
| D6.7 | no | PLAN.md stale text, recorded by `plan_staleness_recorded`. |
| D7.3 | SKIPPED for universal claim | No test compares each spec tolerance with the tolerance used by every property test. |

Tools: `python3 -I -c 'import mpmath'` gives 1.3.0; mpmath was not needed because
no stored row changed. Gate: `bash tools/gate.sh` exit 0, last line `GATE GREEN` (D7.8 stays yes).
No file of src/, capi/, wasm/, go/, python/, spec/, tests/fixtures/, tests/common/,
tools/oracle/, README.md, PLAN.md or Cargo.toml was changed.

Overall grade B: F4 is open at B.

SVERIF: B 2026-12-07 6ae2c269b6e59cc54a14ff84ea969979be23edaa

## Air-saturated freezing binding inventory

`rm_teos10_t_freezing_air` and `rm_teos10_ct_freezing_air` (and their `_f32` forms)
are included in the C inventory. Reference replay and invalid-input tests are in
`capi/tests/freezing_air.rs`. They are not formally verified; fresh independent
O/X and universal property coverage remain unverified. The Rust air correction
is the documented linear approximation, not a pressure-dependent solubility model.

The Python inventory count above refers to the existing C-linked API table rows.
The two additional air-freezing function names are documented in their own API
rows and sections, giving 47 Python thermodynamic functions in total. Their
ctypes and pyo3 reference replays do not establish fresh O/X or formal verification.

## Open-findings repair, 2027-01-01

The current repair ledger is docs/sverif/followups.md. It accounts for the earlier
no, SKIPPED and qualified statements without converting bounded evidence into a
universal claim. This section records repairs, not a new verification grade.

The merged base already passes all 49 tests in tests/sverif.rs with no ignore.
This repair removes compile-time repository evidence reads there and adds folder
checks before repository-only audits. A crate archive need not carry docs/sverif
or language implementations. Missing evidence in a present required folder still
fails rather than silently passing.

A new regression first failed because docs/wasm.md retained “38 C” wording.
The Wasm and Go guides now describe the functions listed by their own binding
surfaces. Their regression passes. The root README's claim and stale PLAN text
are recorded, not edited: neither root file is authorized for this repair.
The existing inventory test now requires repaired guide wording rather than
requiring those guides to remain stale.

Focused evidence: `cargo test --offline --locked -j 2 --test sverif --test
sverif_audit` runs the original checks and the new audits. The new C audit scans
all docs Markdown pages for explicit C calls. The Go/Wasm audit checks qualified
calls against their source declarations. The fixture audit verifies k and scale
in both original tables. The shared-replay test injects an error of twice a row's
budget for every original function and requires rejection, while accepting the
oracle-valued replay. No stored reference number or tolerance was edited.

`python3 -I -c 'import gsw; print(gsw.__version__)'` fails with
`ModuleNotFoundError: No module named 'gsw'`. Route X and the upstream inventory
remain unavailable here. No outside page or model supplies replacement values.
D6.6's arbitrary prose/alias audit, D6.7's plan correction, D7.3's universal
property claim, and the broader sampled-grid limitations have explicit reasons
in the ledger. The fixed-t pressure derivative in D4.16 is isothermal and is
correctly tested against kappa_const_t, as the ledger explains.

`tools/check_pages.py`, `tools/check_fixtures.py`, and `tools/check_specs.py`
pass. Every tools/gen_*.py --check command named by tools/gate.sh passes, as do
the MATLAB and COBOL generator checks and the complete number-form check.
The full gate is reserved for the factory under the session instructions; no
current-head GATE GREEN is claimed in this repair.

Final focused results: 49 SVERIF tests and 7 audit tests pass, with zero failures
and zero ignores, in both default and no-default-features builds. The seven
packaged audit tests also pass from the actual offline-built crate archive with
PATH restricted to cargo, rustc and native build tools; Python, Node and git are
absent from that PATH. The unpacked copy has an empty workspace marker solely to
isolate it from the enclosing checkout and uses the authorized local num_core
patch. No tracked manifest was changed for the package experiment.
`cargo fmt --all --check`, focused `cargo clippy ... -- -D warnings`, lint
standard v1, user-page wording and the changed-file whitespace check pass.
`historical_open_statements_have_dispositions` checks that the current ledger
accounts for the historical no/SKIPPED/partial rows. Each new test finishes in
under one minute. No whole gate was run.

## Recheck 5 (independent recheck after the last fixes)

Base commit 45ca4a3034c0d0d7a12f6717ab25c0ec6d8f5676. Commands run on this base:

| Statement or finding | Command | Result |
|---|---|---|
| F1, F2, F5, D2.x stored O rows, D3.x, D4.x, D7.4, D7.7 | `cargo test --offline --test sverif --test sverif_audit` | 49 + 7 passed, 0 failed, 0 ignored. Closed. |
| D7.1, D7.2 | `python3 -I tools/check_fixtures.py` | `7 files match tests/fixtures/MANIFEST`. Closed for integrity. |
| Tool check | `python3 -I -c 'import mpmath'` | passes with the default interpreter (mpmath 1.4.1 also in the sverif venv). |
| D1.9, D2.2, route X | `python3 -I -c 'import gsw'` | fails: `No module named 'gsw'`. Limit: no independent upstream value source may be used here. Keeps its grade. |
| D6.7 | none | Limit: PLAN.md is protected; owner must authorize a correction. Keeps its grade. |
| D7.8 | none | Limit: the whole gate is not run in this session; no GATE GREEN is claimed for this head. |

F1, F2 and F5 are closed with the evidence above. F3 (binding evidence) and F4
(route X, protected plan, universal claims) stay open at B for the reasons in
followups.md. The grade is the lowest grade of the open findings.

SVERIF: B 2027-01-01 45ca4a3034c0d0d7a12f6717ab25c0ec6d8f5676
