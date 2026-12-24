# Release notes

- Add air-saturated freezing C and Java exports, Python ctypes/pyo3 and Perl bindings, and generated MATLAB/Octave calls; the air correction is a linear approximation.

This file lists what is new in each release, for the people who use the library.

## Unreleased

- Ada: the step sizes, stop rules and freezing slacks now use `Real'Model_Epsilon`, the machine epsilon, instead of `Real'Epsilon`, which was 8 times larger for `Float` and 4 times larger for `Long_Float`. Ada results from the Newton solvers and the freezing and conservative inverse functions can change in the last digits, and a stop can come one step later or earlier.
- Ada: `T_Freezing` and the functions that use it compute the ice energy with two-component sums, as Rust does. The error of the result is smaller (it was about 1.3e-13 degrees C).
- Ada gate: the AUnit tests now run in the gate. The gate adds the standard GPR folders to `GPR_PROJECT_PATH`, builds the tests in a fresh folder, and fails (naming the tool) when gprbuild or AUnit is missing, instead of printing SKIPPED. A failed Ada test fails the gate. `docs/ada.md` gains sections for the eleven freezing functions of `T_Freezing_Dsa` to `Pot_Enthalpy_Ice_Freezing`.
- Add native Ada `T_Freezing_Air` and `Ct_Freezing_Air`, tested against `tests/data/freezing_air*.tsv`. The other 16 Ada functions of TEOS10-LANG-REST-GO-ADA are not written yet.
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
