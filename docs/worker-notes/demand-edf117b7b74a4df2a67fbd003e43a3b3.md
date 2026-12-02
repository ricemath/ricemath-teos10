Implement the four requested CT property functions using the exact Gibbs route.
Read the plan and existing CT property implementations before adding failing tests.
Generate independent high-precision and gsw value-oracle data in the permitted new files.
Run focused tests and the project gate, preserving the protected file sets.
Added the failing test first; compilation confirms all four requested functions are absent. Implemented reference differences, salinity Newton inversion with a pure-water boundary, and f64 alpha bisection; next generate oracle rows.
The generator reuses the existing read-only sensitivity-scale helpers. Its first run exposed a multiprocessing import issue; a local worker wrapper fixes it. Independent oracle generation is running with two workers; rustfmt is applied and Python lint issues are being resolved.
