I will inspect the task base, current number-form tool and gate state first.
Then I will complete only the scoped tool, gate step, and changelog work.
I will verify with the tool's focused check and relevant lint commands, not the full gate.
- 2027-01-01T09:25:48Z launcher: no commit for 63 s; 94 s elapsed. Files changed so far: docs/worker-notes/demand-eec54a1846954a969bb2ac7a372fcdc7.md.
The checkout had only a stub; I recovered the expanded parser/check implementation from this task branch history.
Focused number-form check, ruff check/format, lint-standard check, and cargo fmt all pass.
That recovered version still contains placeholder --write/--join handlers, so the full requested generator is not complete; the original long tool text must be ported before this row can close.
