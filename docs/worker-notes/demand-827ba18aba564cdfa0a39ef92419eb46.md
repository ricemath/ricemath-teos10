# Notes demand-827ba18a
- Goal: Perl dist builds/tests without repo or C lib; skip library tests with reason; gate still runs them.
- Plan: inspect perl/ tests, Makefile.PL, tools/gate.sh; add skip guards; verify with git archive export.
- Repro: tarball make test fails in 03/04 (library_not_found die). Plan: t/lib/Skip.pm helper, skip_all in 03/04, gate greps prove log for skips.
