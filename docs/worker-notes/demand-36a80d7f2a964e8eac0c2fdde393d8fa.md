# Worker notes for TEOS10-NUMBER-FORMS-C (demand-36a80d7f2a964e8eac0c2fdde393d8fa)

Plan:
1. Check git status/history and inspect the Excel failure (`ADIABATIC_LAPSE_RATE_ICE_U: excel/generated/functions.json differs at line 27`).
2. Regenerate `excel/generated/functions.json` with `node excel/tools/addin.mjs functions-json`, update `docs/excel.md` with any missing `TEOS10.*_U` table rows, and run all Excel steps of `tools/gate.sh`.
3. Check all remaining steps after Excel in `tools/gate.sh` and `tools/gate.d/` (and any other name/coverage/lint/doc checks) to ensure no further failures remain.
4. Commit all fixes and summarize checks run.
- Regenerated `excel/generated/functions.json` (+537 lines) and added 15 missing `TEOS10.*_U` ice rows to `docs/excel.md`. Next: run Excel lint, functions-json --check, check-manifest, Node tests, and add-in build.
- 2027-01-02T07:30:47Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/excel.md, docs/worker-notes/demand-36a80d7f2a964e8eac0c2fdde393d8fa.md, excel/generated/functions.json.
- Excel tests ran: 41/42 passed; `excel/tests/addin.test.ts` expected 156 functions instead of 171 (156 + 15 new ice `_U` functions). Updated count to 171 and re-running Excel lint, tests, and build.
- All Excel checks passed: lint, functions-json --check, check-manifest, 42/42 Node tests, and add-in build. Also check_pages, check_user_text, check_language_functions, gen_number_forms, and check_plain_words passed. Committing Excel fixes; next checking XLL, Java, Kotlin, PHP, Swift, VB, and gate.d steps.
- 2027-01-02T07:32:48Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/excel.md, docs/worker-notes/demand-36a80d7f2a964e8eac0c2fdde393d8fa.md, excel/generated/functions.json, excel/tests/addin.test.ts.
- 2027-01-02T07:33:50Z launcher: no commit for 62 s; 304 s elapsed. Files changed so far: docs/excel.md, docs/worker-notes/demand-36a80d7f2a964e8eac0c2fdde393d8fa.md, excel/generated/functions.json, excel/tests/addin.test.ts.
- Ran steps after Excel: Java, Kotlin, PHP, VB, and gate.d (15, 64, 65) passed; Swift failed `CoverageTests.testEachHeaderFunctionHasACallOrAReason` (missing 172 `_ratio`/`_i64` entries in `swift/not-in-this-package.tsv`). Added them and re-ran `swift/gate.sh` (15/15 passed). Next: check XLL, generators, and assistant check.
- 2027-01-02T07:35:55Z launcher: no commit for 62 s; 429 s elapsed. Files changed so far: docs/excel.md, docs/worker-notes/demand-36a80d7f2a964e8eac0c2fdde393d8fa.md, excel/generated/functions.json, excel/tests/addin.test.ts, swift/not-in-this-package.tsv.
- Generators, assistant check, XLL cross build/wine harness, parts, bibliography, basics, lint standard v1, cargo fmt, ruff, and cargo doc (-D warnings) all passed. Next: run `tools/lint.sh --all` and `cargo test --workspace --offline -j 2 --no-fail-fast`.
- 2027-01-02T07:37:28Z launcher: no commit for 62 s; 522 s elapsed. Files changed so far: docs/excel.md, docs/worker-notes/demand-36a80d7f2a964e8eac0c2fdde393d8fa.md, excel/generated/functions.json, excel/tests/addin.test.ts, swift/not-in-this-package.tsv.
- 2027-01-02T07:38:30Z launcher: no commit for 62 s; 584 s elapsed. Files changed so far: docs/excel.md, docs/worker-notes/demand-36a80d7f2a964e8eac0c2fdde393d8fa.md, excel/generated/functions.json, excel/tests/addin.test.ts, swift/not-in-this-package.tsv.
- 2027-01-02T07:39:33Z launcher: no commit for 62 s; 647 s elapsed. Files changed so far: docs/excel.md, docs/worker-notes/demand-36a80d7f2a964e8eac0c2fdde393d8fa.md, excel/generated/functions.json, excel/tests/addin.test.ts, swift/not-in-this-package.tsv.
- 2027-01-02T07:40:35Z launcher: no commit for 62 s; 709 s elapsed. Files changed so far: docs/excel.md, docs/worker-notes/demand-36a80d7f2a964e8eac0c2fdde393d8fa.md, excel/generated/functions.json, excel/tests/addin.test.ts, swift/not-in-this-package.tsv.
- Final verification complete: `tools/lint.sh --all` (all 17 languages clean) and `cargo test --workspace --offline --locked -j 2 --no-fail-fast` (all tests and 301 doctests) passed. Ready to finish.
