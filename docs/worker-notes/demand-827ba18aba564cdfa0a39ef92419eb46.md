# Notes demand-827ba18a
- Goal: Perl dist builds/tests without repo or C lib; skip library tests with reason; gate still runs them.
- Plan: inspect perl/ tests, Makefile.PL, tools/gate.sh; add skip guards; verify with git archive export.
