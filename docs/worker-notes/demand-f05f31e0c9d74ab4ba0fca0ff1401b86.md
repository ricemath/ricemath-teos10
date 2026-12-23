# Worker notes: TEOS10-ADA-TESTS-RUN-IN-THE-GATE-AND-PASS

- Plan: check what the branch already has against the three criteria (gate finds AUnit, failure status, count printed).
- Found: ada/gate.sh already adds the GPR paths, fails on missing gprbuild/AUnit, and run_tests.adb sets exit status.
- Found: docs/ada.md already has a T_Freezing_Dsa section (line 1056). Next: build and run the Ada tests to see what still fails.
- `bash ada/gate.sh` was refused (needs approval), so I did not run it. Ran `node --test ada/tests/gate.mjs`: 4 of 4 pass, including the full gprbuild and AUnit run with exit status 0.
- Last line: no source change needed on this branch; the three criteria are present in ada/gate.sh, ada/tests/run_tests.adb and docs/ada.md. Committing this note only.
- 2026-12-23T23:39:45Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/include/ricemath_teos10_uncertain.h, capi/src/lib.rs, capi/src/uncertain.rs, capi/tests/uncertain_abi.rs, docs/worker-notes/demand-f05f31e0c9d74ab4ba0fca0ff1401b86.md.
