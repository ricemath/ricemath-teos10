# ricemath-teos10

Compute TEOS-10 seawater density (kg/m³), sound speed (m/s), temperature (°C) and salinity (g/kg) in Rust for engineers and scientists, using seawater Gibbs functions and the IAPWS ice Ih equation of state.

## What you can compute

These guide pages are planned for the next documentation rows; the function index below covers the current API.

- [Compute seawater density and sound speed from temperature](docs/guide/seawater-density-and-sound-speed.md), with expansion, contraction and compressibility.
- [Convert potential and Conservative Temperature](docs/guide/potential-and-conservative-temperature.md), including potential enthalpy and inverse conversions.
- [Convert Practical, Reference and Absolute Salinity](docs/guide/practical-reference-and-absolute-salinity.md), with a caller-supplied salinity anomaly.
- [Compute seawater entropy, enthalpy and heat capacity](docs/guide/seawater-entropy-enthalpy-and-heat-capacity.md), including internal energy.
- [Compute Gibbs derivatives and chemical potentials](docs/guide/seawater-gibbs-derivatives-and-chemical-potentials.md), including the dilution coefficient.
- [Compute ice density and seawater freezing temperature](docs/guide/ice-density-and-seawater-freezing-temperature.md), for air-free seawater.
- [Compute buoyancy frequency from a water-column profile](docs/guide/buoyancy-frequency-from-water-column-profile.md), using caller-supplied gravity.

## Install and compute seawater density

Release 0.1.0 is prepared but unpublished; `publish = false` remains set.
Use a local checkout as a Cargo dependency, replacing the path with its location:

```toml
[dependencies]
ricemath-teos10 = { path = "../ricemath-teos10-rust" }
```

Compute density, surface potential temperature and Conservative Temperature from Absolute Salinity, in-situ temperature and sea pressure:

```rust
use ricemath_teos10::{ct_from_t, pt0_from_t, rho_t};
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // In-situ temperature, degrees C (ITS-90)
let p = 1000.0; // Sea pressure, dbar
let density = rho_t(sa, t, p)?; // kg/m^3
let pt = pt0_from_t(sa, t, p)?; // Potential temperature at 0 dbar, degrees C
let ct = ct_from_t(sa, t, p)?; // Conservative Temperature, degrees C
assert!(density.is_finite() && pt.is_finite() && ct.is_finite());
assert!(pt < t);
Ok(())
```

The example body runs in a test returning `Result<(), ricemath_teos10::Error>`;
use the same return type in your function to propagate errors with `?`.
See the [release checklist](docs/release-checklist-0.1.md) for the publication status.

## Find a function by quantity

All functions below are exported at the crate root. Scalar functions return `Result<T, Error>`;
the profile function writes caller-provided buffers and returns `Result<(), Error>`.
`T` is `f32` or `f64` through the sealed `Float` trait.

Input notation: `sa` is Absolute Salinity (g/kg), `sr` is Reference Salinity (g/kg),
`sp` is dimensionless Practical Salinity, and `delta_sa` is the salinity anomaly (g/kg).
`t` is in-situ temperature (°C, ITS-90), `ct` is Conservative Temperature (°C),
and `pt` is potential temperature referenced to surface pressure (°C) unless stated otherwise.
`p` and `p_ref` are sea pressures (dbar): absolute pressure minus 10.1325 dbar.
All pressure derivatives are per Pa.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `gibbs` | Gibbs energy derivative, J/kg / ((g/kg)^ns K^nt Pa^np) | `ns, nt, np` (orders); `sa` (g/kg), `t` (°C), `p` (dbar) | Total order at most 2; zero orders give Gibbs energy. |
| `pt_from_t` | Potential temperature (°C) | `sa` (g/kg), `t` (°C), `p, p_ref` (dbar) | Entropy-equation root at the requested reference pressure. |
| `pt0_from_t` | Surface potential temperature (°C) | `sa` (g/kg), `t` (°C), `p` (dbar) | Reference pressure is 0 dbar. |
| `rho_t` | Density (kg/m³) | `sa` (g/kg), `t` (°C), `p` (dbar) | Reciprocal Gibbs pressure derivative. |
| `specvol_t` | Specific volume (m³/kg) | `sa` (g/kg), `t` (°C), `p` (dbar) | Gibbs pressure derivative. |
| `alpha_wrt_t` | Thermal expansion (1/K) | `sa` (g/kg), `t` (°C), `p` (dbar) | With respect to in-situ temperature at fixed salinity and pressure. |
| `beta_const_t` | Haline contraction (kg/g) | `sa` (g/kg), `t` (°C), `p` (dbar) | At fixed in-situ temperature and pressure; `sa > 0`. |
| `kappa_t` | Isentropic compressibility (1/Pa) | `sa` (g/kg), `t` (°C), `p` (dbar) | Holds entropy and salinity fixed. |
| `kappa_const_t` | Isothermal compressibility (1/Pa) | `sa` (g/kg), `t` (°C), `p` (dbar) | Holds temperature and salinity fixed. |
| `sound_speed_t` | Sound speed (m/s) | `sa` (g/kg), `t` (°C), `p` (dbar) | From Gibbs derivatives. |
| `entropy_t` | Specific entropy (J/(kg K)) | `sa` (g/kg), `t` (°C), `p` (dbar) | Negative Gibbs temperature derivative. |
| `enthalpy_t` | Specific enthalpy (J/kg) | `sa` (g/kg), `t` (°C), `p` (dbar) | Uses absolute temperature. |
| `internal_energy_t` | Specific internal energy (J/kg) | `sa` (g/kg), `t` (°C), `p` (dbar) | Subtracts absolute-pressure work from enthalpy. |
| `cp_t` | Isobaric heat capacity (J/(kg K)) | `sa` (g/kg), `t` (°C), `p` (dbar) | At fixed salinity and pressure. |
| `pot_enthalpy_from_pt` | Potential enthalpy (J/kg) | `sa` (g/kg), `pt` (°C) | Enthalpy at 0 dbar. |
| `ct_from_pt` | Conservative Temperature (°C) | `sa` (g/kg), `pt` (°C) | Potential enthalpy divided by the TEOS-10 reference heat capacity. |
| `pt_from_ct` | Surface potential temperature (°C) | `sa` (g/kg), `ct` (°C) | Newton inversion of `ct_from_pt`. |
| `ct_from_t` | Conservative Temperature (°C) | `sa` (g/kg), `t` (°C), `p` (dbar) | Converts through surface potential temperature. |
| `t_from_ct` | In-situ temperature (°C) | `sa` (g/kg), `ct` (°C), `p` (dbar) | Converts back at the requested sea pressure. |
| `sr_from_sp` | Reference Salinity (g/kg) | `sp` (dimensionless) | TEOS-10 reference composition scaling. |
| `sp_from_sr` | Practical Salinity (dimensionless) | `sr` (g/kg) | Inverse Reference Salinity scaling. |
| `sa_from_sp` | Absolute Salinity (g/kg) | `sp` (dimensionless), `delta_sa` (g/kg) | Caller supplies the anomaly; no atlas. |
| `sp_from_sa` | Practical Salinity (dimensionless) | `sa, delta_sa` (g/kg) | Removes the supplied anomaly. |
| `chem_potential_water_t` | Water chemical potential (J/g) | `sa` (g/kg), `t` (°C), `p` (dbar) | Supports pure water at `sa = 0`. |
| `chem_potential_relative_t` | Relative chemical potential (J/g) | `sa` (g/kg), `t` (°C), `p` (dbar) | Gibbs salinity derivative; `sa > 0`. |
| `dilution_coefficient_t` | Dilution coefficient (J/g) | `sa` (g/kg), `t` (°C), `p` (dbar) | Salinity times the second salinity derivative; `sa > 0`. |
| `gibbs_ice` | Ice Ih Gibbs derivative, J/kg / (K^nt Pa^np) | `nt, np` (orders); `t` (°C), `p` (dbar) | IAPWS-06; total order at most 2. |
| `rho_ice` | Ice Ih density (kg/m³) | `t` (°C), `p` (dbar) | Reciprocal ice Gibbs pressure derivative. |
| `rho` | Density (kg/m³) | `sa` (g/kg), `ct` (°C), `p` (dbar) | Exact Gibbs route through in-situ temperature. |
| `specvol` | Specific volume (m³/kg) | `sa` (g/kg), `ct` (°C), `p` (dbar) | Exact Gibbs route. |
| `alpha` | Thermal expansion (1/K) | `sa` (g/kg), `ct` (°C), `p` (dbar) | With respect to CT at fixed salinity and pressure. |
| `beta` | Haline contraction (kg/g) | `sa` (g/kg), `ct` (°C), `p` (dbar) | At fixed CT and pressure; `sa > 0`. |
| `sound_speed` | Sound speed (m/s) | `sa` (g/kg), `ct` (°C), `p` (dbar) | Exact Gibbs route. |
| `sigma0` | Surface potential density anomaly (kg/m³) | `sa` (g/kg), `ct` (°C) | Surface density minus 1000 kg/m³. |
| `t_freezing` | In-situ freezing temperature (°C) | `sa` (g/kg), `p` (dbar) | Air-free seawater; chemical-potential root. |
| `ct_freezing` | Conservative freezing temperature (°C) | `sa` (g/kg), `p` (dbar) | Air-free seawater; converts `t_freezing` to CT. |
| `n_squared` | Buoyancy frequency squared, N² (1/s²) | `sa1, sa2` (g/kg), `ct1, ct2` (°C), `p1, p2` (dbar), `grav` (m/s²) | Two bottles; coefficients at the arithmetic midpoint. |
| `n_squared_profile` | Writes N² (1/s²) and midpoint pressures (dbar); returns `()` | `sa` (g/kg), `ct` (°C), `p` (dbar) slices; `grav` (m/s²); output buffers | Applies `n_squared` to each neighbouring pair. |

## Handle errors and choose a float type

Every function returns the non-exhaustive [`Error`](src/error.rs) type on failure:

- `InvalidInput { name, reason }`: a nonfinite input, a negative salinity or sea pressure,
  an unsupported derivative order, or invalid profile lengths or pressure ordering.
  Temperatures and salinity anomalies must be finite. Salinity derivatives in `gibbs`,
  `beta_const_t`, `beta`, the relative chemical potential, the dilution coefficient and
  both N² functions require positive salinity. Other seawater functions accept zero salinity.
- `NoValue { reason }`: a computed result is nonfinite, or a salinity conversion with the
  supplied anomaly would produce a negative result.
- `NoConvergence { reason }`: a Newton root iteration does not meet its stop rule.
  Potential temperature, inverse CT conversions and freezing use root iterations;
  functions that call them pass their errors through.

Derivative order is checked first for Gibbs functions. State checks precede calculation;
the function rustdoc specifies check order, including additional positive-salinity checks.
For N², gravity must be finite and positive, and pressures must increase.
A profile needs equal input lengths of at least two and output lengths one shorter.
On a profile error, earlier pairs can already have been written.
These checks define accepted inputs, not an accuracy guarantee for every accepted state;
see [specs](spec/) and [validation states](PLAN.md).

Select the numeric type with a suffix such as `35.0_f32` or `35.0_f64` on an input;
all numeric arguments of a call use that type. The quick start uses `f64`.
For `no_std`, add `default-features = false` to the dependency entry.
The library allocates nothing and uses `libm` for transcendental math.

## Interpret accuracy and validation

[The validation report](docs/validation-report.json) covers 37 functions and 4134 rows per float type, including 237 expected-error rows and 3897 route-X comparisons per type.
Route O uses Gibbs definitions in mpmath at 60 digits; route S independently checks selected oracle rows with numerical derivatives and secant roots.
Route X uses the unmodified gsw Python package in float64; CT properties use the exact Gibbs route, with central differences for `alpha`, `beta` and N².
Route P tests signs, finite differences, round trips and float-type agreement; the profile function is checked against pair calls and has no fixture rows.
Report `max_error` is measured in `eps × scale` units, with a fixture bound of `k × eps × scale`; scale includes rounding sensitivity, so this is not a uniform relative-error claim.
The implemented method is the Gibbs-function route; the 75-term specific-volume approximation is outside this release.

## C library

The C library `capi/` gives 89 thermodynamic functions to C in f64 and f32 with the bits of the Rust result, also without `std`.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
It is not published; see [docs/c-api.md](docs/c-api.md) for building, linking and calling it.

A pure Go port of every function is in `go/` (package `teos10`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

The WebAssembly module provides all 38 C-library functions through a JavaScript wrapper in f64 and f32.
The wrapper is private and not published; see [docs/wasm.md](docs/wasm.md) for building the module and calling it from Node.

## Python

The package `pyrmathteos10` in `python/` binds the C library with ctypes (standard library only).
The PyPI package is `pyrmathteos10` (`pip install pyrmathteos10`), a platform wheel with the C library inside.
It provides all 38 functions in f64 and f32, replayed bit for bit against the fixtures.
It is not published yet; see [docs/python.md](docs/python.md) for setup and examples.
The Perl binding in `perl/` uses FFI::Platypus over the C library; see [docs/perl.md](docs/perl.md).

- MATLAB/Octave functions in `matlab/` use one MEX gateway; see [docs/matlab.md](docs/matlab.md).
- [Excel XLL](docs/excel-xll.md)
- [Excel add-in](docs/excel.md)

## Citations and licence

The [specs](spec/) and [provenance record](PROVENANCE.md) cite the following sources.
Their recorded `read` state is `none`: no source text was read for the formulas,
and coefficients were written from memory and checked against gsw values.

| Source | Used for | Recorded read state and locator |
|---|---|---|
| IAPWS-08 seawater release | Saline part of the Gibbs function | `read: none`; locator `missing` |
| IAPWS-09 supplementary liquid-water release | Pure-water Gibbs polynomial for oceanographic use | `read: none`; locator `missing` |
| IAPWS-06 ice Ih release | Ice Gibbs function | `read: none`; locator `missing` |
| IOC, SCOR and IAPSO (2010), *The international thermodynamic equation of seawater – 2010* (TEOS-10 manual) | Thermodynamic definitions | `read: none`; locator `missing` |
| gsw Python package 3.6.23 | Route X values only, run unmodified | `read: none`; locator: route X values only; source not read |

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
See [NOTICE](NOTICE) for third-party material used to design and check the crate.
