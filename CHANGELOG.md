# Release notes

This file lists what is new in each release, for the people who use the library.

## Rust crate 0.1.2 and Python package 0.1.2 (2026-12-14)

- Rust: new module `batch`. The functions `sr_from_sp_batch`, `sp_from_sr_batch` and `sa_from_sp_batch` take slices and write one result for each input. Each result is the same as the result of the function for one value. `BatchError` tells you when the slices have different lengths. `batch_kernel` gives the name of the code path.
- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the other functions or their results. The Python package has no change to its functions.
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
