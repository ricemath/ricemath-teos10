KEY_TAIL: SVERIF-FIX-R4-1-ROUTE-X-GSW
TITLE: Teos10 SVERIF recheck 4 fix: store and compare route X values from gsw
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (D1.9, D2.2). No test is ignored for it. Run tools/sverif/fresh_points.py with an interpreter in which `import gsw` works, so that column 12 of the fresh file holds route X values, and make the `fresh_*` tests compare them. If gsw cannot be imported, record the command and its output and keep the statements SKIPPED. Type no value by hand. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given an interpreter where `import gsw` works, when fresh_points.py runs, then every row of tests/sverif/generated/fresh_points.tsv with a gsw twin has a route X value and no row is typed by hand.
2. Given the regenerated file, when `cargo test --offline --test sverif` runs, then each `fresh_*` test compares the crate with route X and passes.
3. Given the report, when it is read, then D1.9 and D2.2 are yes with the test names, or SKIPPED with the failing command and its output.

KEY_TAIL: SVERIF-FIX-R4-2-DOC-NAMES-AND-TOLERANCES
TITLE: Teos10 SVERIF recheck 4 fix: audit binding names in docs and tolerance claims
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (D6.6, D7.3). No test is ignored for it. Add a test that reads every page of docs/ and checks that each binding function name it gives exists in the binding source, and a test that checks that no property test uses a tolerance tighter than the spec claims without saying so. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every page of docs/, when the name audit test runs, then each named Go, Python, C or Wasm function exists in its binding source.
2. Given each spec tolerance, when the tolerance test runs, then the fixture replay bound of each function is the bound that the spec states.
3. Given the report, when it is read, then D6.6 and D7.3 are yes with the test names, or still SKIPPED with the reason.

KEY_TAIL: SVERIF-FIX-R4-3-PLAN-STALE-TEXT
TITLE: Teos10 SVERIF recheck 4 fix: correct the stale later-list text of PLAN.md
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (D6.7). No test is ignored for it. PLAN.md still lists the Python package, gravity from latitude and ice-seawater equilibrium as later work, but python/ and stability::grav exist. This row needs the owner to allow a change of PLAN.md. Files it may change: PLAN.md, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md, when `plan_staleness_recorded` is changed to require that the stale phrases are absent, then it passes.
2. Given the report, when it is read, then D6.7 is yes with the test name.
