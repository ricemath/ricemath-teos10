# Go package

`go/` is a pure Go port of every public thermodynamic function in the Rust crate. It uses the standard library only, without cgo or a shared library.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, Float, constants, errors and fixture reader | done |
| 2 | Gibbs, density and chemical potentials | done |
| 3 | Potential temperature and salinity | done |
| 4 | Energy and ice properties | done |
| 5 | Conservative Temperature and CT properties | done |
| 6 | Freezing and melting | done |
| 7 | Stability, profiles and gravity; complete function coverage | done |
| 8 | Document, checked examples and README | done |
| 9 | cgo package | done |

## Use

Use Go 1.24 or newer. The module path is `ricemath.com/teos10`, and its package name is `teos10`. The module has no third-party dependency, `require` entry or `go.sum`. Install it from the module proxy:

```sh
go get ricemath.com/teos10@latest
```

See [go/README.md](../go/README.md) and [go/INSTALL.md](../go/INSTALL.md) for more.

Import `"ricemath.com/teos10"` as `teos10`.

Select the precision explicitly, for example `teos10.Rho[float32](35, 10, 1000)` or `teos10.Rho[float64](35, 10, 1000)`. The `Float` type set admits `float32`, `float64` and named types whose underlying type is either of them. All floating arguments and results of a call use the same type. Gibbs derivative orders are `uint32`. Scalar functions return `(T, error)`; derivative vectors return `([2]T, error)` or `([3]T, error)`, and melting into seawater returns `(T, T, error)` for final salinity and CT.

## API

Absolute Salinity `sa`, Reference Salinity `sr` and anomaly `deltaSa` are in g/kg; Practical Salinity `sp` is dimensionless. Temperatures `t`, `ct`, `pt`, `pt0` and ice temperature `tIh` are degrees C (ITS-90). Sea pressure `p` and reference pressure `pRef` are in dbar (absolute pressure minus 10.1325 dbar). Pressure derivatives are per Pa. Gravity is in m/s²; latitude is degrees and height `z` is metres, positive upward. Ice mass fraction `wIh` is dimensionless. Inputs follow the Rust argument order. Function comments in `go/` give the individual domains, derivative component order and validation order.

The tables map every public Rust function to its Go name; names grouped in a row correspond in order. Functions ending in `T` use in-situ temperature; CT properties use Conservative Temperature. Freezing is for air-free seawater. The salinity anomaly is caller supplied. The specific-volume method follows the Gibbs function route.

| Rust function | Go function | Result unit |
|---|---|---|
| `chem_potential_water_t`; `chem_potential_relative_t`; `dilution_coefficient_t` | `ChemPotentialWaterT`; `ChemPotentialRelativeT`; `DilutionCoefficientT` | J/g |
| `entropy_from_pt`; `entropy_from_ct` | `EntropyFromPt`; `EntropyFromCt` | J/(kg K) |
| `pt_from_entropy`; `ct_from_entropy` | `PtFromEntropy`; `CtFromEntropy` | °C |
| `pot_enthalpy_from_pt` | `PotEnthalpyFromPt` | J/kg |
| `ct_from_pt`; `pt_from_ct`; `ct_from_t`; `t_from_ct` | `CtFromPt`; `PtFromCt`; `CtFromT`; `TFromCt` | °C |
| `ct_first_derivatives` | `CtFirstDerivatives` | K/(g/kg), K/K |
| `ct_first_derivatives_wrt_t` | `CtFirstDerivativesWrtT` | K/(g/kg), K/K, K/Pa |
| `pt_first_derivatives` | `PtFirstDerivatives` | K/(g/kg), K/K |
| `ct_from_enthalpy` | `CtFromEnthalpy` | °C |
| `rho`; `rho_t`; `rho_ice` | `Rho`; `RhoT`; `RhoIce` | kg/m³ |
| `specvol`; `specvol_t`; `specvol_ice` | `Specvol`; `SpecvolT`; `SpecvolIce` | m³/kg |
| `alpha`; `alpha_wrt_t`; `alpha_wrt_t_ice` | `Alpha`; `AlphaWrtT`; `AlphaWrtTIce` | 1/K |
| `beta`; `beta_const_t` | `Beta`; `BetaConstT` | kg/g |
| `sound_speed`; `sound_speed_t`; `sound_speed_ice` | `SoundSpeed`; `SoundSpeedT`; `SoundSpeedIce` | m/s |
| `sigma0`; `sigma1`; `sigma2`; `sigma3`; `sigma4` | `Sigma0`; `Sigma1`; `Sigma2`; `Sigma3`; `Sigma4` | kg/m³ |
| `enthalpy`; `internal_energy`; `dynamic_enthalpy` | `Enthalpy`; `InternalEnergy`; `DynamicEnthalpy` | J/kg |
| `kappa`; `kappa_t`; `kappa_const_t`; `kappa_t_ice`; `kappa_ice` | `Kappa`; `KappaT`; `KappaConstT`; `KappaTIce`; `KappaIce` | 1/Pa |
| `alpha_on_beta` | `AlphaOnBeta` | g/(kg K) |
| `specvol_anom_standard` | `SpecvolAnomStandard` | m³/kg |
| `sa_from_rho` | `SaFromRho` | g/kg |
| `ct_maxdensity` | `CtMaxdensity` | °C |
| `entropy_t`; `cp_t`; `entropy_ice`; `cp_ice` | `EntropyT`; `CpT`; `EntropyIce`; `CpIce` | J/(kg K) |
| `enthalpy_t`; `internal_energy_t`; `enthalpy_ice`; `internal_energy_ice`; `helmholtz_energy_ice`; `chem_potential_water_ice` | `EnthalpyT`; `InternalEnergyT`; `EnthalpyIce`; `InternalEnergyIce`; `HelmholtzEnergyIce`; `ChemPotentialWaterIce` | J/kg |
| `t_freezing`; `ct_freezing` | `TFreezing`; `CtFreezing` | °C |
| `t_freezing_dsa` | `TFreezingDsa` | K/(g/kg) |
| `t_freezing_dp` | `TFreezingDp` | K/Pa |
| `t_freezing_air`; `ct_freezing_air` | `TFreezingAir`; `CtFreezingAir` | °C |
| `latentheat_melting`; `pot_enthalpy_ice_freezing` | `LatentheatMelting`; `PotEnthalpyIceFreezing` | J/kg |
| `sa_freezing_from_t`; `sa_freezing_from_ct` | `SaFreezingFromT`; `SaFreezingFromCt` | g/kg |
| `melting_ice_sa_ct_ratio`; `melting_ice_equilibrium_sa_ct_ratio` | `MeltingIceSaCtRatio`; `MeltingIceEquilibriumSaCtRatio` | g/(kg K) |
| `melting_ice_into_seawater` | `MeltingIceIntoSeawater` | g/kg, °C |
| `ct_freezing_first_derivatives` | `CtFreezingFirstDerivatives` | K/(g/kg), K/Pa |
| `pressure_freezing_ct` | `PressureFreezingCt` | dbar |
| `gibbs` | `Gibbs` | J/kg / ((g/kg)^ns K^nt Pa^np) |
| `gibbs_ice` | `GibbsIce` | J/kg / (K^nt Pa^np) |
| `pt0_from_t_ice`; `pt_from_t_ice`; `t_from_pt0_ice`; `pt_from_t`; `pt0_from_t` | `Pt0FromTIce`; `PtFromTIce`; `TFromPt0Ice`; `PtFromT`; `Pt0FromT` | °C |
| `adiabatic_lapse_rate_ice` | `AdiabaticLapseRateIce` | K/Pa |
| `pressure_coefficient_ice` | `PressureCoefficientIce` | Pa/K |
| `sr_from_sp`; `sa_from_sp` | `SrFromSp`; `SaFromSp` | g/kg |
| `sp_from_sr`; `sp_from_sa` | `SpFromSr`; `SpFromSa` | dimensionless |
| `n_squared` | `NSquared` | 1/s² |
| `n_squared_profile` | `NSquaredProfile` | 1/s², dbar |
| `turner_angle` | `TurnerAngle` | degrees |
| `stability_ratio` | `StabilityRatio` | dimensionless |
| `turner_profile` | `TurnerProfile` | degrees, dimensionless, dbar |
| `grav` | `Grav` | m/s² |

The geostrophy and frazil functions have no Go function yet. They are in Rust, C and wasm only: `coriolis`, `geostrophic_velocity`, `geo_strf_dyn_height_trapz`, `geo_strf_montgomery_trapz`, `frazil_ratios_adiabatic`, `frazil_properties` and `frazil_properties_potential`.

`NSquaredProfile` and `TurnerProfile` take caller-owned input and output slices and return an error. Inputs `sa`, `ct`, `p` must have equal lengths of at least two; each output slice must have length `len(p)-1`. Pressure must increase. `NSquaredProfile` takes `sa, ct, p, grav, n2, pMid`; `TurnerProfile` takes `sa, ct, p, tu, rsubrho, pMid`. Both compute pairwise midpoint pressures. They stop on the first failing pair; results from earlier pairs remain written. Use distinct output buffers that do not overlap input slices.

| Rust type, constant or error variant | Go name | Meaning or unit |
|---|---|---|
| `Float` | `Float` | Type set `~float32 \| ~float64`; math helpers are private |
| crate version | `Version` | Version string |
| `SSO` | `Sso` | Standard Ocean Reference Salinity, g/kg |
| `UPS` | `Ups` | Practical to Reference Salinity factor, g/kg |
| `CP0` | `Cp0` | CT heat capacity constant, J/(kg K) |
| `T0` | `T0` | Celsius zero point, K |
| `P0` | `P0` | Standard atmosphere, Pa |
| `DBAR_TO_PA` | `DbarToPa` | Pa per dbar |
| `Error` | `error` | Fallible calls return a Go error |
| `Error::InvalidInput { name, reason }` | `InvalidInputError` / `ErrInvalidInput` | Fields `Name`, `Reason`; Display: `invalid input {name}: {reason}` |
| `Error::NoValue { reason }` | `NoValueError` / `ErrNoValue` | Field `Reason`; Display: `no value: {reason}` |
| `Error::NoConvergence { reason }` | `NoConvergenceError` / `ErrNoConvergence` | Field `Reason`; Display: `no convergence: {reason}` |

The six numeric constants are typed `float64`; convert with `T(teos10.Sso)` when using another supported type. Rust trait operations are implemented by private Go helpers and the standard library, rather than public methods.

## Errors

Error strings preserve the Rust `Display` text in the API table (braces denote fields). Check the returned error before using a result. `ErrInvalidInput`, `ErrNoValue` and `ErrNoConvergence` are the three sentinels. Use `errors.Is(err, teos10.ErrInvalidInput)` to classify an error, including wrapped errors. Use `errors.As(err, &detail)` with `var detail *teos10.InvalidInputError` to read its `Name` and `Reason`. The other detail types are `*teos10.NoValueError` and `*teos10.NoConvergenceError`, each with `Reason`. Each type implements `Error()` and `Is(error) bool`; `errors.As` finds the concrete pointer type.

Invalid inputs include nonfinite values and values outside a function's domain. A valid input can still give `NoValueError` for an undefined or nonfinite result. `NoConvergenceError` means a root iteration failed to meet its stopping rule. The example below shows classification and detail extraction for nonfinite SA.

## Results and bits

The Go functions take the calculation steps of the Rust code. Go's `math` transcendental functions use algorithms that differ from Rust's `libm`, and Go computes the `float32` transcendental operations in `float64` before rounding. Go results can differ from Rust results in the last bits; they are not bit-identical to the Rust results. The Go tests hold every replayed result within each fixture row's tolerance, using the same bounds as the Rust tests. This is a guarantee for the tested fixture states, not every accepted input.

Route O checks `abs(y-o) <= k * eps * scale`, with `eps` equal to `2^-52` for `float64` and `2^-23` for `float32`. Route X adds `abs(x-o)` to that bound when an oracle value `x` is available. Each fixture supplies its own `k` and `scale`; these account for rounding sensitivity and do not specify a uniform relative error. Products that feed a sum are written `T(x*y) + z` to force rounding of the product, so no architecture fuses them into an FMA (fused multiply-add).

## Tests

The Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, plus the following pairs under `tests/data/` (each has `.tsv` and `_f32.tsv` forms): `ct_derivs`, `entropy_conv`, `ct_props2`, `ct_props3`, `ice_props`, `ice_props2`, `freezing2`, `freezing3`, `melting` and `turner`. They also check signs, derivatives, round trips, input checks and profiles against pairwise calls. The map in `TestEveryRustFunctionHasAGoFunction` checks all 89 public functions.

From the repository root, run the complete project gate with `tools/gate.sh`. Its Go steps run these commands (tools must already be installed):

```sh
gofumpt -l go
goimports -l go
cd go
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The formatter commands must print nothing. `golangci-lint` uses `go/.golangci.yml`, found from the module directory. The gate uses the local Go toolchain, disables module downloads and checks that no dependency was added. When a tool is absent it reports the skipped check; without a C compiler it runs the Go tests without the race detector. Cross builds include big-endian linux/s390x; they compile the library and do not execute target binaries.

## Example

The snippets below are the marked bodies of `ExampleGibbs` and `Example_errors` in [`go/example_test.go`](../go/example_test.go). Put each body inside a function and use the `teos10` import above, plus `fmt`; the error example also needs `errors` and `math`. Numeric examples print 10 significant digits. Their inputs come from the first good fixture row of the named function; the error example uses the first error row (`pt_from_t`, `InvalidInput:sa`).

```go
v, err := teos10.Gibbs[float64](0, 0, 0, 0.0, -2.0, 0.0)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("gibbs: %.10g J/kg\n", v)
```

```go
_, err := teos10.PtFromT(math.NaN(), 10.0, 1000.0, 0.0)
fmt.Printf("invalid input: %t\n", errors.Is(err, teos10.ErrInvalidInput))
var detail *teos10.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("field: %s\nreason: %s\n", detail.Name, detail.Reason)
	fmt.Printf("error: %v\n", err)
}
```

The checked output, in snippet order:

<!-- expected output of go/example_test.go -->
```text
gibbs: 70.05995189 J/kg
invalid input: true
field: sa
reason: must be finite and at least 0
error: invalid input sa: must be finite and at least 0
```

## Uncertainty (optional)

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

This section is optional. Skip it if you only need the plain calls: plain calls do not change, and they keep their signatures and their results.

Each function that has an uncertain form has a second function with the suffix `U`. It takes one `Measured` argument per input, in the order of the plain call, and returns an `Uncertain` result with `Value`, `StdDev`, `Gradient`, `Warning` and `Err`. Make a `Measured` with `teos10.NewMeasured(value, stdDev)`, or with `teos10.Exact(value)` for an input without uncertainty. The `Value` of the `U` call has the same bits as the result of the plain call.

| Plain call | Uncertain call |
|---|---|
| `teos10.Rho[float64](sa, ct, p)` | `teos10.RhoU(sa, ct, p)` with `Measured` arguments |

```go
v, err := teos10.Rho[float64](35.0, 10.0, 1000.0)
if err != nil {
	return
}
fmt.Printf("plain: %.10g kg/m^3\n", v)

sa, _ := teos10.NewMeasured(35.0, 0.02)
ct, _ := teos10.NewMeasured(10.0, 0.01)
p, _ := teos10.NewMeasured(1000.0, 1.0)
u, err := teos10.RhoU(sa, ct, p)
if err != nil || u.Err != nil {
	return
}
fmt.Printf("value: %.10g kg/m^3\n", u.Value)
fmt.Printf("std_dev: %.4g kg/m^3\n", u.StdDev)
```

The output is `plain: 1031.281156 kg/m^3`, `value: 1031.281156 kg/m^3` and `std_dev: 0.01606 kg/m^3`. The Go tests check that the two values have the same bits.

Every function of the C header `capi/include/ricemath_teos10_measured.h` has a `U` form in package `teos10`, and every function of `ricemath_teos10_propagate.h` has a `Propagate` form that takes `value`, `stdDev` and a `correlation` matrix, for example `teos10.CtFromEntropyPropagate(value, stdDev, correlation)`. A plain call is `teos10.Alpha[float64](sa, ct, p)`; the uncertain call is `teos10.AlphaU(sa, ct, p)` with `Measured` arguments. The test `tests/go_uncertain_coverage.rs` (in the gate) fails when a C function has no such form in `go/`.

## cgo package

The optional package `ricemath.com/teos10/cgo` (package name `teos10cgo`) calls the Rust code itself through the C library of `capi/`, so a Go user gets the exact Rust results. Build the static library first:

```sh
cargo build --release -p ricemath-teos10-capi
```

The package needs cgo and a C compiler; with `CGO_ENABLED=0` only its package comment is built. It wraps the C functions listed in `go/cgo/teos10cgo.go` from `capi/include/ricemath_teos10.h` with the names of package `teos10` (float64) and the suffix `F32` (float32), plus `NSquaredProfile`. Errors are the error types of package `teos10`. A Rust function without a C function stays in the pure Go package only (the package comment lists them). The tests check that cgo and pure Go agree on every row of the value tables, and that 8 goroutines get the result of their own call.

Benchmarks of one run (`go test -bench . ./cgo`, Intel Xeon E5-2650 v4):

| Benchmark | ns/op |
|---|---|
| BenchmarkGibbsGo | 4145 |
| BenchmarkGibbsCgo | 3525 |
| BenchmarkNSquaredGo | 138024 |
| BenchmarkNSquaredCgo | 79819 |

Which package to choose: use the pure Go package `teos10` by default (no C compiler, cross builds, generic float types). Use `teos10cgo` when you need the exact Rust results or the faster Rust code for heavy calls and accept the build of the static library and the cgo call cost.

`TFreezingAir(sa, p, saturationFraction)` and `CtFreezingAir(...)` take sa in g/kg, p in dbar and a fraction from 0 to 1, and return °C. They return `InvalidInputError` for a bad input, checked in that order. Example: `TFreezingAir(35.16504, 0, 1)` gives `-1.9210143154412254`. In the Go package the f64 result can differ from the Rust result by about 1e-13 K, because `TFreezing` has no two-component ice term.
