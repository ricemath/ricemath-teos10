Implement the four requested CT property functions using the exact Gibbs route.
Read the plan and existing CT property implementations before adding failing tests.
Generate independent high-precision and gsw value-oracle data in the permitted new files.
Run focused tests and the project gate, preserving the protected file sets.
Added the failing test first; compilation confirms all four requested functions are absent. Implemented reference differences, salinity Newton inversion with a pure-water boundary, and f64 alpha bisection; next generate oracle rows.
The generator reuses the existing read-only sensitivity-scale helpers. Its first run exposed a multiprocessing import issue; a local worker wrapper fixes it. Independent oracle generation is running with two workers; rustfmt is applied and Python lint issues are being resolved.
Rust library builds. Clippy found strict float equality in bisection termination; changed it to bit equality, preserving the adjacent-float stop. Generator is still running; specs and rustdoc section checks are ready pending the generated data.
Library clippy and public documentation checks pass. Oracle generation is computing root sensitivity scales; checking the first Newton step independently with gsw values while it runs.
The gsw first-step check shows a cold, near-zero-salinity Newton trial can cross below zero. Added a restart from the density secant estimate after that domain exit, retaining exact rho*beta slopes and the initial SSO attempt. Oracle scale generation continues.
Added an explicit zero-density input assertion. Both the generator and library pass their lint checks; awaiting independent high-precision data before focused replay and the full gate.
The f64 oracle file completed with 148 rows and passed independent gsw checks. The generator is now producing the f32 file with its separately rounded inputs and scales.
