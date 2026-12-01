# ricemath-teos10

TEOS-10 seawater thermodynamics in Rust for `f32` and `f64`, from the Gibbs functions: the Gibbs
function of seawater and its derivatives, potential and Conservative Temperature, density, expansion
and contraction coefficients, sound speed, entropy, enthalpy, heat capacity, chemical potentials, the
Gibbs function of ice Ih, the freezing temperature, salinity conversions and the buoyancy frequency
`N^2`. `no_std`, no allocation, no unsafe code, results bit-identical on every platform (all
transcendental math through `libm`).

## Status: 0.1.0 prepared, not published

All release 0.1 functions are implemented. The owner must complete the
[release checklist](docs/release-checklist-0.1.md) before publishing. Nothing is on crates.io;
the crate still has `publish = false`.

The 37 fixture-backed functions are checked against an mpmath oracle at 60 digits (two independent calculations that must
agree), against the gsw package (the TEOS-10 Gibbs SeaWater toolbox for Python) in float64, and by
properties (finite differences, signs, round trips). This crate implements the Gibbs function route
only; the 75-term polynomial of the specific volume is not in it.

```rust
use ricemath_teos10::{gibbs, pt0_from_t};

// Density at SA = 35 g/kg, t = 10 degrees C, p = 1000 dbar: 1 / g_p = 1031.3056... kg/m^3.
let rho = 1.0 / gibbs(0, 0, 1, 35.0_f64, 10.0, 1000.0).unwrap();
// Potential temperature at the surface: 9.8794... degrees C.
let pt = pt0_from_t(35.0_f64, 10.0, 1000.0).unwrap();
```

Units are those of TEOS-10: Absolute Salinity in g/kg, temperatures in degrees C (ITS-90), sea
pressure in dbar; results in SI units (a pressure derivative is per Pa).

## Functions

All 38 functions are available at the crate root and in the listed modules.
Ranges below describe the validation states of `PLAN.md` C10, not a guarantee over every
combination of inputs. Inputs must be finite; SA and sea pressure must be nonnegative.
See the module specs for input checks and cases without a finite value.

- **S**: SA 0–42 g/kg, t −2–40 °C, p 0–10⁴ dbar. Additional states:
  (SA, t, p) = (10⁻⁶, 10, 0), (120, 25, 0), (50, 70, 0), (35.16504, −5, 0).
- **C**: the smaller CT grid of C10, derived from seawater states in S;
  CT is in °C and p is 0–10⁴ dbar. This does not assert the same numeric range for CT and t.
- **I**: ice t −30–0 °C, p 0–10⁴ dbar.
  PLAN gives no numeric salinity-conversion range; those rows show their accepted input domain.

Errors come from [the validation report](docs/validation-report.json), using the larger
`max_error` across f64 and f32. The report measures error in units of `eps × scale`;
the full fixture bound is `k × eps × scale` (PLAN C9). Each function's successful fixture
rows use the same k, shown below. The last column divides the reported maximum by k,
rounded to six decimal places; report maxima are themselves rounded to three decimals.
A reported zero is rounded, not a claim of exact arithmetic. Profile validation is a
bit-for-bit comparison with pair calls, not an independent fixture error measurement.

| Module | Function | What it gives | Stated range / restrictions | Report max_error | k | Error / bound |
|---|---|---|---|---:|---:|---:|
| `gibbs` | `gibbs` | Specific Gibbs energy and derivatives through order two | S; total order ≤ 2; SA > 0 for SA derivatives | 2.194 | 16 | 0.137125 |
| `potential` | `pt_from_t` | Potential temperature at reference pressure (°C) | S; p_ref ≥ 0 | 1.746 | 32 | 0.054562 |
| `potential` | `pt0_from_t` | Potential temperature at 0 dbar (°C) | S | 1.393 | 32 | 0.043531 |
| `density` | `rho_t` | In-situ density (kg/m³) | S | 1.928 | 16 | 0.120500 |
| `density` | `specvol_t` | Specific volume (m³/kg) | S | 1.831 | 16 | 0.114437 |
| `density` | `alpha_wrt_t` | Thermal expansion at constant SA, p (1/K) | S | 0.866 | 16 | 0.054125 |
| `density` | `beta_const_t` | Haline contraction at constant t, p (kg/g) | S; SA > 0 | 1.112 | 16 | 0.069500 |
| `density` | `kappa_t` | Isentropic compressibility (1/Pa) | S | 1.826 | 16 | 0.114125 |
| `density` | `kappa_const_t` | Isothermal compressibility (1/Pa) | S | 1.831 | 16 | 0.114437 |
| `density` | `sound_speed_t` | Sound speed (m/s) | S | 1.489 | 16 | 0.093063 |
| `energy` | `entropy_t` | Specific entropy (J/(kg K)) | S | 1.893 | 16 | 0.118313 |
| `energy` | `enthalpy_t` | Specific enthalpy (J/kg) | S | 1.390 | 16 | 0.086875 |
| `energy` | `internal_energy_t` | Specific internal energy (J/kg) | S | 2.553 | 16 | 0.159562 |
| `energy` | `cp_t` | Isobaric heat capacity (J/(kg K)) | S | 1.568 | 16 | 0.098000 |
| `conservative` | `pot_enthalpy_from_pt` | Potential enthalpy at 0 dbar (J/kg) | S at p = 0, input pt | 0.644 | 16 | 0.040250 |
| `conservative` | `ct_from_pt` | Conservative Temperature from potential temperature (°C) | S at p = 0, input pt | 0.820 | 16 | 0.051250 |
| `conservative` | `pt_from_ct` | Potential temperature from Conservative Temperature (°C) | C at p = 0 | 1.046 | 32 | 0.032688 |
| `conservative` | `ct_from_t` | Conservative Temperature from in-situ temperature (°C) | S | 0.836 | 32 | 0.026125 |
| `conservative` | `t_from_ct` | In-situ temperature from Conservative Temperature (°C) | C | 0.835 | 32 | 0.026094 |
| `salinity` | `sr_from_sp` | Reference Salinity from Practical Salinity (g/kg) | SP ≥ 0 | 0.112 | 16 | 0.007000 |
| `salinity` | `sp_from_sr` | Practical Salinity from Reference Salinity | SR ≥ 0 | 0.217 | 16 | 0.013562 |
| `salinity` | `sa_from_sp` | Absolute Salinity with caller-given anomaly (g/kg) | SP ≥ 0; finite delta_sa; result ≥ 0 | 0.455 | 16 | 0.028438 |
| `salinity` | `sp_from_sa` | Practical Salinity with caller-given anomaly | SA ≥ 0; finite delta_sa; result ≥ 0 | 0.402 | 16 | 0.025125 |
| `chemical` | `chem_potential_water_t` | Chemical potential of water (J/kg) | S | 1.550 | 16 | 0.096875 |
| `chemical` | `chem_potential_relative_t` | Relative chemical potential (J/g) | S; SA > 0 | 1.964 | 16 | 0.122750 |
| `chemical` | `dilution_coefficient_t` | Dilution coefficient (J/g) | S; SA > 0 | 2.198 | 16 | 0.137375 |
| `ice` | `gibbs_ice` | Ice Ih Gibbs energy and derivatives through order two | I; total order ≤ 2 | 0.960 | 16 | 0.060000 |
| `ice` | `rho_ice` | Ice Ih density (kg/m³) | I | 0.810 | 16 | 0.050625 |
| `ct_props` | `rho` | Density from CT (kg/m³) | C | 1.980 | 32 | 0.061875 |
| `ct_props` | `specvol` | Specific volume from CT (m³/kg) | C | 1.866 | 32 | 0.058313 |
| `ct_props` | `alpha` | Thermal expansion with respect to CT (1/K) | C | 0.561 | 32 | 0.017531 |
| `ct_props` | `beta` | Haline contraction at constant CT (kg/g) | C; SA > 0 | 1.225 | 32 | 0.038281 |
| `ct_props` | `sound_speed` | Sound speed from CT (m/s) | C | 1.682 | 32 | 0.052562 |
| `ct_props` | `sigma0` | Surface density anomaly (kg/m³) | C at p = 0 | 1.678 | 32 | 0.052437 |
| `freezing` | `t_freezing` | Air-free in-situ freezing temperature (°C) | SA 0–42 g/kg; p 0–10⁴ dbar | 0.384 | 32 | 0.012000 |
| `freezing` | `ct_freezing` | Air-free Conservative freezing temperature (°C) | SA 0–42 g/kg; p 0–10⁴ dbar | 0.384 | 32 | 0.012000 |
| `stability` | `n_squared` | Two-bottle buoyancy frequency squared (1/s²) | C; SA > 0; p2 > p1; gravity > 0 | 0.005 | 32 | 0.000156 |
| `stability` | `n_squared_profile` | Profile N² and midpoint pressures in caller buffers | C; SA > 0; increasing p; gravity > 0; n ≥ 2 | N/A (no fixture rows) | — | N/A; pair equivalence |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
