KEY_TAIL: SVERIF-FIX-R3-1-PYTHON-REFERENCE
TITLE: Teos10 SVERIF recheck 3 fix: compare Python header calls to independent references
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (D5.1 to D5.14). No test is ignored for it. The Python unbound-header test compares f64 against f32 at 1e-3, and its error test decodes constructed codes. Files it may change: python/tests/, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh points of tests/sverif/generated/fresh_points.tsv, when the Python tests call the header functions, then each result agrees with the stored oracle digits inside the stored bound.
2. Given a failing public Python solver call, when the error kind is read, then it is the kind of the Rust core error and not a constructed code.
3. Given the report, when it is read, then F3 is marked closed with the test names, or open with its grade.

KEY_TAIL: SVERIF-FIX-R3-2-ROUTE-X-AND-MATRIX
TITLE: Teos10 SVERIF recheck 3 fix: close route X, per-spec edge matrix and tolerance claims
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (D1.9, D2.2, D3.2, D6.6, D7.3, D7.8). No test is ignored for it. Route X needs a gsw module that is absent on this box (ModuleNotFoundError); until it exists the statements stay SKIPPED with that reason. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given an interpreter where `import gsw` works, when fresh_points.py runs, then route X values are stored and `fresh_*` tests compare them.
2. Given each spec outside end, when the matrix test runs, then the first invalid argument is named for every function.
3. Given the gate run in a place with a writable runtime folder for wine, when tools/gate.sh ends, then its last line is GATE GREEN and the report records it.
4. Given the stale PLAN.md text, when the owner has changed it, then the report marks D6.7 closed.
