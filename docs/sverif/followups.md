KEY_TAIL: SVERIF-FIX-R2-1-FREEZING-F64
TITLE: Teos10 SVERIF recheck fix: meet the unchanged f64 freezing bounds
SIZE: m
DEPENDS_ON: none
TEXT: F1 remains C. Both original high-SA rows still fail after the merged attempt. Turn on fresh_freezing_f64 in tests/sverif.rs after a validated numerical repair; preserve all generated points, scales and bounds.
Files it may change: src/freezing.rs, tests/sverif.rs.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the stored t_freezing F1 point, when tests/sverif.rs::fresh_freezing_f64 runs, then its result meets the unchanged 32 eps scale bound.
2. Given the stored ct_freezing F1 point, when tests/sverif.rs::fresh_freezing_f64 runs, then its result meets the unchanged 32 eps scale bound.
3. Given both precisions, when tests/sverif.rs and tests/freezing.rs run, then freezing passes with fresh_freezing_f64 enabled and generated data unchanged.

KEY_TAIL: SVERIF-FIX-R2-2-PYTHON-REFERENCE-PROOF
TITLE: Teos10 SVERIF recheck fix: compare Python header calls to independent references
SIZE: m
DEPENDS_ON: none
TEXT: F3 is partly repaired. C and Go tests improved, but Python unbound-header tests compare f32 to f64 with 1e-3 relative tolerance and decode constructed NoConvergence codes. Supply Rust or pure-Go reference results for every header call, including arrays/profiles and errors. No existing ignored Python test is available to turn on; add failing regressions first.
Files it may change: python/tests/test_header_functions.py, python/tests/test_replay.py, capi/tests/replay.rs, go/cgo/teos10cgo_more_test.go, go/cgo/noconvergence_test.go.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the current C header, when python/tests/test_header_functions.py runs, then each public numeric function in both precisions has a result comparison against Rust or pure Go, including every output of array/profile functions.
2. Given a public solver input that produces NoConvergence, when python/tests/test_header_functions.py and the C/Go binding tests run, then they observe error kind 3 from the actual call and check its mapping.
3. Given an intentionally wrong reference result, when python/tests/test_header_functions.py runs its guard test, then the comparison fails; every new test finishes under one minute.

KEY_TAIL: SVERIF-FIX-R2-3-FRESH-ORACLE-COVERAGE
TITLE: Teos10 SVERIF recheck fix: supply fresh extra-module and upstream evidence
SIZE: m
DEPENDS_ON: none
TEXT: F4, D1.9 and D2.2/D2.13 need the unmodified gsw value oracle and fresh coverage beyond the original 37 functions. Reuse existing oracle definitions, never upstream source. No ignored test currently represents this coverage gap; add regressions that fail for missing rows. Retain F1/F5 ignores until their own findings close.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given all 89 spec functions, when tests/sverif.rs replays fresh generated points, then every function has an independent route O check in both precisions or an explicit documented reason it is not scalar.
2. Given available gsw value calls, when tests/sverif.rs checks route X at the same points, then exact Gibbs-route comparisons meet the spec bounds and unsupported comparisons are explicitly marked SKIPPED.
3. Given generated fresh points, when the generator checks both fixture files, then no rounded input duplicates a fixture row, and the header records oracle versions and precision.

KEY_TAIL: SVERIF-FIX-R2-4-EDGE-PROPERTY-MATRIX
TITLE: Teos10 SVERIF recheck fix: complete the remaining edge and property proofs
SIZE: m
DEPENDS_ON: none
TEXT: F4 still covers qualified or SKIPPED D3/D4 statements: per-function range/input errors, extreme f32 correctness, freezing regime continuity, unstable profiles, pressure units and whole-grid type comparison. Use indexed per-function cases rather than blanket physical assumptions. No ignored test currently covers these gaps; add failing coverage guards first.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the spec input constraints, when tests/sverif.rs runs its argument matrix, then each float input has NaN/infinity/domain checks and multiple-invalid inputs identify the first argument.
2. Given extreme inputs including f32 p=3e38 and p=1e10, when tests/sverif.rs compares against independent reference evidence, then each tested function returns a justified error or a finite value within its bound.
3. Given freezing-regime and stable/unstable profile cases, when tests/sverif.rs runs, then continuity and pair/profile identities meet the stated bounds with both N-squared signs checked.
4. Given a pressure perturbation expressed in dbar, when tests/sverif.rs computes the Pa finite difference, then the appropriate compressibility identity agrees within a justified numerical bound; f32/f64 comparisons use spec-scale bounds.

KEY_TAIL: SVERIF-FIX-R2-5-DOCUMENTATION-PROOF
TITLE: Teos10 SVERIF recheck fix: state citations and f32 rules in public function docs
SIZE: m
DEPENDS_ON: none
TEXT: F4, D6.2 to D6.7. Energy function docs omit citation/read values and the new enthalpy/internal-energy f32 rule. Audit remaining public functions against specs, retain read:none and missing locators for unread sources, and record stale PLAN statements without changing the task plan. No ignored test currently covers these gaps; introduce a focused failing documentation regression.
Files it may change: src/energy.rs, src/density.rs, src/conservative.rs, src/ct_props.rs, src/freezing.rs, src/ice.rs, src/chemical.rs, src/stability.rs, src/salinity.rs, src/potential.rs, src/gibbs.rs, tests/sverif.rs, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given every public function, when tests/sverif.rs checks its documentation against its spec, then units, actual input constraints, citation read values and the applicable f32 evaluation rule are present without invented locators.
2. Given enthalpy_t and internal_energy_t, when their examples and tests/energy.rs run, then docs describe f64 accumulation followed by one rounding and all numeric results remain unchanged.
3. Given README and docs claims, when the documented function/binding inventory is compared in tests/sverif.rs, then unsupported claims are identified and the report records the evidence and remaining stale PLAN text.

KEY_TAIL: SVERIF-FIX-R2-6-VERIFICATION-DEFINITIONS
TITLE: Teos10 SVERIF recheck fix: reconcile verification claims with oracle tolerances
SIZE: m
DEPENDS_ON: none
TEXT: F5 and the remaining F4 D7 proof obligations. D4.4's blanket potential-temperature monotonicity contradicts route O for cold low-SA water; D7.7 demands rejection of a one-ulp change inside the declared tolerance. Preserve both counterexamples and numeric bounds, make the verification definitions physically and numerically testable, and rerun unresolved gate/tool checks. Turn on recheck_potential_falls_with_depth only after replacing its false blanket assertion with the corrected criterion; do not change the core to force that assertion.
Files it may change: docs/sverif/dod.md, docs/sverif/report.md, tests/sverif.rs.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the cold low-SA counterexample, when tests/sverif.rs runs the corrected potential-temperature criterion, then it agrees with route O, preserves the recorded counterexample and has no F5 ignore.
2. Given a fixture tolerance, when tests/sverif.rs injects a perturbation beyond that tolerance, then the replay rejects it, while a one-ulp perturbation inside the tolerance is not required to fail.
3. Given the fixture inventory, when tests/sverif.rs checks coverage, then every spec-named fixture and argument-error obligation is checked explicitly and remaining gaps stay visible in the report.
