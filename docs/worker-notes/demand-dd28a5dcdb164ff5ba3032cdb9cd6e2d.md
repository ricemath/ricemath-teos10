Continue the existing air-saturated freezing implementation and resolve retained review findings.
Read PLAN.md and AGENTS.md, then inspect the generator type annotations and documentation example checks.
Make only necessary changes within the authorized paths; preserve existing fixtures and function results.
Run focused checks and tools/gate.sh, and record results here.
The retained documentation changes already match source commit 302d10cc, and all 20 focused Rust tests pass. Replaced dynamic-context mp.mpf annotations with the concrete mpf type and list(a) with a.copy(); checking lint tools before the full gate.
The concrete mpmath import is not exposed by installed type metadata; reused the existing generator Num = Any convention instead. Runtime calculations and reference files remain unchanged; focused Rust tests passed in under one second.
Pyright reports 0 errors/0 warnings; Refurb exits 0; Ruff reports All checks passed. All eight scope-review paths and both reference-data folders match source head 302d10cc. The corrected full gate is running.
