I will inspect the COBOL binding, its replay tests, and the language coverage checker.
I will add the 32 requested CALL forms and only add replay tests where coverage is absent.
I will regenerate the COBOL gap list and run focused checks; the full gate is reserved for the factory.

Inspected existing dispatch: all 16 plain calls exist; seven uncertain forms have oracle replay, so the existing replay will also exercise the 16 public uncertain aliases with exact inputs.

The baseline assertion failed as expected: all 32 requested gaps remain. I am adding documented CALL forms and alias rows; the C library build is running for the replay check.

All requested documentation and alias rows are written; coverage and both COBOL generator checks pass. Building the native fixture stream and compiling the extended replay next.

The extended replay compiles. The alias documentation explicitly uses the existing propagation ABI; no C header, Rust source, fixture or checker change is needed for these calls.

The mw-test wrapper failed before running tests: it passed the pytest-only --collect-only flag to cargo. Retrying with selection disabled; the COBOL executable is ready for its direct focused run.

Focused language-parity tests pass (4 tests via mw-test --full). The default native stream contains only seed functions, so I will read the additional generated TSV data directly in the COBOL replay to ensure the gate exercises all requested names.

The replay now reads seven generated extension tables directly and checks O and X bounds, invalid inputs and every derivative component for the requested functions. Running it before the remaining COBOL gate steps.

Direct oracle replay exposed two boundary cases to handle explicitly: unavailable salinity derivatives at fresh water and preservation of NaN/Inf input bytes in COBOL moves. I am checking the existing uncertainty contract before correcting the test adapter.

The replay adapter now preserves nonfinite input bytes and verifies status 8 for unavailable full gradients at fresh water. Documentation explains this difference from scalar measured calls. Running all five COBOL gate programs.

All four other COBOL programs pass: freezing_air 220 rows; uncertain 185 rows; turner_profile and profiles zero differences. The last replay adapter correction adds explicit negative-infinity decoding.

Final focused checks: all five COBOL programs pass, coverage checker and self-test pass, both COBOL generated-file checks pass, and the four language-parity tests pass via mw-test --full. Full gate remains reserved for the factory as instructed.
Stopped with the implementation complete: replay passed 642 uncertain rows (90 expected unavailable full gradients), all other COBOL programs and focused checks passed; no full gate was run.
