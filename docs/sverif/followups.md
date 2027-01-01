# SVERIF repair ledger

This ledger supersedes the three proposed R4 task descriptions previously in this file.
Historical findings and grades remain in report.md; this repair does not assign a grade.
A bounded test is evidence for its inputs, not a proof over every real input.

| Finding | Disposition | Proof or remaining requirement |
|---|---|---|
| F1 | repaired on the merged base | `tests/sverif.rs::fresh_freezing_f64` and `fresh_freezing_f32` pass at the stored bounds, without ignore. |
| F2 | repaired on the merged base | `internal_energy_t_f32_f2_point`, `fresh_energy_f32`, and `documentation_energy_f32_rule` pass. No new numerical result change in this repair. |
| F3 | repaired on the merged base, bounded binding evidence | Recheck 3 records the Python fresh-point tests passing with the binding gate. `python/tests/test_fresh_points.py` is the independent-reference test; a new binding run is left to the factory. This does not establish all functions at all inputs. |
| F4 | repaired in part; remaining limits below | Current guide wording, C/Go/Wasm call-name checks, fixture budgets and packaged evidence reads repaired here. Route X, the protected plan and universal claims remain open with reasons below. |
| F5 | repaired on the merged base | `recheck_potential_falls_with_depth` and `recheck_replay_rejects_beyond_tolerance_only` pass under the corrected definitions. |

The following rows account for every historical no/SKIPPED statement and qualified
claim in report.md. Test names without a path refer to tests/sverif.rs. Commands
run in this repair are recorded in the final repair section of report.md.

| Statements | Disposition | Evidence or reason it cannot be closed here |
|---|---|---|
| D1.9, D2.2; route X portions of D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11, D2.12, D2.13 | open: unavailable oracle | `python3 -I -c 'import gsw; print(gsw.__version__)'` fails with `ModuleNotFoundError: No module named 'gsw'`. No page is fetched. Run `tools/sverif/fresh_points.py` with an installed, unmodified gsw value oracle, then replay the generated X column. This repository cannot manufacture independent upstream values. |
| D1.14 | repaired, bounded evidence | Sealing and error traits remain implemented; no downstream compile-fail experiment was added. A universal downstream-language claim needs that experiment, not an invented observation. |
| D2.1, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.12 | repaired for stored O rows | All `fresh_*` groups pass. Original 37-function rows retain their stored magnitude scales and sample counts; these do not establish the proposed 20 fresh points per function or the fixture sensitivity bound everywhere. |
| D2.11, D2.15 | repaired for stored O rows | `fresh_freezing_f64`, `fresh_freezing_f32`, and every other stored fresh group pass; there is no ignored test. X remains open above. |
| D2.13, D2.14 | repaired for stored scalar/component O rows | `fresh_extra_modules_both_precisions` and `fresh_points_cover_every_spec_function` pass: 91 spec functions are accounted for. Air-freezing rows use their supplemental generated table; the profile functions have explicit nonscalar reasons. This is not fresh O/X for every profile or air correction. |
| D3.1 | repaired for existing sampled range ends; universal claim open | F1's freezing endpoints now pass. Fresh extra-module points are interior samples, not every spec range end; fresh endpoint generation and independent O/X remain necessary. |
| D3.2 | repaired for stated lower ends of the original matrix | `outside_end_matrix_names_first_invalid_input` passes. It reads the specs; it does not assert an unstated upper physical validity bound. Additional functions still need their own argument matrix for an exhaustive claim. |
| D3.3, D3.4, D3.5, D3.6, D3.7, D3.8, D3.13 | repaired for tested arguments | `argument_matrix_names_first_invalid_input`, `negative_inputs_and_argument_order`, `sa_zero_is_invalid_for_sa_derivative`, and `extreme_inputs_never_give_nan` pass. The matrix covers the original 37 functions; it does not prove every extra function at every extreme or every subnormal. |
| D3.9 | repaired for tested pressures | `extreme_pressure_f32_matches_f64_or_errors` passes for 20 pressure functions. Its 1e-3 relative plus 1e-13 absolute bound is an extreme-range comparison, not a spec fixture accuracy assertion. |
| D3.10 | repaired | `recheck_public_error_variants` reaches all three variants through public calls. |
| D3.11 | repaired by implementation/unit evidence; public observation open | Private Newton iteration has a 50-step cap and zero-slope/nonfinite rejection. A public step-count observation is not exposed by the API; no API or solver instrumentation is added just to assert that observation. |
| D3.12 | repaired on the checked regimes | `potential_temperature_regimes` and `freezing_regime_is_continuous` pass. The continuity slope limits are property bounds, not oracle error bounds. |
| D3.14 | repaired for tested profile shapes | `profile_lengths_and_values` passes; existing stability/turner tests cover their own profile contracts. |
| D4.1, D4.5, D4.14, D4.18 | repaired for tested identities; universal purity open | `identities` passes. Equal bits on repeated calls were checked for rho_t, not every public function; broader purity evidence needs repeat-call coverage. |
| D4.2, D4.3, D4.6, D4.10, D4.11, D4.12, D4.13 | repaired on bounded grid | `recheck_grid_properties` passes on its 27 states. A new independent SSO potential-enthalpy point remains absent; the identity alone cannot supply it. |
| D4.4 | repaired | Corrected definition and `recheck_potential_falls_with_depth` retain the cold low-salinity counterexample; a blanket monotonicity claim would be false. |
| D4.7 | repaired for tested conversions | `identities` and the existing salinity round-trip tests cover their sampled conversions; no continuous-domain proof is asserted. |
| D4.8 | repaired for stored fresh rows; residual claim bounded | `fresh_freezing_f64` passes. Existing freezing residual properties use their documented looser bound; they do not replace the independent oracle tolerance. |
| D4.9 | repaired | `ice_density` passes. |
| D4.15 | repaired for tested stable/unstable pairs | `n_squared_both_signs_match_density_difference` and `profile_lengths_and_values` pass. The density-difference comparison is a 1e-2 relative property approximation, not a fixture tolerance. |
| D4.16 | repaired, corrected physical interpretation | `pressure_finite_difference_matches_kappa_const_t` checks an isothermal derivative per Pa. At fixed t it must compare with kappa_const_t, not the isentropic kappa_t named in the original statement. |
| D4.17 | repaired on bounded subset; universal claim open | `f32_agrees_with_f64_on_whole_grid` checks 11 functions on 27 states at 64 eps(f32). This differs from independent spec oracle accuracy; cancellation and input sensitivity require function-specific scales. |
| D5.1, D5.2, D5.3, D5.4, D5.5, D5.6, D5.7, D5.8, D5.9, D5.10, D5.11, D5.12, D5.13, D5.14 | repaired for existing binding tests; universal fresh agreement open | Recheck 3 records passing C/Go/Wasm/Python binding tests. Those tests do not establish fresh independent agreement for every later-added binding function. Factory binding runs remain necessary for the current head. |
| D5.15 | repaired | Existing C, Wasm, Go and Python surfaces are present; no absent binding is requested by this task. |
| D6.1, D6.2, D6.3, D6.4 | repaired structurally; unread sources remain explicit | `documentation_matches_every_spec` checks 91 function docs against range notes, input/result units, f32 arithmetic rules, source labels, locators and read values. `documentation_energy_f32_rule` passes. `read: none` and `locator: missing` are honest provenance, not evidence that a source was read. No page is fetched. |
| D6.5 | repaired on the base | Existing doctest evidence is in recheck 1; this repair changes no Rust API example or function. |
| D6.6 | repaired for explicit calls; exhaustive prose claim open | `tests/sverif_audit.rs::documented_c_calls_exist` reads every Markdown page under docs and checks explicit rm_teos10 calls against declarations. `documented_go_and_wasm_calls_exist` checks qualified Go and Wasm precision calls. Existing Python guide/header inventory is checked by `documentation_binding_inventory_evidence`. Unqualified names and aliases in arbitrary prose cannot be classified reliably by these scanners; a language-aware/manual exhaustive audit remains necessary. |
| D6.6 obsolete inventories | repaired for editable guides | `binding_guides_do_not_claim_38_functions` first failed on docs/wasm.md; now passes after docs/wasm.md and docs/go.md describe their listed surfaces. README.md's historical 38-function claim remains outside the task's authorized editable files. |
| D6.7 | open: protected plan | PLAN.md is not an authorized editable file for this task; owner standing rule 1 also forbids changing the task plan after planning. `plan_staleness_recorded` continues to record the four stale phrases. The owner must authorize a separate PLAN.md correction; this repair does not change a plan. |
| D7.1, D7.2 | repaired for integrity/provenance metadata | `python3 -I tools/check_fixtures.py` passes for all seven manifest entries. `fresh_inputs_and_oracle_metadata` passes. Neither proves the source mathematics independently. |
| D7.3 | repaired for original fixture budgets; universal property claim open | `fixture_rounding_budgets_follow_c9` checks every original value row in both precisions: k=16 forward, k=32 root, finite nonnegative scales. `replay_enforces_every_function_budget` checks the actual shared replay accepts oracle values and rejects an injected 2-budget error for every original function. Property bounds include truncation error, conditioning and approximate identities; comparing their bare numbers with fixture k eps scale is dimensionally invalid. Extra-table and every-property audits remain necessary for the universal claim. No tolerance is weakened. |
| D7.4 | repaired | `tests/sverif.rs` contains no ignored test. |
| D7.5, D7.6 | repaired for inventories; universal error coverage open | `fresh_points_cover_every_spec_function` and `recheck_fixture_inventory_covers_spec_functions` pass. Original fixtures contain 37 function names; extra functions use their own generated tables. Every-argument errors for every extra function remain a separate evidence requirement. |
| D7.7 | repaired | `recheck_replay_rejects_beyond_tolerance_only` passes; the new actual shared-replay budget check rejects corruption beyond tolerance for all original functions. A one-ulp change inside the tolerance is valid. |
| D7.8 | open: factory validation pending for this head | Recheck 3 records GATE GREEN for that earlier head. The session instructions explicitly prohibit a whole-gate run here. Focused tests and generator checks pass; the factory must run tools/gate.sh and observe exit 0 and final line GATE GREEN. No current-head gate result is invented. |
| Packaged repository evidence | repaired | `tests/sverif.rs` now reads evidence at runtime and checks repository-only folders before reading them. `tests/sverif_audit.rs` follows the same rule, including packages that retain docs/guide but omit docs/sverif and language folders. Missing files inside an expected present folder still fail. |

No page fetch, mutation test, fixture edit, source formula change, new lint exception,
publication, branch change or network operation is part of this repair.
