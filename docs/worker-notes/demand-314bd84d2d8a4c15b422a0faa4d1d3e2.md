# demand-314bd84d
Fix post-check: pyright errors in python/tests/test_bdd_pyo3_surface.py (__all__, memoryview.cast) and cut diff to <=400 lines.
Plan: trim the surface test and stubs, reuse _errors/_functions helpers, rerun focused tests and gate.
