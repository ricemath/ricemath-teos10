# Worker notes: TEOS10-PYTHON-WHEEL-PYRMTEOS10
Plan: rename python/ricemath_teos10 -> python/pyrmteos10, fix imports; _native.py loads _lib/ first-after-env;
add python/pyproject.toml + setup.py (cargo build capi, copy lib, platform wheel); gate step for wheel build/install/replay;
.github/workflows/wheels.yml (cibuildwheel, no publish); docs/README install notes.
Why: owner decision 2026-12-07, installed package must find the C library.
