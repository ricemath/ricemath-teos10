# ricemath-teos10

This crate calculates seawater density (kg/m³), sound speed (m/s), temperature (°C) and salinity (g/kg).
It is for engineers and scientists who use Rust.
It uses the TEOS-10 seawater Gibbs functions and the IAPWS ice Ih equation of state.

- It supports `no_std`.
- It does not allocate memory.
- It has no unsafe code.
- It supports `f32` and `f64`.
- It gives the same bits on every platform, because all transcendental math uses `libm`.

## Install

Run this command in your project:

```sh
cargo add ricemath-teos10
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-teos10 = "0.1"
```

For `no_std`, use `ricemath-teos10 = { version = "0.1", default-features = false }`.

For JavaScript, run `npm install @ricemath/teos10`. See [docs/wasm.md](docs/wasm.md).

## Example

This example calculates density, surface potential temperature and Conservative Temperature.
The inputs are Absolute Salinity, in-situ temperature and sea pressure.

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

The code is the body of a function that returns `Result<(), ricemath_teos10::Error>`.
Use this return type to pass errors on with `?`.

## What you can calculate

- [Calculate seawater density and sound speed from temperature](docs/guide/seawater-density-and-sound-speed.md), with expansion, contraction and compressibility.
- [Convert potential and Conservative Temperature](docs/guide/potential-and-conservative-temperature.md), including potential enthalpy and inverse conversions.
- [Convert Practical, Reference and Absolute Salinity](docs/guide/practical-reference-and-absolute-salinity.md), with a caller-supplied salinity anomaly.
- [Calculate seawater entropy, enthalpy and heat capacity](docs/guide/seawater-entropy-enthalpy-and-heat-capacity.md), including internal energy.
- [Calculate Gibbs derivatives and chemical potentials](docs/guide/seawater-gibbs-derivatives-and-chemical-potentials.md), including the dilution coefficient.
- [Calculate ice density and seawater freezing temperature](docs/guide/ice-density-and-seawater-freezing-temperature.md), for air-free seawater.
- [Calculate buoyancy frequency from a water-column profile](docs/guide/buoyancy-frequency-from-water-column-profile.md), using caller-supplied gravity.

## Functions

The crate root exports all the functions in this table.
Scalar functions return `Result<T, Error>`.
The profile function writes to your buffers and returns `Result<(), Error>`.
`T` is `f32` or `f64` through the sealed `Float` trait.

The input names have these meanings:

- `sa`: Absolute Salinity (g/kg).
- `sr`: Reference Salinity (g/kg).
- `sp`: Practical Salinity (dimensionless).
- `delta_sa`: salinity anomaly (g/kg).
- `t`: in-situ temperature (°C, ITS-90).
- `ct`: Conservative Temperature (°C).
- `pt`: potential temperature (°C), referenced to surface pressure unless the table says otherwise.
- `p` and `p_ref`: sea pressures (dbar). Sea pressure is absolute pressure minus 10.1325 dbar.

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

The WebAssembly module has all 38 C-library functions in this table.

## Errors and number types

On failure, every function returns the non-exhaustive [`Error`](src/error.rs) type.

- `InvalidInput { name, reason }`: an input or an argument is not accepted.
  - An input is not finite. Temperatures and salinity anomalies must be finite.
  - A salinity or a sea pressure is negative.
  - A derivative order is not supported.
  - The profile lengths or the pressure order are not valid.
- `NoValue { reason }`: a result is not finite.
  A salinity conversion also returns this error if your anomaly gives a negative result.
- `NoConvergence { reason }`: a Newton root iteration does not meet its stop rule.
  Potential temperature, inverse CT conversions and freezing use root iterations.
  Functions that call them pass their errors on.

These functions require positive salinity:

- the salinity derivatives in `gibbs`
- `beta_const_t` and `beta`
- the relative chemical potential and the dilution coefficient
- both N² functions

Other seawater functions accept zero salinity.

Gibbs functions check the derivative order first.
All state checks occur before the calculation.
The rustdoc of each function gives the check order, with the positive-salinity checks.

For N², gravity must be finite and positive, and pressures must increase.
A profile needs input slices of equal length, with at least two values.
Each output buffer must be one value shorter than the inputs.
After a profile error, the buffers can already hold results for earlier pairs.

These checks define the accepted inputs.
They do not guarantee accuracy for every accepted state.
See the [specs](spec/) and the [validation states](PLAN.md).

To select the number type, add a suffix to an input, such as `35.0_f32` or `35.0_f64`.
All numeric arguments of one call have the same type.
The example uses `f64`.

The C library gives results with the same bits as Rust, also without `std`.
It uses `unsafe` only at the C boundary.

## Accuracy and validation

The [validation report](docs/validation-report.json) covers 37 functions.
It has 4134 rows for each float type.
These include 237 expected-error rows and 3897 route-X comparisons for each type.

- Route O uses the Gibbs definitions in mpmath at 60 digits.
- Route S checks selected route O rows with numerical derivatives and secant roots.
- Route X uses the unmodified `gsw` Python package in float64.
  For CT properties it uses the exact Gibbs route.
  For `alpha`, `beta` and N² it uses central differences.
- Route P tests signs, finite differences, round trips and agreement between float types.

The profile function has no fixture rows.
Tests compare it with calls for each pair.

The report gives `max_error` in units of `eps × scale`.
The fixture bound is `k × eps × scale`.
The scale includes rounding sensitivity, so these values are not a uniform relative error.

The crate uses the Gibbs-function method.
It does not include the 75-term specific-volume approximation.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python, in the package `pyrmathteos10`.
The PyPI package is `pyrmathteos10` (`pip install pyrmathteos10`), a platform wheel with the C library inside.
It provides all 38 functions in f64 and f32, replayed bit for bit against the fixtures.
Status: complete, not yet published.
See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the C library for C, with 89 thermodynamic functions in `f64` and `f32`.
Status: complete, not yet published.
See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for WebAssembly and JavaScript.
Status: complete, not yet published.
Install from npm:

```sh
npm install @ricemath/teos10
```

See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go, in the package `teos10`.
Status: complete, not yet published.

```sh
go get ricemath.com/teos10@latest
```

See https://pkg.go.dev/ricemath.com/teos10 and [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl, with FFI::Platypus.
Status: complete, not yet published.
See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the C library for Excel as an Office add-in.
Status: complete, not yet published.
See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel as an XLL add-in.
Status: complete, not yet published.
See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave.
Status: partial.
See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specs](spec/) and the [provenance record](PROVENANCE.md) cite these sources.
The recorded `read` state of each source is `none`.
No source text was read for the formulas.
The coefficients were written from memory and then checked against `gsw` values.

| Source | Used for | Recorded read state and locator |
|---|---|---|
| IAPWS-08 seawater release | Saline part of the Gibbs function | `read: none`; locator `missing` |
| IAPWS-09 supplementary liquid-water release | Pure-water Gibbs polynomial for oceanographic use | `read: none`; locator `missing` |
| IAPWS-06 ice Ih release | Ice Gibbs function | `read: none`; locator `missing` |
| IOC, SCOR and IAPSO (2010), *The international thermodynamic equation of seawater – 2010* (TEOS-10 manual) | Thermodynamic definitions | `read: none`; locator `missing` |
| gsw Python package 3.6.23 | Route X values only, run unmodified | `read: none`; locator: route X values only; source not read |

Licence: **MIT OR Apache-2.0**, as [Cargo.toml](Cargo.toml) declares.
See [NOTICE](NOTICE) for the third-party material that helped to design and check the crate.
