Implement the approved stateless C API workspace member for salinity, Gibbs, potential temperature and density.
Read the plan and repository rules first; preserve the core crate and fixture sources.
Write unit tests before the boundary implementation, then check bit equality and error behavior.
Run the focused crate tests and the declared gate; keep all work on disk for launcher snapshots.
The base focused test fails because the C API package does not exist; wrote the precision-shared unit tests before implementation.
Implemented the C boundary, error encoding, export macros and static strings; corrected nested test macro repetition and const version assembly after compiler feedback. Running focused tests and workspace clippy next.
All eight focused tests pass; workspace clippy now passes without exceptions. Version bytes use const-safe slice traversal, and export records remain single lines for header generation.
Added boundary-helper checks for panic containment and null-pointer short-circuiting; checking the C API unit tests without default features as well as the full gate.
Final focused verification passes: nine default-feature tests, eight no-default-feature unit tests, and workspace clippy. Structural checks confirm 14 single-line export records, the expected lock entry, and the core unsafe prohibition.
The full tools/gate.sh run exited successfully with GATE GREEN; all requested implementation and tests are complete, with no lint exceptions or changes to core formulas or fixtures.
Final check: the C API no_std firmware build succeeds for thumbv7em-none-eabihf (the target drops unsupported cdylib output); ready for launcher handoff.
