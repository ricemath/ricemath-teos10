# Worker notes: TEOS10-PYPI-VERSION-0-1-1-IN-THE-WHOLE-TREE

Plan: move every current-version statement from 0.1.0 to 0.1.1 (Cargo.toml files, lock entries
of own packages, pyproject, CITATION.cff, language packages, gate wheel name, VERSION tests).
Keep 0.1.0 release history text. Add a gate check that pyproject version equals root crate version.
Update docs/python-release.md: Python version follows crate, first PyPI release 0.1.1, tag py-v0.1.1.
Then run tools/gate.sh until GATE GREEN.
- 2026-12-09T02:32:19Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, docs/matlab.md, docs/python-release.md, docs/worker-notes/demand-e7a1a9ea31a64cbe9e0e77c6a27cc606.md, excel/manifest.xml, excel/package.json, excel/tests/addin.test.ts, go/teos10.go, matlab/pkg/DESCRIPTION.
- 2026-12-09T02:33:20Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, docs/matlab.md, docs/python-release.md, docs/worker-notes/demand-e7a1a9ea31a64cbe9e0e77c6a27cc606.md, excel/manifest.xml, excel/package.json, excel/tests/addin.test.ts, go/teos10.go, matlab/pkg/DESCRIPTION.
