I will inspect the XLL API and coverage tests for the eight named C functions.
I will add existing-name mappings or technical exclusions where the cell interface cannot expose an API.
I will implement any remaining wrappers with focused tests, regenerate the XLL gap list, and run relevant gate steps.
The full gate is reserved for factory validation under the session instructions.

Inspected XLL entry points and coverage: five scalar/text metadata APIs are representable; three bulk mutation APIs require native records and pointers. Next: tests first, then wrappers and explicit coverage reasons.

Added C harness tests before the wrappers: metadata replay from the existing oracle result stream, string validation, unknown names/IDs, and numeric conversion boundaries. Building the Windows C library for the failing test.

The test build needs the Rust native link list (the fallback lacks synchronization imports on this toolchain). Retrieving it using the exact gate command, then running the failing metadata harness.

Metadata tests cover the current C header contracts: unknown identifiers return -1; invalid cell types, non-ASCII names, embedded NUL and out-of-range numeric IDs give NUM.

The pre-implementation harness failed as expected on missing metadata exports. Added five stateless wrappers, registration rows, README/guide entries and three technical exclusions. Regenerated gaps with the checker.

mw-test selected no Rust files and attempted an unsupported --collect-only option; running the two named Rust coverage tests directly with offline locked cargo. XLL GCC, Wine replay and clang-tidy checks are running.

Windows harness passed: 184 registrations, 4134 metadata names, all numerical replays and invalid cases, zero failures. Rust XLL coverage: 9 passed. Clang-tidy passed; fixing cppcheck unused-variable warning in the overlong-string test without an exception.

Gap comparison against the pinned base initially hit output truncation from the git shim; git --no-pager returns complete text. Final comparison verifies exactly eight removals and no additions. Simplifying invalid-string test inputs to initialized arrays for cppcheck.

Final focused results: GCC with all gate warning flags passed; Wine harness reports 184 registrations, 4134 metadata replay names and zero failures; cppcheck passed; both Rust XLL coverage suites passed (9 tests); language checker and self-test passed; parts check passed. Pinned-base gap comparison passed using the redirected git-show text: exactly 8 removed, 0 added. All requested work is written; full gate remains for factory validation.
