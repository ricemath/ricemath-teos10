I will document the existing C interface and add its runnable C99 example.
I will extend the C smoke checks for caller-owned error details without changing existing checks.
I will add the final gate step, capture example output, and verify output mismatch detection.
I will run the project gate and record results and timing here for the launcher commit.
Added the gate comparison and smoke detail checks first; the isolated new step fails because the example is absent. An initial harness lacked set -e; reran with set -eu to confirm failure. Writing the example and guide next.
- 2026-12-02T11:48:23Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: CHANGELOG.md, PLAN.md, capi/examples/example.c, capi/tests/smoke.c, docs/worker-notes/demand-b533ce1fad7f4da38e5bbcd1e246d718.md, tools/gate.sh.
Example output captured directly from its executable; C99 smoke passes 199 checks. README uses Citations and licence rather than Licence, so the new section precedes that existing heading unchanged. Guide and all 38 table entries are written; next verify comparison failure and run gate.
Commit-message evidence: new gate step took 0.395 seconds; changing one expected number returned 1 with diff; restored captured output and static/shared comparisons passed. Simulated absent cc selects exact skip text and ends GATE GREEN.
Full gate caught clang-tidy isolate-declaration and struct-memory-comparison diagnostics. Split example declarations and copy the detail representation into a byte array before comparing all zero bytes; rerunning focused C lint and gate.
Focused clang-tidy now passes, and the full gate has passed C lint and reached Rust tests. Checked the table against the generated header: all 38 thermodynamic C exports appear exactly once; the example remains below 50 lines.
Workspace Rust tests and 90 doctests passed; validation report matches. Gate is compiling and testing no_std host mode next; no further code changes are pending.
Host no_std tests and documentation build passed. Embedded target is installed; gate is validating its builds before the final C smoke and static/shared example comparisons.
Finished: nice -n 10 tools/gate.sh exited 0 and ended GATE GREEN, including C lint, 199 smoke checks, host no_std tests, embedded static library, and both documented example comparisons. Mismatch and no-cc trials passed; added gate time 0.395 seconds. All requested changes are complete; launcher owns the commit.
