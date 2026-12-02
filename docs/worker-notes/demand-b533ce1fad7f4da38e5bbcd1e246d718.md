I will document the existing C interface and add its runnable C99 example.
I will extend the C smoke checks for caller-owned error details without changing existing checks.
I will add the final gate step, capture example output, and verify output mismatch detection.
I will run the project gate and record results and timing here for the launcher commit.
Added the gate comparison and smoke detail checks first; the isolated new step fails because the example is absent. An initial harness lacked set -e; reran with set -eu to confirm failure. Writing the example and guide next.
- 2026-12-02T11:48:23Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: CHANGELOG.md, PLAN.md, capi/examples/example.c, capi/tests/smoke.c, docs/worker-notes/demand-b533ce1fad7f4da38e5bbcd1e246d718.md, tools/gate.sh.
