# Guidance for Claude in this repository

Read [AGENTS.md](AGENTS.md) first. It holds the source denylist, the fixture rule, the
one-file-set-per-row rule, lint standard v1 and the citation rule. They apply to every task here
and override convenience.

Short form: never type a fixture value; never read Numerical Recipes, GSL, other GPL/LGPL code or
the GSW-C source; do not write GSW code from memory; a function row edits only its own module,
test and spec files; put a new file in a folder, never in the repository root; never add
`#[allow]`; never write a citation locator you did not read; do not publish or push; keep
`tools/gate.sh` green (`GATE GREEN`).
