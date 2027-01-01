I will extract the Maven package version validation into a standard-library Python program.
I will preserve release triggers, publish checks, native library checks, and pinned actions.
I will add focused regression coverage and a gate part, then run Java and affected checks.
The full gate is reserved for the factory under the session instructions.
Confirmed the package step gates tag comparison on push; the separate publish job is correct. Read both workflow consumers and located the Java gate steps; next add regression checks before extracting the script.
The gate regression failed before the new program existed, and PackagingTest failed before workflow integration. Extracted version validation and retained the exact native count, Maven command, triggers, and publish job; running focused regressions next.
Focused Maven gate and PackagingTest pass. The wrapper's automatic selection sent --collect-only to Cargo; reran with --full to select only wheel_licence_steps.rs. Added isolated Cargo/POM mismatch cases and started the native library build for Java tests.
All 11 focused Rust workflow tests pass. The Maven gate covers branch/manual builds, strict tag failures, and independent Cargo/C API version mismatches. Addressed Python lint findings without exceptions; checking packaging and the complete Java steps next.
Native C library build succeeded. Running the Java gate section and testing wheel_licence_steps from a freshly unpacked crate; Python validation remains standard-library only and passes focused lint after formatting.
The packaged crate passed all 11 Rust workflow tests. Java compilation and all ten direct-library test mains passed; the extracted section then hit its missing shell heading helper. Running only the remaining offline-jar section and javadoc, with no repository change needed for that invocation issue.
The remaining offline-jar checks are running. Focused Clippy completed with warnings denied; Python lint, shell syntax, and repository lint checks pass. Final review confirms the workflow diff touches only the package version check.
