I will inspect the existing Ada energy and ice port and its test coverage.
I will reduce the change to the 400-line budget by reusing existing helpers.
I will preserve formulas, validation order, and fixture coverage.
I will run focused Ada checks and the declared project gate.
The previous port adds 792 lines; repeated ice dispatch and verbose test plumbing dominate. I am reducing those while preserving fixtures and properties; focused Ada baseline is running.
The baseline Ada gate passed all five AUnit groups and SPARK checks; gnatcheck is unavailable. I replaced duplicated power arithmetic and condensed ice property evaluation without changing formulas.
All original property assertions are retained. The standard formatter expands nested assertions heavily, so I am consolidating the common assertion and replay setup rather than weakening tests.
Energy and ice assertions now reuse the existing thermodynamic AUnit group. The duplicate test group was removed; result conversion now uses shared positional aggregates. I am checking this consolidation before further reduction.
A conditional-expression result converter triggered a GNAT 14 compiler bug. I replaced it with an ordinary case statement and am rebuilding; this preserves result kinds, values, and input names.
I extracted shared Gibbs property formulas for density and ice, removing duplicate arithmetic and checks. A local identifier-shortening edit also changed names containing digits; I found and am correcting those before validation.
The shared property evaluator passes the Ada gate and all fixture/property assertions. Fixture dispatch now uses typed function registries, so replay and cross-precision checks share the same names and call targets.
I retained both oracle comparisons and full error-name checks while removing repeated replay column lookups and nested failure branches. Existing thermodynamic tests now share the same assertion helper.
- 2026-12-15T06:06:49Z launcher: no commit for 60 s; 704 s elapsed. Files changed so far: ada/src/ricemath_teos10-numerics-density.adb, ada/src/ricemath_teos10-numerics-energy.adb, ada/src/ricemath_teos10-numerics-energy.ads, ada/src/ricemath_teos10-numerics-ice.adb, ada/src/ricemath_teos10-numerics-ice.ads, ada/src/ricemath_teos10-numerics-properties.adb, ada/src/ricemath_teos10-numerics-properties.ads, ada/src/ricemath_teos10-numerics.adb, ada/tests/gibbs_tests.adb, ada/tests/replay_evals.adb, ada/tests/replay_evals.ads, ada/tests/replay_support.adb.
The consolidated Ada gate is green: all four AUnit groups pass and SPARK proves 17 checks. I started the full project gate with a writable temporary runtime directory for Wine.
The full gate is running. I removed redundant blank spacing and named-argument boilerplate from the shared tests; all numerical assertions and sample grids remain present.
