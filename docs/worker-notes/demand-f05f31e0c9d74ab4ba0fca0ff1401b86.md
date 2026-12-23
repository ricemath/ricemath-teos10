# Worker notes: TEOS10-ADA-TESTS-RUN-IN-THE-GATE-AND-PASS

- Plan: check what the branch already has against the three criteria (gate finds AUnit, failure status, count printed).
- Found: ada/gate.sh already adds the GPR paths, fails on missing gprbuild/AUnit, and run_tests.adb sets exit status.
- Found: docs/ada.md already has a T_Freezing_Dsa section (line 1056). Next: build and run the Ada tests to see what still fails.
- 2026-12-23T23:39:45Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/include/ricemath_teos10_uncertain.h, capi/src/lib.rs, capi/src/uncertain.rs, capi/tests/uncertain_abi.rs, docs/worker-notes/demand-f05f31e0c9d74ab4ba0fca0ff1401b86.md.
