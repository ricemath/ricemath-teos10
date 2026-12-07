# Worker notes: TEOS10-PYTHON-WHEEL-PYRMTEOS10
Plan: rename python/ricemath_teos10 -> python/pyrmteos10, fix imports; _native.py loads _lib/ first-after-env;
add python/pyproject.toml + setup.py (cargo build capi, copy lib, platform wheel); gate step for wheel build/install/replay;
.github/workflows/wheels.yml (cibuildwheel, no publish); docs/README install notes.
Why: owner decision 2026-12-07, installed package must find the C library.
- 2026-12-07T19:09:22Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-e87dc8edd32c4c37bc35e4ff80e68463.md, python/examples/example.py, python/pyrmteos10/__init__.py, python/pyrmteos10/__init__.pyi, python/pyrmteos10/_errors.py, python/pyrmteos10/_functions.py, python/pyrmteos10/_native.py, python/pyrmteos10/_profile.py, python/pyrmteos10/py.typed, python/tests/__init__.py, python/tests/test_example.py, python/tests/test_fresh_points.py.
- 19:09 renamed package, _native.py 3-place load, ruff-python.toml per-file path updated (needed by rename); searching for cibuildwheel pin
- 19:10 pyproject.toml (setuptools>=77: SPDX license string needs it), setup.py, python/README.md + licence copies; ruff clean. Next: gate step, try wheel build
- 19:11 gate wheel step passes standalone: py3-none-linux_x86_64 wheel, replay 8 passed from venv. Next: wheels.yml, docs, full gate
- 19:12 wheels.yml + docs done; running full tools/gate.sh
- 19:12 gate test 'only repository-file skip guards remain' rejects a tool SKIP branch: made setuptools+wheel a required prerequisite (fail), rerunning gate
- 2026-12-07T19:13:58Z launcher: no commit for 60 s; 366 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-e87dc8edd32c4c37bc35e4ff80e68463.md, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmteos10/__init__.py, python/pyrmteos10/__init__.pyi, python/pyrmteos10/_errors.py.
- 2026-12-07T19:15:00Z launcher: no commit for 61 s; 428 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-e87dc8edd32c4c37bc35e4ff80e68463.md, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmteos10/__init__.py, python/pyrmteos10/__init__.pyi, python/pyrmteos10/_errors.py.
