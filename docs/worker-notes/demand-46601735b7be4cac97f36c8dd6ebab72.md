Start: read AGENTS.md, compare C header _u forms to ada/, add missing Frazil/Stability/Geostrophy overloads.
Plan: add Triple_Measured overloads for 3 Frazil fns in frazil.ads/.adb via Propagate_N + 5pt FD + regime-aware seam; tests in ada/tests/frazil_tests.adb; feature+bdd file.
Wrote Frazil spec+body overloads; next: build (gprbuild), then tests
