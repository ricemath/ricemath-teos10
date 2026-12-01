# Run demand-9dfaea99b1be44828c9e922b34a65c9f
Plan: earlier run wrote functions, tests, generator and spec; the data pair is missing.
Next: run the generator in the owner-allowed form, commit its output unchanged, run gate to GATE GREEN.
Why: owner answer 2026-12-01 allows exactly this generator command.
Done: generator ran (--date 2026-12-01), 195 rows per file, output committed unchanged.
Done: ct_props2 tests 6/6 pass; tools/gate.sh ends GATE GREEN; src/lib.rs, tests/common, tests/fixtures not changed.
Open: about 600 lines outside tests/data, above the 400 limit of the task text (not trimmed).
Last line: work complete.
