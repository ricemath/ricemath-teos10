# Worker notes demand-5460ad0b
Task PYRMTEOS10-3: pyo3 import switch, replay through pyo3, maturin pyproject, wheels.yml, gate wheel step, docs.
Plan: read AGENTS/PLAN briefly, inspect python/, gate.sh wheel step, wheels.yml; then edit and run gate.
- moved TABLE to _table.py, wrote import switch in __init__.py; next pyproject/gate
- gate wheel step now maturin; test_pyo3_wheel.py added; running gate next
- 2026-12-07T22:01:20Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-5460ad0b48cc4bd1a5ff9e83c676a11d.md, python/pyproject.toml, python/pyrmteos10/__init__.py, python/pyrmteos10/_functions.py, python/pyrmteos10/_table.py, python/setup.py, python/tests/test_bdd_pyo3_surface.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T22:02:22Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-5460ad0b48cc4bd1a5ff9e83c676a11d.md, python/pyproject.toml, python/pyrmteos10/__init__.py, python/pyrmteos10/_functions.py, python/pyrmteos10/_table.py, python/setup.py, python/tests/test_bdd_pyo3_surface.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
