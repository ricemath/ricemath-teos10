Recheck the SVERIF findings after the merged fixes, preserving the assigned scope.
Read the repository plan, provenance, verification criteria and current evidence first.
Run the focused verification tests and available source/tool checks, then update grades and follow-ups.
Run the declared gate with local temporary/cache folders and record its result.
Read the plan/provenance and SVERIF inputs; enabled F1 temporarily to measure the merged result, and started focused tests and oracle availability checks.
F1 still fails exactly two stored rows (30 other tests pass); restored its justified ignore. F2 passes. Started the full local-cache gate and recomputation of all stored oracle values with mpmath 1.4.1; gsw is absent in both checked interpreters.
All 229 stored oracle values match mpmath 1.4.1 at 17 digits without changing generated data. Binding inspection shows C/Go coverage improved, but Python still compares unbound C calls only across precisions. Added bounded property and public-error rechecks; gate continues.
