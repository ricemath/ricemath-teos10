# ricemath-teos10

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-teos10/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-teos10/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-teos10/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-teos10/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

ricemath-teos10 is a library for people who work with seawater. It turns a few measurements into useful numbers. You give it the salt content, the temperature and the depth of the water. It tells you, for example, how heavy the water is, how fast sound travels in it and at what temperature it freezes. Ocean scientists, ship designers and sonar engineers need these numbers. The numbers follow TEOS-10, the international standard for seawater. Example: you measure water at a depth of 1000 m with a salinity of 35 g/kg and a temperature of 10 degrees C. The library tells you that one cubic metre of it weighs about 1031 kg.

- It supports `no_std`.
- It does not allocate memory.
- Its default build has no unsafe code.
- It supports `f32` and `f64`.
- It gives the same bits on every platform, because all transcendental math (functions such as `exp` and `ln`) uses `libm`.
The [bibliography](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/bibliography.md) names the source of each function; see also [the register](https://github.com/ricemath/ricemath-teos10/blob/main/docs/bibliography/README.md).

## Install

Run this command in your project:

```sh
cargo add ricemath-teos10
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-teos10 = "0.1"
```

See [worked examples](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/examples.md) for common seawater calculations.

For `no_std`, use `ricemath-teos10 = { version = "0.1", default-features = false }`.


For SIMD batch functions, enable the optional `simd` feature:

```toml
ricemath-teos10 = { version = "0.1", features = ["simd"] }
```

This feature enables vector kernels for `batch::sr_from_sp_batch`, `batch::sp_from_sr_batch`, and
`batch::sa_from_sp_batch` on supported processors. Each result has the same bits as the scalar function.
AVX2 needs x86-64, processor support, and `std`. NEON needs ARM64. The AVX2 kernels are faster than the scalar loop on the measured machine; NEON speed was not measured.
Other builds use the scalar kernel. The feature is off by default.
Its vector kernels use unsafe intrinsics inside the library.
See [measured batch timings](https://github.com/ricemath/ricemath-teos10/blob/main/docs/benchmarks.md) for results and commands.

- **Versions:** The crate needs Rust 1.85 or newer (edition 2024). The newest release is 0.1.2.
- **Platforms:** It runs on every platform that Rust supports, with or without the standard library.
- **Import:** Put this line at the top of your file, and name the functions that you use:

```rust
use ricemath_teos10::{rho_t, sound_speed_t};
```

The same library is also available in other languages. See the Languages line at the top of this page.

- Python: run `pip install pyrmathteos10`.
- JavaScript and TypeScript: run `npm install @ricemath/teos10`. See [docs/wasm.md](https://github.com/ricemath/ricemath-teos10/blob/main/docs/wasm.md).
- Go: run `go get ricemath.com/teos10@v0.1.2`. To build it from a checkout of the repository instead, see [docs/go.md](https://github.com/ricemath/ricemath-teos10/blob/main/docs/go.md).
- Perl: install with `cpanm Math::RiceMath::Teos10`. See [docs/perl.md](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md).
- Ada: install with `alr with ricemath_teos10`. If the registry does not have this version, use `alr with ricemath_teos10 --use=<path of the copy>/ada` from a copy of the repository. See [docs/ada.md](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md).
- C, MATLAB and Octave, and Excel: they are in the repository. Build them from a checkout. See [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md), [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) and [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md).

## Quick start

This program gets a result. It calculates density, surface potential temperature and Conservative Temperature.
The inputs are Absolute Salinity, in-situ temperature and sea pressure.

```rust
use ricemath_teos10::{ct_from_t, pt0_from_t, rho_t};
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // In-situ temperature, degrees C (ITS-90)
let p = 1000.0; // Sea pressure, dbar
let density = rho_t(sa, t, p)?; // kg/m^3
// Potential temperature at 0 dbar, degrees C
let pt = pt0_from_t(sa, t, p)?;
let ct = ct_from_t(sa, t, p)?; // Conservative Temperature, degrees C
println!("{density:.4} {pt:.4} {ct:.4}");
Ok(())
```

Printed result:

```text
1031.3056 9.8794 9.8723
```

The code is the body of a function that returns `Result<(), ricemath_teos10::Error>`.
Use this return type to pass errors on with `?`.

This program shows an error. A negative salinity is not allowed, so the function returns an `Error`. The program prints it and then passes it on.

```rust
use ricemath_teos10::rho_t;
// Absolute Salinity, g/kg: a negative value is not allowed
let sa = -1.0_f64;
let result = rho_t(sa, 10.0, 1000.0);
match &result {
    Ok(density) => println!("{density:.4}"),
    Err(error) => println!("{error}"),
}
result.map(|_density| ())
```

Printed result:

```text
invalid input sa: must be finite and at least 0
```

## Functions

The crate root exports all the functions in this table. Each name links to its section below.
Scalar functions return `Result<T, Error>`.
The profile function writes to your buffers and returns `Result<(), Error>`.
`T` is `f32` or `f64` through the sealed `Float` trait.
Each example is the body of a function that returns `Result<(), ricemath_teos10::Error>`. It uses `f64`; `f32` works the same way.

**Number types.** Each function `name` takes `f64`. Its generic `T` also lets the same name take `f32` and compute in `f32`; there is no separate `name_f32` function. `name_u` takes measured numbers, a value with its standard deviation, and returns an uncertain result. `name_ratio` takes integers (`i32`, `u32`, `i64`, `u64`) and exact ratios (a `Fraction` or a pair of `i64`), and rounds its one result to `f64` one time. That result is exact only when the true value is a number that `f64` holds. A 64-bit integer that `f64` cannot hold is an error, not a rounded value. The file `docs/number-forms.tsv` has the list of which number types each function takes.

Examples, with their output:

- `f64`: `rho_t(35.0_f64, 10.0, 1000.0)` gives `Ok(1031.305621388466)`.
- `f32`: `rho_t(35.0_f32, 10.0_f32, 1000.0_f32)` gives `Ok(1031.3053)`.
- ratio: `rho_t_ratio(35_i32, 10_i32, 1000_i32)` gives `Ok(1031.305621388466)`.
- measured: `rho_t_u(Measured::new(35.0_f64, 0.1), Measured::exact(10.0), Measured::exact(1000.0))` gives `Ok(Uncertain { value: 1031.305621388466, std_dev: 0.07703464790692385, warning: None })`.


- [Calculate seawater density and sound speed from temperature](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/seawater-density-and-sound-speed.md), with expansion, contraction and compressibility.
- [Convert potential and Conservative Temperature](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/potential-and-conservative-temperature.md), including potential enthalpy and inverse conversions.
- [Convert Practical, Reference and Absolute Salinity](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/practical-reference-and-absolute-salinity.md), with a caller-supplied salinity anomaly.
- [Calculate seawater entropy, enthalpy and heat capacity](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/seawater-entropy-enthalpy-and-heat-capacity.md), including internal energy.
- [Calculate Gibbs derivatives and chemical potentials](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/seawater-gibbs-derivatives-and-chemical-potentials.md), including the dilution coefficient.
- [Calculate ice density and seawater freezing temperature](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/ice-density-and-seawater-freezing-temperature.md), for air-free seawater.
- [Calculate buoyancy frequency from a water-column profile](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/buoyancy-frequency-from-water-column-profile.md), using caller-supplied gravity.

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

- [`gibbs`](#gibbs): returns Gibbs energy derivative, J/kg / ((g/kg)^ns K^nt Pa^np); inputs `ns, nt, np` (orders); `sa` (g/kg), `t` (°C), `p` (dbar). Total order at most 2; zero orders give Gibbs energy.
- [`gibbs_u`](#gibbs_u): returns the `gibbs` value with its standard deviation; inputs `ns, nt, np` and `sa, t, p` as measured numbers.
- [`gibbs_propagate`](#gibbs_propagate): returns the `gibbs_u` result and the gradient; inputs `ns, nt, np`, arrays of values and standard deviations, and an optional correlation matrix.
- [`pt_from_t`](#pt_from_t): returns Potential temperature (°C); inputs `sa` (g/kg), `t` (°C), `p, p_ref` (dbar). Entropy-equation root at the requested reference pressure.
- [`pt0_from_t`](#pt0_from_t): returns Surface potential temperature (°C); inputs `sa` (g/kg), `t` (°C), `p` (dbar). Reference pressure is 0 dbar.
- [`rho_t`](#rho_t): returns Density (kg/m³); inputs `sa` (g/kg), `t` (°C), `p` (dbar). Reciprocal Gibbs pressure derivative.
- [`specvol_t`](#specvol_t): returns Specific volume (m³/kg); inputs `sa` (g/kg), `t` (°C), `p` (dbar). Gibbs pressure derivative.
- [`alpha_wrt_t`](#alpha_wrt_t): returns Thermal expansion (1/K); inputs `sa` (g/kg), `t` (°C), `p` (dbar). With respect to in-situ temperature at fixed salinity and pressure.
- [`beta_const_t`](#beta_const_t): returns Haline contraction (kg/g); inputs `sa` (g/kg), `t` (°C), `p` (dbar). At fixed in-situ temperature and pressure; `sa > 0`.
- [`kappa_t`](#kappa_t): returns Isentropic compressibility (1/Pa); inputs `sa` (g/kg), `t` (°C), `p` (dbar). Holds entropy and salinity fixed.
- [`kappa_const_t`](#kappa_const_t): returns Isothermal compressibility (1/Pa); inputs `sa` (g/kg), `t` (°C), `p` (dbar). Holds temperature and salinity fixed.
- [`sound_speed_t`](#sound_speed_t): returns Sound speed (m/s); inputs `sa` (g/kg), `t` (°C), `p` (dbar). From Gibbs derivatives.
- [`entropy_t`](#entropy_t): returns Specific entropy (J/(kg K)); inputs `sa` (g/kg), `t` (°C), `p` (dbar). Negative Gibbs temperature derivative.
- [`enthalpy_t`](#enthalpy_t): returns Specific enthalpy (J/kg); inputs `sa` (g/kg), `t` (°C), `p` (dbar). Uses absolute temperature.
- [`internal_energy_t`](#internal_energy_t): returns Specific internal energy (J/kg); inputs `sa` (g/kg), `t` (°C), `p` (dbar). Subtracts absolute-pressure work from enthalpy.
- [`cp_t`](#cp_t): returns Isobaric heat capacity (J/(kg K)); inputs `sa` (g/kg), `t` (°C), `p` (dbar). At fixed salinity and pressure.
- [`pot_enthalpy_from_pt`](#pot_enthalpy_from_pt): returns Potential enthalpy (J/kg); inputs `sa` (g/kg), `pt` (°C). Enthalpy at 0 dbar.
- [`ct_from_pt`](#ct_from_pt): returns Conservative Temperature (°C); inputs `sa` (g/kg), `pt` (°C). Potential enthalpy divided by the TEOS-10 reference heat capacity.
- [`pt_from_ct`](#pt_from_ct): returns Surface potential temperature (°C); inputs `sa` (g/kg), `ct` (°C). Newton inversion of `ct_from_pt`.
- [`ct_from_t`](#ct_from_t): returns Conservative Temperature (°C); inputs `sa` (g/kg), `t` (°C), `p` (dbar). Converts through surface potential temperature.
- [`t_from_ct`](#t_from_ct): returns In-situ temperature (°C); inputs `sa` (g/kg), `ct` (°C), `p` (dbar). Converts back at the requested sea pressure.
- [`sr_from_sp`](#sr_from_sp): returns Reference Salinity (g/kg); inputs `sp` (dimensionless). TEOS-10 reference composition scaling.
- [`sp_from_sr`](#sp_from_sr): returns Practical Salinity (dimensionless); inputs `sr` (g/kg). Inverse Reference Salinity scaling.
- [`sa_from_sp`](#sa_from_sp): returns Absolute Salinity (g/kg); inputs `sp` (dimensionless), `delta_sa` (g/kg). Caller supplies the anomaly; no atlas.
- [`sp_from_sa`](#sp_from_sa): returns Practical Salinity (dimensionless); inputs `sa, delta_sa` (g/kg). Removes the supplied anomaly.
- [`chem_potential_water_t`](#chem_potential_water_t): returns Water chemical potential (J/g); inputs `sa` (g/kg), `t` (°C), `p` (dbar). Supports pure water at `sa = 0`.
- [`chem_potential_relative_t`](#chem_potential_relative_t): returns Relative chemical potential (J/g); inputs `sa` (g/kg), `t` (°C), `p` (dbar). Gibbs salinity derivative; `sa > 0`.
- [`dilution_coefficient_t`](#dilution_coefficient_t): returns Dilution coefficient (J/g); inputs `sa` (g/kg), `t` (°C), `p` (dbar). Salinity times the second salinity derivative; `sa > 0`.
- [`gibbs_ice`](#gibbs_ice): returns Ice Ih Gibbs derivative, J/kg / (K^nt Pa^np); inputs `nt, np` (orders); `t` (°C), `p` (dbar). IAPWS-06; total order at most 2.
- [`rho_ice`](#rho_ice): returns Ice Ih density (kg/m³); inputs `t` (°C), `p` (dbar). Reciprocal ice Gibbs pressure derivative.
- [`rho`](#rho): returns Density (kg/m³); inputs `sa` (g/kg), `ct` (°C), `p` (dbar). Exact Gibbs route through in-situ temperature.
- [`specvol`](#specvol): returns Specific volume (m³/kg); inputs `sa` (g/kg), `ct` (°C), `p` (dbar). Exact Gibbs route.
- [`alpha`](#alpha): returns Thermal expansion (1/K); inputs `sa` (g/kg), `ct` (°C), `p` (dbar). With respect to CT at fixed salinity and pressure.
- [`beta`](#beta): returns Haline contraction (kg/g); inputs `sa` (g/kg), `ct` (°C), `p` (dbar). At fixed CT and pressure; `sa > 0`.
- [`sound_speed`](#sound_speed): returns Sound speed (m/s); inputs `sa` (g/kg), `ct` (°C), `p` (dbar). Exact Gibbs route.
- [`sigma0`](#sigma0): returns Surface potential density anomaly (kg/m³); inputs `sa` (g/kg), `ct` (°C). Surface density minus 1000 kg/m³.
- [`t_freezing`](#t_freezing): returns In-situ freezing temperature (°C); inputs `sa` (g/kg), `p` (dbar). Air-free seawater; chemical-potential root.
- [`ct_freezing`](#ct_freezing): returns Conservative freezing temperature (°C); inputs `sa` (g/kg), `p` (dbar). Air-free seawater; converts `t_freezing` to CT.
- [`t_freezing_air`](#t_freezing_air): returns In-situ freezing temperature (°C); inputs `sa` (g/kg), `p` (dbar), `saturation_fraction` (0 to 1). Air-saturated seawater; straight-line air lowering.
- [`ct_freezing_air`](#ct_freezing_air): returns Conservative freezing temperature (°C); inputs `sa` (g/kg), `p` (dbar), `saturation_fraction` (0 to 1). Air-saturated seawater; converts `t_freezing_air` to CT.
- [`n_squared`](#n_squared): returns Buoyancy frequency squared, N² (1/s²); inputs `sa1, sa2` (g/kg), `ct1, ct2` (°C), `p1, p2` (dbar), `grav` (m/s²). Two bottles; coefficients at the arithmetic midpoint.
- [`n_squared_profile`](#n_squared_profile): returns Writes N² (1/s²) and midpoint pressures (dbar); returns `()`; inputs `sa` (g/kg), `ct` (°C), `p` (dbar) slices; `grav` (m/s²); output buffers. Applies `n_squared` to each neighbouring pair.
- [`ExactNumber`](#ExactNumber): returns the exact or `f64` value of an input number; inputs `i32`, `u32`, `i64`, `u64`, `Fraction`, or an `(i64, i64)` pair. Refuses an integer that `f64` cannot hold.
- [`Fraction`](#Fraction): returns an exact ratio of two `i128` integers; inputs numerator and denominator. Checked arithmetic, no rounding until `f64`.

The WebAssembly module has all 38 C-library functions in this table.

### `gibbs`

- **In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.
- **Call:**

```text
pub fn gibbs<T: Float>(ns: u32, nt: u32, np: u32, sa: T, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ns` | `u32` | none (order) | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2. |
| `nt` | `u32` | none (order) | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2. |
| `np` | `u32` | none (order) | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2. |
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. The Gibbs energy in J/kg, or the chosen rate of change.
- **Errors:**

- `InvalidInput`: `ns + nt + np` is more than 2. Correct the input.
- `InvalidInput`: an input is not a finite number. Correct the input.
- `InvalidInput`: `sa` or `p` is below 0. Correct the input.
- `InvalidInput`: `sa` is 0 and `ns` is 1 or more. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

The `Error` type is a non-exhaustive enum. It has these variants and fields:

- `InvalidInput { name, reason }`: `name` is the input and `reason` tells why it is not accepted.
- `NoValue { reason }`: `reason` tells why the result is not finite.
- `NoConvergence { reason }`: `reason` tells which root iteration did not meet its stop rule.

- **Example:**

```rust
use ricemath_teos10::gibbs;
let ns = 0; // salinity derivative order
let nt = 0; // temperature derivative order
let np = 0; // pressure derivative order
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let result = gibbs(ns, nt, np, sa, t, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
8985.1946
```

- **Method:** It sums the terms of the TEOS-10 Gibbs polynomial and takes the requested derivative.

### `gibbs_u`

- **In plain words:** Gives the Gibbs energy of seawater for inputs that come with a spread, and gives the spread of the result. Use it when each input is a measured number.
- **Call:**

```text
pub fn gibbs_u<T: Float>(ns: u32, nt: u32, np: u32, sa: Measured<T>, t: Measured<T>, p: Measured<T>) -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ns` | `u32` | none (order) | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; at most 1 here. |
| `nt` | `u32` | none (order) | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; at most 1 here. |
| `np` | `u32` | none (order) | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; at most 1 here. |
| `sa` | `Measured<T>` | g/kg | Absolute Salinity and its standard deviation. | Value 0 or more; standard deviation 0 or more. |
| `t` | `Measured<T>` | °C | in-situ temperature and its standard deviation (a difference). | Any finite value. |
| `p` | `Measured<T>` | dbar | sea pressure and its standard deviation. | Value 0 or more. |

- **Result:** `Uncertain<T>`. The value of `gibbs`, its standard deviation and a near_limit warning when a value is within 2 standard deviations of the edge of its range.
- **Errors:**

- `BadStdDev`: a standard deviation is negative, infinite or not a number. Correct the input.
- `Plain`: `gibbs` gives an error for the values. Correct the input.
- `Unavailable`: the slope has no finite value, for example at `sa` 0 when `sa` is uncertain. Use an exact `sa`.

- **Example:**

```rust
use ricemath_teos10::uncertain::Measured;
use ricemath_teos10::{gibbs, gibbs_u};
let sa = Measured::new(35.0_f64, 0.1).unwrap(); // Absolute Salinity, g/kg
let t = Measured::exact(10.0); // in-situ temperature, degrees C (ITS-90)
let p = Measured::exact(1000.0); // sea pressure, dbar
let result = gibbs_u(0, 0, 0, sa, t, p).unwrap();
let plain = gibbs(0, 0, 0, 35.0_f64, 10.0, 1000.0)?;
assert_eq!(plain.to_bits(), result.value.to_bits());
println!("{:.4} {:.4}", result.value, result.std_dev);
Ok(())
```

Printed result:

```text
8985.1946 6.0364
```

- **Method:** It adds the exact partial rates of change of the Gibbs polynomial, each times its standard deviation.

### `gibbs_propagate`

- **In plain words:** Gives the Gibbs energy of seawater, the spread of the result and the full gradient, from arrays of values and standard deviations.
- **Call:**

```text
pub fn gibbs_propagate<T: Float>(ns: u32, nt: u32, np: u32, value: [T; 3], std_dev: [T; 3], correlation: Option<&[[T; 3]; 3]>) -> Result<Propagated<T, 3>, UncertainError>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ns` | `u32` | none (order) | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; at most 1 here. |
| `nt` | `u32` | none (order) | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; at most 1 here. |
| `np` | `u32` | none (order) | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; at most 1 here. |
| `value` | `[T; 3]` | g/kg, °C, dbar | the values of `sa`, `t` and `p`. | As for `gibbs`. |
| `std_dev` | `[T; 3]` | g/kg, °C, dbar | the standard deviations of `sa`, `t` and `p`. | 0 or more. |
| `correlation` | `Option<&[[T; 3]; 3]>` | none | the correlation matrix, or `None` for the identity. | Symmetric, diagonal 1, positive semidefinite. |

- **Result:** `Propagated<T, 3>`. The `gibbs_u` result and the three partial rates of change.
- **Errors:**

- `BadStdDev`: a standard deviation is negative, infinite or not a number. Correct the input.
- `BadCorrelation`: the matrix is not valid. Correct the matrix.
- `Plain`: `gibbs` gives an error for the values. Correct the input.
- `Unavailable`: the slope has no finite value. Use an exact `sa`.

- **Example:**

```rust
use ricemath_teos10::{gibbs, gibbs_propagate};
let r = gibbs_propagate(0, 0, 0, [35.0_f64, 10.0, 1000.0], [0.1, 0.0, 0.0], None).unwrap();
let plain = gibbs(0, 0, 0, 35.0_f64, 10.0, 1000.0)?;
assert_eq!(plain.to_bits(), r.output.value.to_bits());
println!("{:.4} {:.4}", r.output.std_dev, r.gradient[0]);
Ok(())
```

Printed result:

```text
6.0364 60.3635
```

- **Method:** It sums g[i] g[j] u[i] u[j] r[i][j] over the inputs and takes the square root.

### `pt_from_t`

- **In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.
- **Call:**

```text
pub fn pt_from_t<T: Float>(sa: T, t: T, p: T, p_ref: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |
| `p_ref` | `T` | dbar | reference sea pressure in dbar. | Any finite number, 0 or more. |

- **Result:** `T`. Potential temperature in degrees C.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `InvalidInput`: `p_ref` is below 0. Correct the input.
- `NoConvergence`: the internal search for a temperature does not settle. Use inputs nearer to normal seawater values.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::pt_from_t;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let p_ref = 0.0; // reference sea pressure, dbar
let result = pt_from_t(sa, t, p, p_ref)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
9.8794
```

- **Method:** It keeps entropy constant and finds the temperature with a Newton search.

### `pt0_from_t`

- **In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.
- **Call:**

```text
pub fn pt0_from_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Potential temperature at sea pressure 0, in degrees C.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoConvergence`: the internal search for a temperature does not settle. Use inputs nearer to normal seawater values.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::pt0_from_t;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let result = pt0_from_t(sa, t, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
9.8794
```

- **Method:** It calls `pt_from_t` with a reference pressure of 0.

### `pot_enthalpy_from_pt`

- **In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.
- **Call:**

```text
pub fn pot_enthalpy_from_pt<T: Float>(sa: T, pt: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `pt` | `T` | °C | potential temperature in degrees C. | Any finite number. |

- **Result:** `T`. Potential enthalpy in J/kg.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::pot_enthalpy_from_pt;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let pt = 10.0; // potential temperature, degrees C
let result = pot_enthalpy_from_pt(sa, pt)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
39890.1567
```

- **Method:** It evaluates the Gibbs function and its temperature derivative at pressure 0.

### `ct_from_pt`

- **In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.
- **Call:**

```text
pub fn ct_from_pt<T: Float>(sa: T, pt: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `pt` | `T` | °C | potential temperature in degrees C. | Any finite number. |

- **Result:** `T`. Conservative Temperature in degrees C.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::ct_from_pt;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let pt = 10.0; // potential temperature, degrees C
let result = ct_from_pt(sa, pt)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
9.9929
```

- **Method:** It divides the potential enthalpy by a fixed heat capacity.

### `pt_from_ct`

- **In plain words:** Changes Conservative Temperature into potential temperature.
- **Call:**

```text
pub fn pt_from_ct<T: Float>(sa: T, ct: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `T` | °C | Conservative Temperature in degrees C. | Any finite number. |

- **Result:** `T`. Potential temperature in degrees C.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `NoConvergence`: the internal search for a temperature does not settle. Use inputs nearer to normal seawater values.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::pt_from_ct;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let ct = 9.5; // Conservative Temperature, degrees C
let result = pt_from_ct(sa, ct)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
9.5070
```

- **Method:** It solves the `ct_from_pt` relation for the potential temperature with a Newton search.

### `ct_from_t`

- **In plain words:** Changes the temperature that you measure into Conservative Temperature.
- **Call:**

```text
pub fn ct_from_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Conservative Temperature in degrees C.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoConvergence`: the internal search for a temperature does not settle. Use inputs nearer to normal seawater values.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::ct_from_t;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let result = ct_from_t(sa, t, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
9.8723
```

- **Method:** It finds the potential temperature first, then converts it.

### `t_from_ct`

- **In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.
- **Call:**

```text
pub fn t_from_ct<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `T` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. In-situ temperature in degrees C.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoConvergence`: the internal search for a temperature does not settle. Use inputs nearer to normal seawater values.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::t_from_ct;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let ct = 9.5; // Conservative Temperature, degrees C
let p = 1000.0; // sea pressure, dbar
let result = t_from_ct(sa, ct, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
9.6250
```

- **Method:** It finds the potential temperature first, then moves it to the pressure `p` with a Newton search.

### `rho_t`

- **In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.
- **Call:**

```text
pub fn rho_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Density in kg/m^3.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::rho_t;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let result = rho_t(sa, t, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
1031.3056
```

- **Method:** It takes 1 divided by the first pressure derivative of the Gibbs function.

### `specvol_t`

- **In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.
- **Call:**

```text
pub fn specvol_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Specific volume in m^3/kg.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::specvol_t;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let result = specvol_t(sa, t, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
0.0010
```

- **Method:** It takes the first pressure derivative of the Gibbs function.

### `alpha_wrt_t`

- **In plain words:** Tells you how much the water expands when it gets warmer.
- **Call:**

```text
pub fn alpha_wrt_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Thermal expansion coefficient in 1/K.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::alpha_wrt_t;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let result = alpha_wrt_t(sa, t, p)?;
println!("{result:.6e}");
Ok(())
```

Printed result:

```text
1.837735e-4
```

- **Method:** It divides a mixed temperature and pressure derivative of the Gibbs function by the specific volume.

### `beta_const_t`

- **In plain words:** Tells you how much the water shrinks when you add salt.
- **Call:**

```text
pub fn beta_const_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Haline contraction coefficient in kg/g.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::beta_const_t;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let result = beta_const_t(sa, t, p)?;
println!("{result:.6e}");
Ok(())
```

Printed result:

```text
7.469624e-4
```

- **Method:** It divides a mixed salinity and pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### `kappa_t`

- **In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.
- **Call:**

```text
pub fn kappa_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Isentropic compressibility in 1/Pa.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::kappa_t;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let result = kappa_t(sa, t, p)?;
println!("{result:.6e}");
Ok(())
```

Printed result:

```text
4.275623e-10
```

- **Method:** It combines three second derivatives of the Gibbs function.

### `kappa_const_t`

- **In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.
- **Call:**

```text
pub fn kappa_const_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Isothermal compressibility in 1/Pa.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::kappa_const_t;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let result = kappa_const_t(sa, t, p)?;
println!("{result:.6e}");
Ok(())
```

Printed result:

```text
4.299012e-10
```

- **Method:** It divides the second pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### `sound_speed_t`

- **In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.
- **Call:**

```text
pub fn sound_speed_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Sound speed in m/s.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::sound_speed_t;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let result = sound_speed_t(sa, t, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
1505.9363
```

- **Method:** It combines the specific volume with three second derivatives of the Gibbs function.

### `entropy_t`

- **In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.
- **Call:**

```text
pub fn entropy_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Specific entropy in J/(kg K).
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::entropy_t;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let result = entropy_t(sa, t, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
141.7657
```

- **Method:** It takes the negative temperature derivative of the Gibbs function.

### `enthalpy_t`

- **In plain words:** Tells you the heat content of the water at its pressure.
- **Call:**

```text
pub fn enthalpy_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Specific enthalpy in J/kg.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::enthalpy_t;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let result = enthalpy_t(sa, t, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
49126.1661
```

- **Method:** It subtracts the absolute temperature times the temperature derivative from the Gibbs function.

### `internal_energy_t`

- **In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.
- **Call:**

```text
pub fn internal_energy_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Specific internal energy in J/kg.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::internal_energy_t;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let result = internal_energy_t(sa, t, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
39331.4701
```

- **Method:** It subtracts the pressure term from the specific enthalpy.

### `cp_t`

- **In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.
- **Call:**

```text
pub fn cp_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Isobaric heat capacity in J/(kg K).
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::cp_t;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let result = cp_t(sa, t, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
3964.4350
```

- **Method:** It multiplies the second temperature derivative of the Gibbs function by the absolute temperature, with a minus sign.

### `rho`

- **In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.
- **Call:**

```text
pub fn rho<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `T` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Density in kg/m^3.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoConvergence`: the internal search for a temperature does not settle. Use inputs nearer to normal seawater values.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::rho;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let ct = 9.5; // Conservative Temperature, degrees C
let p = 1000.0; // sea pressure, dbar
let result = rho(sa, ct, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
1031.3760
```

- **Method:** It converts to in-situ temperature, then takes 1 divided by the first pressure derivative of the Gibbs function.

### `specvol`

- **In plain words:** Tells you how many cubic metres one kilogram of seawater fills.
- **Call:**

```text
pub fn specvol<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `T` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Specific volume in m^3/kg.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoConvergence`: the internal search for a temperature does not settle. Use inputs nearer to normal seawater values.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::specvol;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let ct = 9.5; // Conservative Temperature, degrees C
let p = 1000.0; // sea pressure, dbar
let result = specvol(sa, ct, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
0.0010
```

- **Method:** It converts to in-situ temperature, then takes the first pressure derivative of the Gibbs function.

### `alpha`

- **In plain words:** Tells you how much the water expands when its Conservative Temperature rises.
- **Call:**

```text
pub fn alpha<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `T` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Thermal expansion coefficient in 1/K.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoConvergence`: the internal search for a temperature does not settle. Use inputs nearer to normal seawater values.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::alpha;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let ct = 9.5; // Conservative Temperature, degrees C
let p = 1000.0; // sea pressure, dbar
let result = alpha(sa, ct, p)?;
println!("{result:.6e}");
Ok(())
```

Printed result:

```text
1.816499e-4
```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `beta`

- **In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.
- **Call:**

```text
pub fn beta<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
| `ct` | `T` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Haline contraction coefficient in kg/g.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is 0 or below. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoConvergence`: the internal search for a temperature does not settle. Use inputs nearer to normal seawater values.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::beta;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let ct = 9.5; // Conservative Temperature, degrees C
let p = 1000.0; // sea pressure, dbar
let result = beta(sa, ct, p)?;
println!("{result:.6e}");
Ok(())
```

Printed result:

```text
7.441798e-4
```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `sound_speed`

- **In plain words:** Tells you how fast sound travels in the water.
- **Call:**

```text
pub fn sound_speed<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `T` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Sound speed in m/s.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoConvergence`: the internal search for a temperature does not settle. Use inputs nearer to normal seawater values.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::sound_speed;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let ct = 9.5; // Conservative Temperature, degrees C
let p = 1000.0; // sea pressure, dbar
let result = sound_speed(sa, ct, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
1504.5769
```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `sigma0`

- **In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.
- **Call:**

```text
pub fn sigma0<T: Float>(sa: T, ct: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `T` | °C | Conservative Temperature in degrees C. | Any finite number. |

- **Result:** `T`. Potential density anomaly in kg/m^3.
- **Errors:**

- `InvalidInput`: an input is not a finite number. Correct the input.
- `InvalidInput`: `sa` is below 0. Correct the input.
- `NoConvergence`: the internal search for a temperature does not settle. Use inputs nearer to normal seawater values.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::sigma0;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let ct = 9.5; // Conservative Temperature, degrees C
let result = sigma0(sa, ct)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
26.9087
```

- **Method:** It calls `rho` at pressure 0 and subtracts 1000.

### `sr_from_sp`

- **In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.
- **Call:**

```text
pub fn sr_from_sp<T: Float>(sp: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sp` | `T` | none | Practical Salinity. It has no unit. | Any finite number, 0 or more. |

- **Result:** `T`. Reference Salinity in g/kg.
- **Errors:**

- `InvalidInput`: `sp` is not a finite number or is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::sr_from_sp;
let sp = 35.0_f64; // Practical Salinity
let result = sr_from_sp(sp)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
35.1650
```

- **Method:** It multiplies Practical Salinity by a fixed factor.

### `sp_from_sr`

- **In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.
- **Call:**

```text
pub fn sp_from_sr<T: Float>(sr: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sr` | `T` | g/kg | Reference Salinity in g/kg. | Any finite number, 0 or more. |

- **Result:** `T`. Practical Salinity, with no unit.
- **Errors:**

- `InvalidInput`: `sr` is not a finite number or is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::sp_from_sr;
let sr = 35.16504_f64; // Reference Salinity, g/kg
let result = sp_from_sr(sr)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
35.0000
```

- **Method:** It divides Reference Salinity by a fixed factor.

### `sa_from_sp`

- **In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.
- **Call:**

```text
pub fn sa_from_sp<T: Float>(sp: T, delta_sa: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sp` | `T` | none | Practical Salinity. It has no unit. | Any finite number, 0 or more. |
| `delta_sa` | `T` | g/kg | the Absolute Salinity Anomaly in g/kg. You supply it. | Any finite number. |

- **Result:** `T`. Absolute Salinity in g/kg.
- **Errors:**

- `InvalidInput`: `sp` is not a finite number or is below 0. Correct the input.
- `InvalidInput`: `delta_sa` is not a finite number. Correct the input.
- `InvalidInput`: the result is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::sa_from_sp;
let sp = 35.0_f64; // Practical Salinity
let delta_sa = 0.02; // Absolute Salinity Anomaly, g/kg
let result = sa_from_sp(sp, delta_sa)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
35.1850
```

- **Method:** It multiplies Practical Salinity by a fixed factor and adds the anomaly.

### `sp_from_sa`

- **In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.
- **Call:**

```text
pub fn sp_from_sa<T: Float>(sa: T, delta_sa: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `delta_sa` | `T` | g/kg | the Absolute Salinity Anomaly in g/kg. You supply it. | Any finite number. |

- **Result:** `T`. Practical Salinity, with no unit.
- **Errors:**

- `InvalidInput`: `sa` is not a finite number or is below 0. Correct the input.
- `InvalidInput`: `delta_sa` is not a finite number. Correct the input.
- `InvalidInput`: `sa - delta_sa` is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::sp_from_sa;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let delta_sa = 0.02; // Absolute Salinity Anomaly, g/kg
let result = sp_from_sa(sa, delta_sa)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
34.8158
```

- **Method:** It subtracts the anomaly and divides by a fixed factor.

### `chem_potential_water_t`

- **In plain words:** Tells you the chemical potential of the water itself in seawater.
- **Call:**

```text
pub fn chem_potential_water_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Chemical potential in J/g.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is below 0. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::chem_potential_water_t;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let result = chem_potential_water_t(sa, t, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
6.8725
```

- **Method:** It combines the Gibbs function with its salinity derivative.

### `chem_potential_relative_t`

- **In plain words:** Tells you the chemical potential of the salt relative to the water.
- **Call:**

```text
pub fn chem_potential_relative_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Relative chemical potential in J/g.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is 0 or below. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::chem_potential_relative_t;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let result = chem_potential_relative_t(sa, t, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
60.3635
```

- **Method:** It takes the salinity derivative of the Gibbs function.

### `dilution_coefficient_t`

- **In plain words:** Tells you how the chemical potential of the water changes when you add salt.
- **Call:**

```text
pub fn dilution_coefficient_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Dilution coefficient in J/g.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa` is 0 or below. Correct the input.
- `InvalidInput`: `p` is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::dilution_coefficient_t;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let result = dilution_coefficient_t(sa, t, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
73.7188
```

- **Method:** It combines the second salinity derivative of the Gibbs function with the salinity.

### `gibbs_ice`

- **In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.
- **Call:**

```text
pub fn gibbs_ice<T: Float>(nt: u32, np: u32, t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nt` | `u32` | none (order) | how many times to take the rate of change with respect to temperature and pressure. | Whole numbers; `nt + np` is at most 2. |
| `np` | `u32` | none (order) | how many times to take the rate of change with respect to temperature and pressure. | Whole numbers; `nt + np` is at most 2. |
| `t` | `T` | °C | ice temperature in degrees C (ITS-90). | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. The Gibbs energy of ice in J/kg, or the chosen rate of change.
- **Errors:**

- `InvalidInput`: `nt + np` is more than 2. Correct the input.
- `InvalidInput`: `t` is not a finite number. Correct the input.
- `InvalidInput`: `p` is not finite or is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::gibbs_ice;
let nt = 0; // temperature derivative order
let np = 0; // pressure derivative order
let t = -10.0_f64; // ice temperature, degrees C (ITS-90)
let p = 100.0; // sea pressure, dbar
let result = gibbs_ice(nt, np, t, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
-11404.5453
```

- **Method:** It evaluates the IAPWS-06 Gibbs polynomial of ice Ih and its derivatives.

### `rho_ice`

- **In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.
- **Call:**

```text
pub fn rho_ice<T: Float>(t: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `T` | °C | ice temperature in degrees C (ITS-90). | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Density in kg/m^3.
- **Errors:**

- `InvalidInput`: `t` is not a finite number. Correct the input.
- `InvalidInput`: `p` is not finite or is below 0. Correct the input.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::rho_ice;
let t = -10.0_f64; // ice temperature, degrees C (ITS-90)
let p = 100.0; // sea pressure, dbar
let result = rho_ice(t, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
918.2723
```

- **Method:** It takes 1 divided by the first pressure derivative of the Gibbs function of ice.

### `t_freezing`

- **In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.
- **Call:**

```text
pub fn t_freezing<T: Float>(sa: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Freezing temperature in degrees C.
- **Errors:**

- `InvalidInput`: `sa` or `p` is not a finite number or is below 0. Correct the input.
- `NoConvergence`: the internal search for a temperature does not settle. Use inputs nearer to normal seawater values.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::t_freezing;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let p = 100.0; // sea pressure, dbar
let result = t_freezing(sa, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
-1.9847
```

- **Method:** It finds the temperature at which the water and the ice have the same chemical potential, with a Newton search.

### `ct_freezing`

- **In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.
- **Call:**

```text
pub fn ct_freezing<T: Float>(sa: T, p: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T`. Freezing Conservative Temperature in degrees C.
- **Errors:**

- `InvalidInput`: `sa` or `p` is not a finite number or is below 0. Correct the input.
- `NoConvergence`: the internal search for a temperature does not settle. Use inputs nearer to normal seawater values.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::ct_freezing;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let p = 100.0; // sea pressure, dbar
let result = ct_freezing(sa, p)?;
println!("{result:.4}");
Ok(())
```

Printed result:

```text
-1.9836
```

- **Method:** It finds the freezing temperature, then converts it to Conservative Temperature.

### `t_freezing_air`

- **In plain words:** Tells you the freezing point of seawater that holds dissolved air. With saturation fraction 0 you get `t_freezing`.
- **Call:**

```text
pub fn t_freezing_air<T: Float>(sa: T, p: T, saturation_fraction: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |
| `saturation_fraction` | `T` | 1 | Air saturation: 0 is air-free, 1 is saturated. | 0 to 1. |

- **Result:** `T`. Freezing temperature in degrees C.
- **Errors:**

- `InvalidInput`: an input is not finite, `sa` or `p` is below 0, or `saturation_fraction` is outside 0 to 1. Correct the input.
- `NoConvergence`: the internal search for a temperature does not settle. Use inputs nearer to normal seawater values.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::t_freezing_air;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let p = 100.0; // sea pressure, dbar
let result = t_freezing_air(sa, p, 1.0)?; // fully air-saturated
println!("{result:.4}");
Ok(())
```

Printed result:

```text
-1.9866
```

- **Method:** It subtracts a lowering from `t_freezing`. The lowering is a straight line in `sa` through the two values of the TEOS-10 manual section 3.33 (2.4 mK for pure water, 1.9 mK for standard seawater), times the saturation fraction.

### `ct_freezing_air`

- **In plain words:** The same freezing point as a Conservative Temperature.
- **Call:**

```text
pub fn ct_freezing_air<T: Float>(sa: T, p: T, saturation_fraction: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |
| `saturation_fraction` | `T` | 1 | Air saturation: 0 is air-free, 1 is saturated. | 0 to 1. |

- **Result:** `T`. Freezing Conservative Temperature in degrees C.
- **Errors:**

- `InvalidInput`: an input is not finite, `sa` or `p` is below 0, or `saturation_fraction` is outside 0 to 1. Correct the input.
- `NoConvergence`: the internal search for a temperature does not settle. Use inputs nearer to normal seawater values.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::ct_freezing_air;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let p = 100.0; // sea pressure, dbar
let result = ct_freezing_air(sa, p, 1.0)?; // fully air-saturated
println!("{result:.4}");
Ok(())
```

Printed result:

```text
-1.9855
```

- **Method:** It converts the result of `t_freezing_air` to Conservative Temperature.

### `n_squared`

- **In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.
- **Call:**

```text
pub fn n_squared<T: Float>(sa1: T, ct1: T, p1: T, sa2: T, ct2: T, p2: T, grav: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa1` | `T` | g/kg | Absolute Salinity in g/kg at the upper and the lower point. | Finite numbers, more than 0. |
| `ct1` | `T` | °C | Conservative Temperature in degrees C at the two points. | Finite numbers. |
| `p1` | `T` | dbar | sea pressure in dbar at the two points. | `p1` is 0 or more, and `p2` is more than `p1`. |
| `sa2` | `T` | g/kg | Absolute Salinity in g/kg at the upper and the lower point. | Finite numbers, more than 0. |
| `ct2` | `T` | °C | Conservative Temperature in degrees C at the two points. | Finite numbers. |
| `p2` | `T` | dbar | sea pressure in dbar at the two points. | `p1` is 0 or more, and `p2` is more than `p1`. |
| `grav` | `T` | m/s² | gravity in m/s^2. | A finite number, more than 0. |

- **Result:** `T`. The squared buoyancy frequency in 1/s^2.
- **Errors:**

- `InvalidInput`: an input is not a finite number, `sa1` or `sa2` is 0 or below, `p1` is below 0, `p2` is not more than `p1`. Correct the input.
- `InvalidInput`: `grav` is 0 or below. Correct the input.
- `NoConvergence`: the internal search for a temperature does not settle. Use inputs nearer to normal seawater values.
- `NoValue`: the result is too large for the number type. Use inputs inside the range of the model.

- **Example:**

```rust
use ricemath_teos10::n_squared;
let sa1 = 34.9_f64; // Absolute Salinity, upper point, g/kg
let ct1 = 10.0; // Conservative Temperature, upper point, degrees C
let p1 = 100.0; // sea pressure, upper point, dbar
let sa2 = 35.0; // Absolute Salinity, lower point, g/kg
let ct2 = 9.0; // Conservative Temperature, lower point, degrees C
let p2 = 200.0; // sea pressure, lower point, dbar
let grav = 9.81; // gravity, m/s^2
let result = n_squared(sa1, ct1, p1, sa2, ct2, p2, grav)?;
println!("{result:.6e}");
Ok(())
```

Printed result:

```text
2.368280e-5
```

- **Method:** It averages `alpha`, `beta` and density at the midpoint and multiplies by the changes of salinity and temperature.

### `n_squared_profile`

- **In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.
- **Call:**

```text
pub fn n_squared_profile<T: Float>(sa: &[T], ct: &[T], p: &[T], grav: T, n2: &mut [T], p_mid: &mut [T]) -> Result<(), Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `&[T]` | g/kg | list of Absolute Salinity values. | at least 2 values; same length as `ct` and `p`; each more than 0. |
| `ct` | `&[T]` | °C | list of Conservative Temperature values. | same length as `sa`. |
| `p` | `&[T]` | dbar | list of sea pressure values. | same length as `sa`; increasing. |
| `grav` | `T` | m/s² | gravity in m/s^2. | A finite number, more than 0. |
| `n2` | `&mut [T]` | 1/s² | output list for the stability of each pair. | one place less than `sa`. |
| `p_mid` | `&mut [T]` | dbar | output list for the middle pressure of each pair. | one place less than `sa`. |

- **Result:** `()`. Nothing. It writes the stability of each pair into `n2` and the middle pressure into `p_mid`.
- **Errors:**

- `InvalidInput`: a list is too short or the lists have different lengths. Correct the input.
- `InvalidInput`: one pair fails like `n_squared`. The pairs before the failure stay written. Correct the input.

- **Example:**

```rust
use ricemath_teos10::n_squared_profile;
let sa = [34.9_f64, 35.0, 35.1]; // Absolute Salinity, g/kg
let ct = [10.0, 9.0, 8.0]; // Conservative Temperature, degrees C
let p = [100.0, 200.0, 300.0]; // sea pressure, dbar
let grav = 9.81_f64; // gravity, m/s^2
let mut n2 = [0.0; 2]; // output: N^2, 1/s^2
let mut p_mid = [0.0; 2]; // output: middle pressure, dbar
n_squared_profile(&sa, &ct, &p, grav, &mut n2, &mut p_mid)?;
println!("{:.4e} {:.4e} {p_mid:?}", n2[0], n2[1]);
Ok(())
```

Printed result:

```text
2.3683e-5 2.2949e-5 [150.0, 250.0]
```

- **Method:** It calls `n_squared` for each pair of neighbouring points.

## Bulk calls

To run a function for all rows of a column, use `ricemath_teos10::bulk::call_batch(function, inputs, outputs, row_status)`
with the id from `function_id(name)`. Each row has the bits of the plain call; a bad row gives NaN and a status that is
not 0. The same call is in C (`rm_teos10_bulk_call`), in Python (`call_batch`, `call_array`), in R (`teos10_bulk`), in MATLAB (`ricemath_teos10_bulk`), in Go (`Bulk`), in JavaScript (wasm, `bulk` on a `Float64Array`), in Java (`Bulk.call`), in C# (`Bulk.Call`) and in Fortran (`teos10_bulk`). Ada, Perl, COBOL and Excel do not have it yet. See the [bulk guide](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/bulk-data.md)
and the [speed measurements](https://github.com/ricemath/ricemath-teos10/blob/main/docs/benchmarks.md).

The bulk call can fill statistics in the same pass (summary, limits, histogram, groups): `call_batch_stats` in Rust, `rm_teos10_bulk_call_stats` in C, and the keywords `summary`, `limits`, `histogram`, `groups` and `values=False` of `call_batch` and `call_array` in Python. The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row is counted and left out of the other statistics. A percentile from a histogram is a range between two bin edges. Sources: Welford, B. P. (1962), doi:10.1080/00401706.1962.10490022 (locator missing, not read); Chan, T. F., Golub, G. H. and LeVeque, R. J. (1983), doi:10.1080/00031305.1983.10483115 (the merge of two parts; locator missing, not read); the same as the Rust `call_batch_stats`.

The other languages have the statistics too, and the C library calculates them (no statistic is calculated in the slow language): in R (`teos10_bulk(..., stats = teos10_bulk_stats(...))` and `teos10_bulk_merge`), in MATLAB (`ricemath_teos10_bulk_stats` and `ricemath_teos10_bulk_merge`), in Go (`cgo.BulkWithStats` and `Merge`), in JavaScript (wasm: an options object as last argument of `bulk`, `{ statistics: { limits, histogram, groups } }`, and `mergeBulkStatistics`), in Java (`Bulk.callWithStats` and `merge`), in C# (`Bulk.Call(..., statistics: stats)` and `stats.Merge`) and in Fortran (the optional argument `stats` of `teos10_bulk`, and `teos10_bulk_stats_merge`). A call with no statistics works as before. Ada, Perl, COBOL and Excel have no bulk call and list `call_batch_stats`, `rm_teos10_bulk_call_stats` and `rm_teos10_bulk_stats_merge` as missing.

## Uncertain numbers

The type `Measured` (and `Uncertain`, `Warning`, `WarningKind`, `Unavailable`, `Field`) is shared by the ricemath libraries: it is `ricemath_core::measured::Measured`, re-exported at `ricemath_teos10::uncertain`. `Measured::new` returns the shared error; `?` turns it into this library's `UncertainError`. Rust API change for release 0.2.0.

Plain calls do not change. If an input has a standard deviation, use the `_u` call of the same function with one `Measured` number for each input:

```rust
use ricemath_teos10::density::rho_t_u;
use ricemath_teos10::rho_t;
use ricemath_teos10::uncertain::Measured;
let plain = rho_t(35.0_f64, 10.0, 1000.0)?; // plain call
let t = Measured::new(10.0_f64, 0.1).unwrap(); // value and std_dev, degrees C
let result = rho_t_u(Measured::exact(35.0), t, Measured::exact(1000.0)).unwrap();
println!("{plain:.4} {:.4} {:.4}", result.value, result.std_dev);
Ok(())
```

Printed result:

```text
1031.3056 1031.3056 0.0190
```

The value is the same as the plain result. See the [guide](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Errors

On failure, every function returns the non-exhaustive [`Error`](https://github.com/ricemath/ricemath-teos10/blob/main/src/error.rs) type.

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
See the [specs](https://github.com/ricemath/ricemath-teos10/blob/main/spec/).

## Number types

To select the number type, add a suffix to an input, such as `35.0_f32` or `35.0_f64`.
All numeric arguments of one call have the same type.
The example uses `f64`.

The C library gives results with the same bits as Rust, also without `std`.
It uses `unsafe` only at the C boundary.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-teos10/blob/main/docs/validation-report.json) covers 37 functions.
It has 4134 rows for each float type. These include 237 rows that expect an error.
The other 3897 rows for each type compare a result with a reference value.

- The first reference is the Gibbs definitions in the `mpmath` Python package at 60 digits.
- A second check uses numerical derivatives and secant roots on chosen rows.
- The third reference is the unmodified `gsw` Python package in float64.
  For Conservative Temperature properties it uses the exact Gibbs method.
  For `alpha`, `beta` and N² it uses central differences (small steps either side of the point).
- Other tests check signs, finite differences, round trips and agreement between `f32` and `f64`.

The profile function has no reference rows.
Tests compare it with calls for each pair.

The report gives the error in units of `eps × scale`.
`eps` is the size of one rounding step of the number type. `scale` includes the rounding sensitivity of the function.
The largest error in the report is 2.553 of these units, for all functions and both number types.
The limit that each test allows is `k × eps × scale`, with `k` from 16 to 32 in the report.
These values are not a uniform relative error.

The crate uses the Gibbs-function method.
It does not include the 75-term specific-volume approximation.

## Sources

The crate takes its methods from these sources:

- The IAPWS-08 release gives the saline part of the Gibbs function of seawater.
- The IAPWS-09 release gives the Gibbs polynomial of pure liquid water.
- The IAPWS-06 release gives the Gibbs function of ice Ih.
- The TEOS-10 manual (IOC, SCOR and IAPSO, 2010) gives the definitions of the other properties.

The authors wrote the Rust code new from the mathematics. They did not read the text of these releases.
They wrote the coefficients from memory, then compared them with values from the `gsw` Python package.
They did not read the source code of `gsw`. They only called it for values.
[PROVENANCE.md](https://github.com/ricemath/ricemath-teos10/blob/main/PROVENANCE.md) gives the details and the table of citations with the state of reading for each source.
[NOTICE](https://github.com/ricemath/ricemath-teos10/blob/main/NOTICE) names the third-party material that helped to design and check the crate.

Not in this language: t_freezing_air, ct_freezing_air.

## Release notes

Newest first. [CHANGELOG.md](https://github.com/ricemath/ricemath-teos10/blob/main/CHANGELOG.md) has the full list.

### Rust crate 0.1.1 (2026-12-08)

- Second release of `ricemath-teos10` on crates.io.
- The 38 functions are the same as in 0.1.0.

### Rust crate 0.1.0 (2026-12-08)

- First release of `ricemath-teos10` on crates.io.
- 38 seawater functions from the TEOS-10 Gibbs function. They work for `f32` and `f64`.
- The library works without the standard library (`no_std`). It allocates no memory and has no unsafe code. Its only dependency is `libm`.
- All functions are available at the crate root.

## Help

To report a fault or ask a question, open an issue at [github.com/ricemath/ricemath-teos10/issues](https://github.com/ricemath/ricemath-teos10/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
