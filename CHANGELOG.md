# Release notes

- Add air-saturated freezing C and Java exports, Python ctypes/pyo3 and Perl bindings, and generated MATLAB/Octave calls; the air correction is a linear approximation.

This file lists what is new in each release, for the people who use the library.

## Unreleased

- Review gate: a review that names its base commit (`SKYBUILD_REVIEW_BASE`) runs only the gate steps of the languages that changed (`tools/gate_scope.py`); the merge gate runs every step as before.
- SIMD: the AVX2 batch kernels (`sr_from_sp_batch`, `sp_from_sr_batch`, `sa_from_sp_batch`) now run one loop in one AVX2 function for f32 and for f64 and are 2 to 5 times faster than the scalar loop (before: up to 15 times slower). The bits of each result are unchanged. See `docs/benchmarks.md`.
- SIMD review note: the earlier gate run was stopped from outside (signal 15), not by a fault of the branch; no kernel code changed for this note.
- Pages for Kotlin, PHP, Swift and Visual Basic say that the package is in preparation and name the page to use now; the Languages line links to them, and the gate has one step for each package.
- Perl: the distribution's LICENSE carries the full text of the Apache License 2.0 (in place of the web address), and a test (`perl/t/23-licence.t`) checks it.
- C library: the shared library no longer names the build folder; a program finds it through its rpath or a standard library folder, and the release check fails when the name is wrong.

- C archives: each archive holds every public header of `capi/include/` (`ricemath_teos10_bulk.h`, `ricemath_teos10_measured.h` and `ricemath_teos10_propagate.h` were missing). The release workflow checks the header list of each archive against `capi/include/`, compiles each header alone in C99 and C++11, and links all headers together with the static library.

- Release wheels: each wheel job stages LICENSE-MIT, LICENSE-APACHE and NOTICE into `python/` (`tools/python/stage_licences.sh`) before `maturin build`, and checks that every wheel carries them (`tools/python/check_wheel_licences.py`) before the upload. A test reads the workflow and refuses a build step or wheel job without the calls.

- The source package is built by `tools/python/build_sdist.sh`, which keeps the licence copies out of `python/` while maturin runs, so the release workflow no longer stops with "was already added".

- Licences: NOTICE now holds the licence texts of each crate that a compiled package contains (wheel, npm package, C archive, Go and Java copies); `tools/third_party_notices.py --check` runs in the gate. libm is listed as MIT only. The wheel's `python/NOTICE` is a copy kept out of git.
- Tests: the C page examples build the C library themselves into `target/capi-tests` (`cargo build --offline --locked --release -p ricemath-teos10-capi`, with `CARGO_BUILD_TARGET` removed), so they no longer depend on a library already in `target/release` or `target/debug`. A failed build fails the test with its error text.
- Gate and platform run: the crate package is unpacked in a new folder and tested as a user gets it; repository tests (documents, lint, other languages) are left out of the package and still run in the gate.
- Gate: the gnatcheck step (Ada coding rules) now runs when the tool is in `$HOME/.local/opt/gnatcheck/gate-bin`, which the gate puts on PATH; the rules file names `+RGoto_Statements`, `+RAbort_Statements`, `+RRecursive_Subprograms` and `+RMetrics_Cyclomatic_Complexity:20`, and the rules path is relative to the project file.
- R, MATLAB, Go, JavaScript (wasm), Java, C# and Fortran: the bulk call can fill statistics (summary, limits, histogram, groups) and has a merge function: R `teos10_bulk(..., stats =)` and `teos10_bulk_merge`; MATLAB `ricemath_teos10_bulk_stats` and `ricemath_teos10_bulk_merge`; Go `cgo.BulkWithStats` and `Merge`; JavaScript an options object as the last argument of `bulk` and `mergeBulkStatistics` (new wasm exports `rm_teos10_wasm_bulk_call_stats`, `rm_teos10_wasm_stats_*`); Java `Bulk.callWithStats` and `merge`; C# `Bulk.Call(..., statistics:)` and `Merge`; Fortran the optional argument `stats` of `teos10_bulk`, `teos10_bulk_stats_init` and `teos10_bulk_stats_merge`. The library calculates the statistics. A call with no statistics works as before. Ada, Perl, COBOL and Excel list the statistics names as missing.
- Python: `call_batch` and `call_array` take the optional keywords `summary=True`, `limits=[...]`, `histogram=(low, high, bins)`, `groups=[...]`, `values=False` (no result array), `first_row` and `stats`, and return a `BulkStatistics` object with named fields and `merge`. The library calculates the statistics in the same pass. With no such keyword the return value does not change. The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row is counted and left out of the other statistics. A percentile from a histogram is a range between two bin edges. See `docs/guide/bulk-data.md`. Sources: Welford (1962), doi:10.1080/00401706.1962.10490022, and Chan, Golub and LeVeque (1983), doi:10.1080/00031305.1983.10483115 (locators missing, not read).
- Rust: `bulk::call_batch_stats` runs a bulk call and fills a `BulkStatistics` (summary, limits, histogram, groups) in the same pass, with no stored result column when `output` is `None`, a `first_row` for chunks, and a merge of two summaries. Plain calls do not change.
- Rust API change (for release 0.2.0; the package version does not change): the measured-value types of `ricemath_teos10::uncertain` are now the shared types of the crate `ricemath-core` (`ricemath_core::measured`), so a value can go from one ricemath library to another with no conversion. `Measured::new` gives the shared `ricemath_core::measured::UncertainError`; `From` turns it into `ricemath_teos10::uncertain::UncertainError` with the same input name and text. `Fraction` is also exported, so `Measured::from_fraction` can be used. Each result, warning and error text of the `_u` and `_propagate` functions is the same; the C, wasm and Python interfaces do not change.
- R: the gate builds the package and runs all testthat tests; `r/README.md` is the user page of the R package.
- C#: each method with real inputs has an overload with the same name that takes `Measured` values (a value and a standard deviation) and gives a `Result` with the value, the standard deviation, the gradient and the warnings. The `Propagate` methods take spans and a correlation matrix. Plain calls do not change.
- New guide `docs/guide/numbers-with-an-uncertainty.md`: when to use a number with an uncertainty, what std_dev means, the plain and the uncertain call side by side in Python and R, warnings, unavailable outputs and correlated inputs. README.md has a later section `Uncertain numbers`, and each function of `docs/pages/functions.md` has a line on its uncertain form. Plain calls do not change.
- Excel add-in: 60 functions have an uncertain form with `_U` at the end, for example `TEOS10.RHO_T_U(sa, sa_sd, t, t_sd, p, p_sd)`. It gives the rows value, std_dev and note. Existing formulas do not change.
- CI: the `gate` workflow runs on pushes to `main`, `dev-*` and `release/**` and on tags, not on every task branch push; a newer run cancels an older one except for tags and release branches.

- MATLAB and Octave: every in-scope function that has a C `_propagate` export accepts a scalar struct with `value` and `std_dev` under the same name, mixed with plain numbers. The result has `value`, `std_dev`, `gradient` and `unavailable`; a near_limit note calls `warning` with the identifier `ricemath:teos10:near_limit`. `gibbs` and `gibbs_ice` are not bound in MATLAB, so they have no uncertain form there. An `Uncertain` handle cannot be recognized. Plain calls do not change.
- Bulk calls: `call_batch` (Rust, C as `rm_teos10_bulk_call`, Python, R, MATLAB, Go, JavaScript (wasm), Java, C# and Fortran) runs one function for all rows of a column; each row has the bits of the plain call and a bad row gives NaN and a status that is not 0. New: the guide `docs/guide/bulk-data.md`, the table in `docs/benchmarks.md`, the measured facts `docs/bulk-facts.json` (made by `tools/bench_bulk.py`) and the test `tests/bulk_docs.rs`.

- Add the uncertain (`_U`) forms of `t_freezing`, `t_freezing_air`, `t_freezing_dp`, `t_freezing_dsa`, `t_from_ct` and `turner_angle` to the Excel XLL.

- Excel XLL: add the `_U` form (value and standard deviation for each input, result value, std_dev and note) of 60 functions, for example `TEOS10.RHO_T_U`; the list is generated by `tools/gen_xll_uncertain.py` and the harness compares each with the C `_u` call.
- Ada tests: the test manifest `ada/tests/alire.toml` asks for AUnit 26 (`^26.0.0`) instead of any version, because AUnit 27.0.0 crashes in its text reporter after the tests pass; the library manifest does not need AUnit.
- MATLAB/Octave: add `ct_first_derivatives`, `ct_first_derivatives_wrt_t`, `pt_first_derivatives`, `melting_ice_into_seawater` and `ct_freezing_first_derivatives` (generated from the C header); `matlab/tests/test_coverage.m` fails when a scalar C function has no MATLAB wrapper.
- Ada: every function with a `_u` or `_propagate` form in the C header has a same-name `Measured` overload in `ada/` (the Ada uncertainty forms); the new test `tests/ada_uncertain_coverage.rs` is in the gate and fails when one form is removed. `docs/ada.md` lists a plain call and a call with an uncertainty for each function.
- Java: add the replay test of `tests/data/uncertain_reference.tsv` against the `Measured` overloads (value, standard deviation and gradient), a test that plain `double` and `float` calls stay unambiguous, and a section in `java/README.md` with the plain and the uncertain call side by side. Plain calls do not change.
- Go: every function with a `_u` or `_propagate` form in the C header has a `U` and a `Propagate` form in `go/`; the test `tests/go_uncertain_coverage.rs` runs in the gate and fails when one is missing.
- Python: the workflow `wheels.yml` builds a source package that needs no built C library, and wheels for free-threaded Python 3.14t; both are artifacts named `extra-...` and are not published.
- Fortran and COBOL: the gate runs all tests of both folders (the COBOL replay program is repaired and runs; a missing `cobc` or `fpm` is an error). COBOL documents `geo_strf_dyn_height_trapz`, `geo_strf_montgomery_trapz` and `n_squared_profile`; Fortran has a user page, `fortran/README.md`.
- Java: every in-scope method has an overload of the same name with `Measured` arguments that returns `Result` (`Result[]` for a function with two or three outputs), built on `Propagate`; the value has the bits of the plain result. Generated by `tools/gen_java_measured.py`.
- Perl: every in-scope function accepts `{ value => ..., std_dev => ... }` hash references under the same name, mixed with plain numbers, through the C `_propagate` exports. The result has `value`, `std_dev`, `gradient`, `warnings` and `unavailable`; a near_limit note calls `carp`. Plain calls do not change.
- COBOL: add the copybook `RMTEOS10U` with a `-U` entry for each `_propagate` function, a note field and the paragraph `RM-NOTE-TEXT-U` for the note text, and the example program `cobol/tests/uncertain.cob`. Plain calls do not change.
- Python and R: the pages `python/README.md`, `docs/python.md` and the new `r/README.md` show a plain call first and, in a later section, the plain and the uncertain call side by side, with the near_limit warning, the `unavailable` field, the type error for batch arrays and the unit of std_dev. R: the functions take objects of the class `uncertain` under the same name. Plain calls do not change.
- C: the release has archives for Windows on ARM64 and, for Linux and Windows on x86-64, for the levels x86-64-v3 and x86-64-v4 (built without fused multiply-add); the normal archives stay baseline.
- Ada: `Sa_From_Rho`, `Ct_Maxdensity`, `Frazil_Properties`, `Frazil_Properties_Potential` and `Frazil_Ratios_Adiabatic` were already in the Ada port; `docs/ada.md` now documents them with units, errors and an example. The `_u` forms are not in Ada for these functions.
- Ada: add `Measured` (value and std_dev) and `Measured_Result` (value, std_dev, gradient, note) with `Image` and `Value_Of`, and uncertain overloads of seven ice functions (`Rho_Ice`, `Specvol_Ice`, `Entropy_Ice`, `Enthalpy_Ice`, `Internal_Energy_Ice`, `Helmholtz_Energy_Ice`, `Chem_Potential_Water_Ice`). Plain calls do not change.
- Python: each scalar function also takes uncertain numbers (objects with `nominal` and `std_dev`) under the same name, with the `_propagate` C functions; add `NearLimitWarning` and `UncertainResult`. Plain calls do not change.
- JavaScript: every in-scope function accepts `{ value, stdDev }` records under the same name, mixed with plain numbers. The result has `value`, `stdDev`, `gradient`, `warnings` and `unavailable`. Plain calls do not change. The `.d.ts` file gives the plain signature first.
- C: add the `_propagate` and `_propagate_f32` exports of every in-scope plain function (header `ricemath_teos10_propagate.h`, generated by `tools/gen_capi_propagate.py`): value, std_dev, optional row-major correlation, out_value, out_std_dev, out_note and optional output-major gradient.
- Ada: the step sizes, stop rules and freezing slacks now use `Real'Model_Epsilon`, the machine epsilon, instead of `Real'Epsilon`, which was 8 times larger for `Float` and 4 times larger for `Long_Float`. Ada results from the Newton solvers and the freezing and conservative inverse functions can change in the last digits, and a stop can come one step later or earlier.
- Ada: `T_Freezing` and the functions that use it compute the ice energy with two-component sums, as Rust does. The error of the result is smaller (it was about 1.3e-13 degrees C).
- Ada gate: the AUnit tests now run in the gate. The gate adds the standard GPR folders to `GPR_PROJECT_PATH`, builds the tests in a fresh folder, and fails (naming the tool) when gprbuild or AUnit is missing, instead of printing SKIPPED. A failed Ada test fails the gate. `docs/ada.md` gains sections for the eleven freezing functions of `T_Freezing_Dsa` to `Pot_Enthalpy_Ice_Freezing`.
- Add native Ada `T_Freezing_Air` and `Ct_Freezing_Air`, tested against `tests/data/freezing_air*.tsv`. The other 16 Ada functions of the Ada release plan are not written yet.
- R: add `t_freezing_air` and `ct_freezing_air` (and the `_f32` forms), tested against `tests/data/freezing_air.tsv`.
- Rust: add `_u` and `_propagate` forms for the `ct_props` functions (`rho` to `internal_energy`), `ct_from_enthalpy` and the three CT derivative functions. The plain calls do not change.
- Rust: add `_u` and `_propagate` forms (numbers with an uncertainty) for `t_from_pt0_ice`, `pt_from_t`, `pt0_from_t`, the four salinity conversions and the nine Conservative Temperature and entropy conversions. The plain calls do not change.
- Rust: add `_u` and `_propagate` forms (numbers with an uncertainty) for `sa_freezing_from_ct`, `pressure_freezing_ct`, `pot_enthalpy_ice_freezing`, the three frazil functions, `t_freezing_air`, `ct_freezing_air`, `coriolis`, `geostrophic_velocity`, `n_squared`, `turner_angle`, `stability_ratio` and `grav`. The plain calls do not change.
- Rust: add `_u` and `_propagate` forms (numbers with an uncertainty) for the 14 in-situ temperature functions `chem_potential_water_t`, `chem_potential_relative_t`, `dilution_coefficient_t`, `rho_t`, `specvol_t`, `alpha_wrt_t`, `beta_const_t`, `kappa_t`, `kappa_const_t`, `sound_speed_t`, `entropy_t`, `enthalpy_t`, `internal_energy_t` and `cp_t`. The plain calls do not change.
- Add native Go `TFreezingAir` and `CtFreezingAir` (air-saturated freezing temperature).
- Fortran and COBOL: add `t_freezing_air` and `ct_freezing_air`, with tests against the reference files `tests/data/freezing_air*.tsv`.
- Add `TEOS10.T_FREEZING_AIR` and `TEOS10.CT_FREEZING_AIR` to the Excel XLL.
- Add `t_freezing_air` and `ct_freezing_air`: freezing temperature for an air saturation fraction from 0 to 1 (a straight line in Absolute Salinity through the two values of TEOS-10 manual section 3.33).

- Add optional ARM64 NEON salinity batch kernels and gate checks under QEMU.

- Add optional AVX2 salinity batch kernels with runtime dispatch and scalar fallback.

## Rust crate 0.1.2 and Python package 0.1.2 (2026-12-14)

- Rust: new module `batch`. The functions `sr_from_sp_batch`, `sp_from_sr_batch` and `sa_from_sp_batch` take slices and write one result for each input. Each result is the same as the result of the function for one value. `BatchError` tells you when the slices have different lengths. `batch_kernel` gives the name of the code path.
- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the other functions or their results. The Python package has no change to its functions.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17
- Go 0.1.2: 2026-12-17
- Perl (CPAN) 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17

## JavaScript and TypeScript package 0.1.1 (2026-12-11)

- First release of `@ricemath/teos10` on npm.
- It gives you the 38 functions of the library in JavaScript and TypeScript.
- The results have the same bits as the Rust library.

## Python package 0.1.1 (2026-12-11)

- First release of `pyrmathteos10` on PyPI.
- It gives you the 38 functions of the library in Python.

## Rust crate 0.1.1 (2026-12-08)

- Second release of `ricemath-teos10` on crates.io.
- The 38 functions are the same as in 0.1.0.

## Rust crate 0.1.0 (2026-12-08)

- First release of `ricemath-teos10` on crates.io.
- 38 seawater functions from the TEOS-10 Gibbs function. They work for `f32` and `f64`.
- The library works without the standard library (`no_std`). It allocates no memory and has no unsafe code. Its only dependency is `libm`.
- Gibbs function: `gibbs`.
- Temperature: `pt_from_t`, `pt0_from_t`, `pot_enthalpy_from_pt`, `ct_from_pt`, `pt_from_ct`, `ct_from_t`, `t_from_ct`.
- Density and sound, from in-situ temperature: `rho_t`, `specvol_t`, `alpha_wrt_t`, `beta_const_t`, `kappa_t`, `kappa_const_t`, `sound_speed_t`.
- Heat and energy: `entropy_t`, `enthalpy_t`, `internal_energy_t`, `cp_t`.
- Density and sound, from Conservative Temperature: `rho`, `specvol`, `alpha`, `beta`, `sound_speed`, `sigma0`.
- Salinity: `sr_from_sp`, `sp_from_sr`, `sa_from_sp`, `sp_from_sa`.
- Chemical potential: `chem_potential_water_t`, `chem_potential_relative_t`, `dilution_coefficient_t`.
- Ice and freezing: `gibbs_ice`, `rho_ice`, `t_freezing`, `ct_freezing`.
- Stability: `n_squared`, `n_squared_profile`.
- All functions are available at the crate root.

## Available in the repository, not in a package registry

- C library (`capi/`): a static library and a shared library with a header file. It has all 38 functions for `f32` and `f64`.
- Go, Perl, MATLAB and Octave, and Excel: build them from a checkout of the repository. See the page of each language.
