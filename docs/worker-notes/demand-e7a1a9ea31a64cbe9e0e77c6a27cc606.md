# Worker notes: TEOS10-PYPI-VERSION-0-1-1-IN-THE-WHOLE-TREE

Plan: move every current-version statement from 0.1.0 to 0.1.1 (Cargo.toml files, lock entries
of own packages, pyproject, CITATION.cff, language packages, gate wheel name, VERSION tests).
Keep 0.1.0 release history text. Add a gate check that pyproject version equals root crate version.
Update docs/python-release.md: Python version follows crate, first PyPI release 0.1.1, tag py-v0.1.1.
Then run tools/gate.sh until GATE GREEN.
