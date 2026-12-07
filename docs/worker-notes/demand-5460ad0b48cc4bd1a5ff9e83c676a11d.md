# Worker notes demand-5460ad0b
Task PYRMTEOS10-3: pyo3 import switch, replay through pyo3, maturin pyproject, wheels.yml, gate wheel step, docs.
Plan: read AGENTS/PLAN briefly, inspect python/, gate.sh wheel step, wheels.yml; then edit and run gate.
- moved TABLE to _table.py, wrote import switch in __init__.py; next pyproject/gate
- gate wheel step now maturin; test_pyo3_wheel.py added; running gate next
