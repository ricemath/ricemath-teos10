Recheck the SVERIF findings after the merged fixes, preserving the assigned scope.
Read the repository plan, provenance, verification criteria and current evidence first.
Run the focused verification tests and available source/tool checks, then update grades and follow-ups.
Run the declared gate with local temporary/cache folders and record its result.
Read the plan/provenance and SVERIF inputs; enabled F1 temporarily to measure the merged result, and started focused tests and oracle availability checks.
F1 still fails exactly two stored rows (30 other tests pass); restored its justified ignore. F2 passes. Started the full local-cache gate and recomputation of all stored oracle values with mpmath 1.4.1; gsw is absent in both checked interpreters.
All 229 stored oracle values match mpmath 1.4.1 at 17 digits without changing generated data. Binding inspection shows C/Go coverage improved, but Python still compares unbound C calls only across precisions. Added bounded property and public-error rechecks; gate continues.
Focused recheck: 32 pass, 2 justified ignores. New F5 documents D4.4's false blanket monotonicity claim: crate and route O both give pt0=-0.984670407574792... for (0.5,-1,4321). D7.7 also conflicts with positive tolerance: a one-ulp change is allowed by the fixture bound.
- 2026-12-07T01:17:09Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-efa39fc3a23c410ca2cd3a443a01bdbd.md, tests/sverif.rs.
Rewrote the report with evidence/limits for every previous no or SKIPPED statement and six bounded R2 follow-ups. Grade remains C; F2 closed, F1/F3/F4 and new definition issue F5 remain open. Restarted the gate after isolating the false D4.4 assertion.
Final gate passed workspace/no_std/doc checks, C smoke tests, Python (128 tests), wasm (10190 equal-bit rows) and Go race tests; remaining binding/tool stages continue. Follow-up format checks pass for all six blocks.
Ignored-only verification reproduces both open regression tests (F1 and F5), with no unexpected failures. Scope comparison against the original base changes only report, follow-ups, SVERIF tests and required notes (258 added lines); protected paths and generated data are untouched. Gate passed Perl and reached Octave.
Gate also passed Perl's 1865 tests and Octave's 8268 replay rows with zero differences; Excel checks are running. No production numerical implementation was changed by this recheck.
Final gate exited 1 only at the XLL Wine harness: wineserver cannot create its runtime directory on a read-only filesystem. Every earlier stage passed; GATE GREEN was not reached. Report records D7.8 as environment-blocked; no service/configuration change attempted.
Finished: report and six R2 follow-ups written, F2 closed, grade C retained, 32 focused tests pass and two documented ignored regressions reproduce. Protected paths and generated values remain unchanged.
