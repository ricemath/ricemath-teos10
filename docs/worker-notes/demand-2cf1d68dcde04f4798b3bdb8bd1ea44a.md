I will resolve the language coverage merge while preserving both sides' entries.
I will verify the existing COBOL calls and replay tests for the 32 assigned functions.
I will fix the retained documentation and Kotlin generation review findings within scope.
I will run focused checks only; the factory owns the full gate run.
Resolved the coverage conflict with all four languages preserved; the COBOL footer fix is already present. Reproduced the Kotlin README generator failure and regenerated its outputs. Next: focused documentation, coverage and replay checks.
Coverage and both COBOL generator checks pass; Kotlin generation now checks cleanly. Focused Rust checks are running through mw-test while the native library and replay stream are built with two jobs.
mw-test initially added a pytest-only collection flag to cargo; retrying the named Rust tests with --full disables that selector without running the whole suite. Native release build continues; no source or fixture changes were needed.
