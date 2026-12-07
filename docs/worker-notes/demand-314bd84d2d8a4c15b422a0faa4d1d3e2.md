# demand-314bd84d
Fix post-check: pyright errors in python/tests/test_bdd_pyo3_surface.py (__all__, memoryview.cast) and cut diff to <=400 lines.
Plan: trim the surface test and stubs, reuse _errors/_functions helpers, rerun focused tests and gate.
- Swapped duplicate _native_pyo3.pyi for a re-export of __init__.pyi, dropped the feature file, fixed the pyright __all__/cast findings; running gate next.
