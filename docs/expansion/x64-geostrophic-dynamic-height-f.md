# X64: geostrophic, dynamic height and frazil functions

Rust crate only. Later tasks for other languages read this file. All functions are generic over
`T: Float` and return `Result<_, Error>`. They are in the modules, not re-exported at the crate
root. Sources: the text was written from the physics; no paper, manual or other code was read
(citations in `spec/geostrophy.yaml` and `spec/frazil.yaml` say `read: none`).

## Built: module `geostrophy`

- `coriolis(lat: T) -> Result<T, Error>`: 1/s.
- `geo_strf_dyn_height_trapz(sa: &[T], ct: &[T], p: &[T], p_ref: T, out: &mut [T]) -> Result<(), Error>`: m^2/s^2.
- `geo_strf_montgomery_trapz(sa, ct, p, p_ref, out)`: the same signature; `P delta + D`, m^2/s^2.
- `geostrophic_velocity(strf_a: T, strf_b: T, distance: T, lat: T) -> Result<T, Error>`: m/s.

## Built: module `frazil` (air-free seawater)

- `frazil_ratios_adiabatic(sa: T, p: T, w_ih: T) -> Result<(T, T, T), Error>`: `(dSA/dCT, dSA/dP, dCT/dP)`, P in Pa.
- `frazil_properties(sa_bulk: T, h_bulk: T, p: T) -> Result<(T, T, T), Error>`: `(SA, CT, w_ih)`.
- `frazil_properties_potential(sa_bulk: T, h_pot_bulk: T, p: T) -> Result<(T, T, T), Error>`: `(SA, CT, w_ih)`.

## C and wasm/TypeScript

All functions of the two lists above are in `capi/` (`rm_teos10_<name>` and `_f32`) and in the
wasm package (camelCase names). Tests: `capi/tests/geo_frazil.rs` and `wasm/tests/replay.mjs`.

The Excel add-in does not expose these functions yet; `excel/tests/replay.test.ts` lists them in
`notInExcel`. Adding them needs `docs/excel.md` entries and a new count in the Excel tests.

## Python

All functions of the two lists above are in the Python package (ctypes in `python/pyrmathteos10/_geo_frazil.py`, pyo3 in `python/pyo3/src/geo_frazil.rs`). Tests: `python/tests/test_geo_frazil.py`; `test_geo_frazil_agreement` in `python/tests/test_bdd_pyo3_surface.py` (pyo3 equals ctypes).

Go: all functions of the two lists above are in `go/` (`Coriolis`, `GeoStrfDynHeightTrapz`, `GeoStrfMontgomeryTrapz`, `GeostrophicVelocity`, `FrazilRatiosAdiabatic`, `FrazilProperties`, `FrazilPropertiesPotential`). Tests: `go/geostrophy_test.go` and `go/frazil_test.go`. Float64 results match `tests/data/geo_frazil.tsv` at the same relative bounds as `tests/geostrophy.rs`.

## Already present (`freezing` module)

- Melting of ice (ice-seawater equilibrium): `melting_ice_sa_ct_ratio`,
  `melting_ice_equilibrium_sa_ct_ratio`, `melting_ice_into_seawater`, `latentheat_melting`,
  `pot_enthalpy_ice_freezing` and the freezing functions.
- `stability::grav` (gravity from latitude).

## Left out

- Dynamic height with the piecewise cubic Hermite interpolation of Barker and McDougall (2020):
  the paper was not available to this run, and code must not be written from memory. The suffix
  `_trapz` leaves room for it.
- Cunningham and isopycnal (McDougall and Klocker) streamfunctions: they need fitted constants
  or reference data from papers that were not read.
- `_poly` frazil variants: the crate has no 75-term polynomial.
- Frazil with dissolved air (`saturation_fraction`): these functions are air-free only.
- Distance between stations from longitude and latitude: the caller gives the distance.

## Open: specs not registered

AGENTS.md wants a spec in `spec/` for each public function. The specs are drafts here
(`x64-spec-draft-*.yaml`). In `spec/` they need rows in `tests/fixtures/values.tsv` or
`docs/sverif/report.md` and `tests/sverif/generated/fresh_points.tsv`, and the two modules in
`tools/check_specs.py`. A function row does not edit these files. A later row must do this.

## Reference values

`tools/oracle/gen_geo_frazil.py` (mpmath, 60 digits, on `formulas.py`) writes
`tests/data/geo_frazil.tsv`. gsw was not run. The file is not listed in
`tests/fixtures/MANIFEST`.

## Ada

Built in `ada/`: package `Ricemath_Teos10.Numerics.Geostrophy` (`Coriolis`, `Geo_Strf_Dyn_Height_Trapz`,
`Geo_Strf_Montgomery_Trapz`, `Geostrophic_Velocity`). Test: `ada/tests/geostrophy_tests.adb` (rows of
`tests/data/geo_frazil.tsv`; binary64 at 1e-9 relative, binary32 at 2e-3 relative). Not built yet: the
three frazil functions (the Ada freezing package has no `t_freezing_dsa`, `t_freezing_dp`,
`ct_freezing_first_derivatives` or `pot_enthalpy_ice_freezing`) and the Perl binding of all seven
functions (needs array wrappers in `perl/lib/Math/RiceMath/Teos10/FFI.pm`, POD, and `docs/perl.md` and
`README.md` entries, which `perl/t/20-docs.t` checks).
