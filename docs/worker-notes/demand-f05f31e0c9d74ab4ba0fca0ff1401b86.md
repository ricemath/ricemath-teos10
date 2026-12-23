# Worker notes: TEOS10-ADA-TESTS-RUN-IN-THE-GATE-AND-PASS

- Plan: check what the branch already has against the three criteria (gate finds AUnit, failure status, count printed).
- Found: ada/gate.sh already adds the GPR paths, fails on missing gprbuild/AUnit, and run_tests.adb sets exit status.
- Found: docs/ada.md already has a T_Freezing_Dsa section (line 1056). Next: build and run the Ada tests to see what still fails.
