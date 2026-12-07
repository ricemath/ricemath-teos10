# demand-314bd84d
Fix post-check: pyright errors in python/tests/test_bdd_pyo3_surface.py (__all__, memoryview.cast) and cut diff to <=400 lines.
Plan: trim the surface test and stubs, reuse _errors/_functions helpers, rerun focused tests and gate.
- Swapped duplicate _native_pyo3.pyi for a re-export of __init__.pyi, dropped the feature file, fixed the pyright __all__/cast findings; running gate next.
- 2026-12-07T21:35:23Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-314bd84d2d8a4c15b422a0faa4d1d3e2.md, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs, python/pyrmteos10/_native_pyo3.pyi, python/tests/test_bdd_pyo3_surface.py, tools/gate.sh, tools/lint/ruff-python.toml.
- 2026-12-07T21:36:24Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-314bd84d2d8a4c15b422a0faa4d1d3e2.md, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs, python/pyrmteos10/_native_pyo3.pyi, python/tests/test_bdd_pyo3_surface.py, tools/gate.sh, tools/lint/ruff-python.toml.
- 2026-12-07T21:37:24Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-314bd84d2d8a4c15b422a0faa4d1d3e2.md, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs, python/pyrmteos10/_native_pyo3.pyi, python/tests/test_bdd_pyo3_surface.py, tools/gate.sh, tools/lint/ruff-python.toml.
- 2026-12-07T21:38:24Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-314bd84d2d8a4c15b422a0faa4d1d3e2.md, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs, python/pyrmteos10/_native_pyo3.pyi, python/tests/test_bdd_pyo3_surface.py, tools/gate.sh, tools/lint/ruff-python.toml.
- Gate GREEN; pyo3 step 13 passed in 0.17s (7 surface tests). Task diff 394 lines. Done.
