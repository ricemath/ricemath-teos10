# Changelog

## Unreleased

- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_teos10.h`, all 38 functions in f64 and f32, optional caller-owned error details, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/teos10`, private, not published) for the 38 functions of the C library; every fixture row replays under Node with the bits of the native build.

## 0.1.0 (not published)

- Rust API for `f32` and `f64`, `no_std`, no allocation, no unsafe code; `libm` is the only dependency.
- Shared API: sealed `Float`, `Error`, TEOS-10 constants, private Newton iteration.
- `gibbs`: `gibbs`.
- `potential`: `pt_from_t`, `pt0_from_t`.
- `density`: `rho_t`, `specvol_t`, `alpha_wrt_t`, `beta_const_t`, `kappa_t`, `kappa_const_t`, `sound_speed_t`.
- `energy`: `entropy_t`, `enthalpy_t`, `internal_energy_t`, `cp_t`.
- `conservative`: `pot_enthalpy_from_pt`, `ct_from_pt`, `pt_from_ct`, `ct_from_t`, `t_from_ct`.
- `salinity`: `sr_from_sp`, `sp_from_sr`, `sa_from_sp`, `sp_from_sa`.
- `chemical`: `chem_potential_water_t`, `chem_potential_relative_t`, `dilution_coefficient_t`.
- `ice`: `gibbs_ice`, `rho_ice`.
- `ct_props`: `rho`, `specvol`, `alpha`, `beta`, `sound_speed`, `sigma0`.
- `freezing`: `t_freezing`, `ct_freezing`.
- `stability`: `n_squared`, `n_squared_profile`.
- All 38 thermodynamic functions are re-exported at the crate root.
- Oracle fixtures for 37 functions (f64 and f32), independent mpmath routes, gsw value checks,
  property tests, and a deterministic validation report; the profile is checked against pair calls.
- Specs, fixture integrity checks, lint standard v1, documentation and the offline gate.
- Release metadata and owner checklist prepared; `publish = false` remains in place.
