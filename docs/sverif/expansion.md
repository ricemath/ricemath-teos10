# Expansion plan after release 0.1 (row TEOS10-SVERIF-3-EXPAND)

Scope: crate `ricemath-teos10` (catalog shelf row THERMO-6). This file writes no code. Sources read:
PLAN.md, PROVENANCE.md, AGENTS.md, spec/ and the `pub use` lines of src/lib.rs. No download was tried:
`SKIPPED: upstream module listing at the pinned gsw 3.6.23` (names below come from the repository only).
No reference value is typed here; every future value comes from tools/oracle.

Size unit: one row of size m = a Rust function with spec, oracle and fixtures (1 to 2 rows). Each
done-bar binding (C, wasm, Go pure, Go cgo, ctypes, pyo3) adds one row per function group.
Oracle routes O, X, P are those of PLAN.md. Licence of the gsw package: BSD-3-Clause (package
metadata, as in spec/chemical.yaml); it is run unmodified as an oracle only. GSW-C and other GSW
sources stay on the denylist of AGENTS.md section 1.

Note: PLAN.md lists "gravity from latitude" as later, but spec/turner.yaml already holds `grav`. That
item no longer holds and is not a candidate.

## Candidates

| # | Kind | Name and signature sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `z_from_p(p, lat) -> Result<T>` and `p_from_z(z, lat)`; `fn z_from_p<T: Float>(p: T, lat: T) -> Result<T, Error>` | Users hold depth, not pressure (frequent use; upstream names `z_from_p`, `p_from_z`) | TEOS-10 manual relation with `grav`; no upstream code read; manual (not yet read, `read: none`) | O, X | 2 rows | Read of the manual section on height; owner choice of the geopotential model |
| 2 | Convenience | `rho_from_pt(sa, pt, p)`; `fn rho_from_pt<T: Float>(sa: T, pt: T, p: T) -> Result<T, Error>` | Users hold potential temperature (frequent use in older data) | Composition of `rho_t` and `t_from_pt` (own spec); no new source | O, X, P | 1 row | none |
| 3 | Convenience | `sigma0_from_t(sa, t, p)`; `fn sigma0_from_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>` | In-situ temperature is the common instrument output (frequent use) | Composition of `ct_from_t` and `sigma0` | O, X | 1 row | none |
| 4 | Convenience | `rho_from_sp(sp, ct, p, lat, lon_delta_sa)`; sketch `fn rho_from_sp<T: Float>(sp: T, ct: T, p: T) -> Result<T, Error>` with `delta_sa = 0` | Instruments give practical salinity (frequent use) | Composition of `sa_from_sp` and `rho` | O, X | 1 row | Decision on the `delta_sa` argument |
| 5 | Convenience | Slice forms: `rho_slice(sa: &[T], ct: &[T], p: &[T], out: &mut [T]) -> Result<(), Error>` for `rho`, `alpha`, `beta`, `sound_speed`, `ct_from_t` | Profiles hold arrays; `n_squared_profile` and `turner_profile` are the model | Own pattern of src/stability.rs | P | 2 rows | Owner choice of one generic helper (no allocation in src/) |
| 6 | Convenience | Inverse: `sa_from_ct_rho(ct, p, rho)`; `fn sa_from_ct_rho<T: Float>(...)` | Users hold density and find salinity (textbook topic; spec/ct_props3 has `sa_from_rho`) | Own `sa_from_rho` | n/a | 0 | Not a candidate: already in spec/ct_props3.yaml (listed to avoid a duplicate) |
| 7 | Sibling | `rho_poly(sa, ct, p)`: the 75-term polynomial; `fn rho_poly<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error>` | Fast density for models (PLAN.md item 1) | The TEOS-10 / Roquet et al. paper (not read); upstream function name only | X, P | 3 rows | A session that reads the paper; coefficient generator in tools/oracle. PLAN.md reason: no source text of the 75 coefficients read. Still holds |
| 8 | Sibling | `delta_sa_atlas(lon, lat, p)`; `fn delta_sa_atlas<T: Float>(lon: T, lat: T, p: T) -> Result<T, Error>` | Gives the Absolute Salinity anomaly (PLAN.md item 2) | Atlas data with its own terms of use: OWNER CHECK needed | X | 4 rows | Data file, a data-licence check, size and `no_std` decision. PLAN.md reason: large data file. Still holds |
| 9 | Sibling | `t_freezing_sat(sa, p, saturation_fraction)`; `fn t_freezing_sat<T: Float>(sa: T, p: T, sat: T) -> Result<T, Error>` | Air-saturated water freezes lower (PLAN.md item 3) | TEOS-10 manual correction (not read); gsw BSD-3 as oracle | X, P | 2 rows | Read of the manual; PLAN.md reason: later. Still holds |
| 10 | Sibling | `geo_strf_dyn_height(sa: &[T], ct: &[T], p: &[T], p_ref: T, out: &mut [T])` | Dynamic height is a basic product of a CTD cast (PLAN.md item 5) | TEOS-10 manual (not read); gsw as oracle | X, P | 3 rows | Integration scheme decision (the oracle uses its own); a quadrature helper outside `libm` rules |
| 11 | Sibling | `frazil_ratios_adiabatic(sa, p, w_ice)`; `fn ...<T: Float>(...) -> Result<(T, T, T), Error>` | Ice-seawater equilibrium work (PLAN.md item 6) | Paper by the TEOS-10 group (not read); gsw oracle | X | 2 rows | Research; melting.yaml already holds 3 related functions |
| 12 | Adjacent | `mld(sa, ct, p, criterion)`; `fn mld<T: Float>(...) -> Result<T, Error>` | Mixed layer depth is the first product users compute from `rho` profiles | Textbook topic, no single source | P | 2 rows | Owner: catalog crate for oceanography (this crate if none); criterion choice |
| 13 | Adjacent | `o2_solubility(sp, pt)`; `fn o2_solubility<T: Float>(sp: T, pt: T) -> Result<T, Error>` | Oxygen solubility is next to the salinity functions (frequent use; upstream name `O2sol`) | Paper of Garcia and Gordon (1992), coefficients to be read (not read) | X | 2 rows | Paper read; crate owner: a chemistry-of-seawater crate, not THERMO-6 |
| 14 | Adjacent | `humid_air_density(sa_air, t, p)` family | Seawater next to moist air is the next TEOS-10 part | IAPWS-10 release (licence check) | P | 8+ rows | Another crate: a humid-air thermo crate under THERMO |
| 15 | Adjacent | `iapws95_*` pure water forms | Pure water reference for users that leave the sea | IAPWS-95 release (licence check) | P | 8+ rows | Another crate: pure-water thermo crate |

Row 6 is not counted as a candidate (a duplicate); the table holds 14 candidates.

## Draft specs (docs/sverif/proposed/)

`rho_from_pt`, `sigma0_from_t`, `rho_from_sp`, `z_from_p`, `t_freezing_sat`. They carry `status: proposed`
and are not in spec/ (tools/check_specs.py does not read them).

## Ranked list (best first)

1. `rho_from_pt` (#2), file docs/sverif/proposed/rho_from_pt.yaml. Decide: name (`rho_from_pt` or `rho_pt`) and the p_ref.
2. `sigma0_from_t` (#3), file docs/sverif/proposed/sigma0_from_t.yaml. Decide: one function or two forms.
3. `rho_from_sp` (#4), file docs/sverif/proposed/rho_from_sp.yaml. Decide: the `delta_sa` argument and the lat/lon.
4. `z_from_p` and `p_from_z` (#1), file docs/sverif/proposed/z_from_p.yaml. Decide: the geopotential model; read the manual.
5. `t_freezing_sat` (#9), file docs/sverif/proposed/t_freezing_sat.yaml. Decide: read the manual; the range of `sat`.
6. Slice forms (#5). Decide: one helper for all functions, with no allocation.
7. `geo_strf_dyn_height` (#10). Decide: the integration scheme.
8. `mld` (#12). Decide: the owner crate and the criterion.
9. `rho_poly` (#7). Decide: a paper-reading session.
10. `frazil_ratios_adiabatic` (#11). Decide: research row.
11. `o2_solubility` (#13). Decide: the owner crate and the paper.
12. `delta_sa_atlas` (#8). Decide: the data licence (owner check).
13. `humid_air_*` (#14). Decide: a new crate.
14. `iapws95_*` (#15). Decide: a new crate.
