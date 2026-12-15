Port the energy and ice modules to the existing generic Ada library.
Read the plan, provenance rules, Rust definitions, and Ada test framework first.
Add failing fixture replay and behavior tests before implementing the packages.
Keep changes in ada/ apart from this required work record; run focused tests and the project gate.
Read Rust energy, ice, Newton rules and existing Ada replay; all 18 ice functions are in scope. Extend replay to the two generated ice-property tables, then prove tests fail before packages exist.
- 2026-12-15T05:28:49Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: ada/tests/energy_ice_tests.adb, ada/tests/energy_ice_tests.ads, ada/tests/replay_evals.adb, ada/tests/replay_support.adb, ada/tests/replay_support.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-4a785756d06d4e5aada44e4c7dd7aad5.md.
Fixture replay tests failed because both new Ada packages were absent. Added energy and ice packages with binary64 ice complex arithmetic and the Rust Newton stop rule; next compile and add property tests.
- 2026-12-15T05:30:21Z launcher: no commit for 60 s; 244 s elapsed. Files changed so far: ada/src/ricemath_teos10-numerics-energy.adb, ada/src/ricemath_teos10-numerics-energy.ads, ada/src/ricemath_teos10-numerics-ice.adb, ada/src/ricemath_teos10-numerics-ice.ads, ada/tests/energy_ice_tests.adb, ada/tests/energy_ice_tests.ads, ada/tests/replay_evals.adb, ada/tests/replay_support.adb, ada/tests/replay_support.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-4a785756d06d4e5aada44e4c7dd7aad5.md.
Added thermodynamic signs, pressure-work identities, derivative differences, reference-state checks, f32 single-rounding tests and ice round trips. Resolved Ada casing and replay argument wiring; running focused AUnit suite now.
Focused AUnit suite passes all five cases, including energy and ice replay in both precisions plus properties. Refactored repeated ice checks into one evaluator to stay within the row line limit. Starting the full project gate.
All fixture tolerances pass unchanged. Consolidating duplicate energy and ice evaluation branches to satisfy the 800-line task bound; the full gate is still running.
