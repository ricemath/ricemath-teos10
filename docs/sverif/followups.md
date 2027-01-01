# SVERIF follow-ups (recheck 5)

Open, with the reason. Grade: B.

| Item | Reason | Needed |
|---|---|---|
| Route X (D1.9, D2.2 and route X parts of D2.3 to D2.13) | `import gsw` fails; no independent upstream value source may be used. Limit. | Run `tools/sverif/fresh_points.py` where an unmodified gsw is installed, then replay the X column. |
| F3 binding evidence on the current head | Factory binding runs not done in this session. | Factory binding gate run. |
| Stale plan phrases (D6.7) | PLAN.md is protected. Limit. | Owner authorizes a separate PLAN.md change. |
| Whole gate (D7.8) | Whole gate not run here. | Factory runs `tools/gate.sh`; expect exit 0 and GATE GREEN. |
| Universal claims (D3.1, D4.1, D4.17, D6.6 prose, D7.3) | Tests cover stated inputs only. | Function-specific scales and repeat-call coverage. |

## Ledger of findings

| Finding | Disposition | Proof or remaining requirement |
|---|---|---|
| F1 | repaired | Closed in recheck 5: `cargo test --offline --test sverif --test sverif_audit` passes with 0 ignored, including the fresh freezing groups. |
| F2 | repaired | Closed in recheck 5: the f32 energy tests in tests/sverif.rs pass in the same run, with no ignore. |
| F3 | open | Binding evidence on this head needs the factory binding gate; it was not run in this session. Grade B. |
| F4 | open | Route X needs gsw (import fails here), PLAN.md is protected, and universal claims are bounded by their tests. Grade B. |
| F5 | repaired | Closed in recheck 5: recheck_potential_falls_with_depth and recheck_replay_rejects_beyond_tolerance_only pass. |

## Ledger of statements

| Statements | Disposition | Evidence or reason |
|---|---|---|
| D1.9, D2.2 | open | `python3 -I -c 'import gsw'` fails with ModuleNotFoundError; no independent value source may be used here (limit). |
| D2.11, D2.15 | repaired | Stored O rows: the fresh freezing f64 and f32 groups pass in the recheck 5 run; route X stays open under D1.9. |
| D2.13 | open | Fresh O/X rows for extra modules are not all stored; existing fixture and property tests pass. Needs fresh_points.py with gsw. |
| D3.1 | open | Existing range-end fixtures pass; a fresh test of every extra spec end is not written. Universal claim open. |
| D3.2, D3.3, D3.9, D3.12 | repaired | Bounded evidence: outside_end_matrix_names_first_invalid_input, argument_matrix_names_first_invalid_input and related tests pass in the recheck 5 run. |
| D4.1, D4.7, D4.8, D4.11, D4.15, D4.16, D4.17 | repaired | Bounded evidence: identities, recheck_grid_properties and f32 agreement tests pass; universal claims stay open, see the report. |
| D5.1 | open | Binding tests run in the factory gate only; fresh binding agreement is not independent. Tied to F3 and F4. |
| D6.2, D6.3, D6.4 | open | Docs for energy functions lack citation and f32 rule text in some places; spec sources are unread. Limit: no source may be read. |
| D6.6 | open | Explicit binding calls are audited by sverif_audit tests; an exhaustive prose-name audit is not done. |
| D6.7 | open | PLAN.md is protected; the owner must authorize a correction. Limit, keeps its grade. |
| D7.3 | open | Fixture budgets are checked; a universal comparison of every property tolerance with its spec is not done. |
| D7.8 | open | The whole gate is not run in this session; the factory runs tools/gate.sh and must give GATE GREEN. |
