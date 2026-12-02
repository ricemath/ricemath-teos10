# Go package

`go/` is a pure Go port of every public thermodynamic function in the Rust crate.
It uses the standard library only, without cgo or a shared library.
The package is not published.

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
| 9 | cgo package | planned |

## Use

Use Go 1.24 or newer. The module path is
`github.com/ricemath/ricemath-teos10-rust/go`, and its package name is `teos10`.
The module has no third-party dependency, `require` entry or `go.sum`.
Until publication, use a local clone. In your application's `go.mod`, add a
requirement and a `replace` line that points to the clone's `go/` directory:

```go
module example.org/ocean

go 1.24

require github.com/ricemath/ricemath-teos10-rust/go v0.0.0

replace github.com/ricemath/ricemath-teos10-rust/go => /path/to/ricemath-teos10-rust/go
```

Import it with:

```go
import "github.com/ricemath/ricemath-teos10-rust/go"
```

Select the precision explicitly, for example `teos10.Rho[float32](35, 10, 1000)`
or `teos10.Rho[float64](35, 10, 1000)`. The `Float` type set admits `float32`,
`float64` and named types whose underlying type is either of them. All floating
arguments and results of a call use the same type. Gibbs derivative orders are
`uint32`. Scalar functions return `(T, error)`; derivative vectors return
`([2]T, error)` or `([3]T, error)`, and melting into seawater returns
`(T, T, error)` for final salinity and CT.

## API

Absolute Salinity `sa`, Reference Salinity `sr` and anomaly `deltaSa` are in g/kg;
Practical Salinity `sp` is dimensionless. Temperatures `t`, `ct`, `pt`, `pt0`
and ice temperature `tIh` are degrees C (ITS-90). Sea pressure `p` and reference
pressure `pRef` are in dbar (absolute pressure minus 10.1325 dbar).
Pressure derivatives are per Pa. Gravity is in m/s²; latitude is degrees and
height `z` is metres, positive upward. Ice mass fraction `wIh` is dimensionless.
Inputs follow the Rust argument order. Function comments in `go/` give the
individual domains, derivative component order and validation order.

The tables map every public Rust function to its Go name. Functions ending in
`T` use in-situ temperature; CT properties use Conservative Temperature.
Freezing is for air-free seawater. The salinity anomaly is caller supplied.
The specific-volume method follows the Gibbs function route.

| Rust function | Go function | Result unit |
|---|---|---|
| `chem_potential_water_t` | `ChemPotentialWaterT` | J/g |
| `chem_potential_relative_t` | `ChemPotentialRelativeT` | J/g |
| `dilution_coefficient_t` | `DilutionCoefficientT` | J/g |
| `entropy_from_pt` | `EntropyFromPt` | J/(kg K) |
| `pt_from_entropy` | `PtFromEntropy` | °C |
| `entropy_from_ct` | `EntropyFromCt` | J/(kg K) |
| `ct_from_entropy` | `CtFromEntropy` | °C |
| `pot_enthalpy_from_pt` | `PotEnthalpyFromPt` | J/kg |
| `ct_from_pt` | `CtFromPt` | °C |
| `pt_from_ct` | `PtFromCt` | °C |
| `ct_from_t` | `CtFromT` | °C |
| `t_from_ct` | `TFromCt` | °C |
| `ct_first_derivatives` | `CtFirstDerivatives` | K/(g/kg), K/K |
| `ct_first_derivatives_wrt_t` | `CtFirstDerivativesWrtT` | K/(g/kg), K/K, K/Pa |
| `pt_first_derivatives` | `PtFirstDerivatives` | K/(g/kg), K/K |
| `ct_from_enthalpy` | `CtFromEnthalpy` | °C |
| `rho` | `Rho` | kg/m³ |
| `specvol` | `Specvol` | m³/kg |
| `alpha` | `Alpha` | 1/K |
| `beta` | `Beta` | kg/g |
| `sound_speed` | `SoundSpeed` | m/s |
| `sigma0` | `Sigma0` | kg/m³ |
| `sigma1` | `Sigma1` | kg/m³ |
| `sigma2` | `Sigma2` | kg/m³ |
| `sigma3` | `Sigma3` | kg/m³ |
| `sigma4` | `Sigma4` | kg/m³ |
| `enthalpy` | `Enthalpy` | J/kg |
| `internal_energy` | `InternalEnergy` | J/kg |
| `kappa` | `Kappa` | 1/Pa |
| `alpha_on_beta` | `AlphaOnBeta` | g/(kg K) |
| `specvol_anom_standard` | `SpecvolAnomStandard` | m³/kg |
| `dynamic_enthalpy` | `DynamicEnthalpy` | J/kg |
| `sa_from_rho` | `SaFromRho` | g/kg |
| `ct_maxdensity` | `CtMaxdensity` | °C |
| `rho_t` | `RhoT` | kg/m³ |
| `specvol_t` | `SpecvolT` | m³/kg |
| `alpha_wrt_t` | `AlphaWrtT` | 1/K |
| `beta_const_t` | `BetaConstT` | kg/g |
| `kappa_t` | `KappaT` | 1/Pa |
| `kappa_const_t` | `KappaConstT` | 1/Pa |
| `sound_speed_t` | `SoundSpeedT` | m/s |
| `entropy_t` | `EntropyT` | J/(kg K) |
| `enthalpy_t` | `EnthalpyT` | J/kg |
| `internal_energy_t` | `InternalEnergyT` | J/kg |
| `cp_t` | `CpT` | J/(kg K) |
| `t_freezing` | `TFreezing` | °C |
| `ct_freezing` | `CtFreezing` | °C |
| `t_freezing_dsa` | `TFreezingDsa` | K/(g/kg) |
| `t_freezing_dp` | `TFreezingDp` | K/Pa |
| `latentheat_melting` | `LatentheatMelting` | J/kg |
| `sa_freezing_from_t` | `SaFreezingFromT` | g/kg |
| `melting_ice_sa_ct_ratio` | `MeltingIceSaCtRatio` | g/(kg K) |
| `melting_ice_equilibrium_sa_ct_ratio` | `MeltingIceEquilibriumSaCtRatio` | g/(kg K) |
| `melting_ice_into_seawater` | `MeltingIceIntoSeawater` | g/kg, °C |
| `ct_freezing_first_derivatives` | `CtFreezingFirstDerivatives` | K/(g/kg), K/Pa |
| `sa_freezing_from_ct` | `SaFreezingFromCt` | g/kg |
| `pressure_freezing_ct` | `PressureFreezingCt` | dbar |
| `pot_enthalpy_ice_freezing` | `PotEnthalpyIceFreezing` | J/kg |
| `gibbs` | `Gibbs` | J/kg / ((g/kg)^ns K^nt Pa^np) |
| `gibbs_ice` | `GibbsIce` | J/kg / (K^nt Pa^np) |
| `rho_ice` | `RhoIce` | kg/m³ |
| `entropy_ice` | `EntropyIce` | J/(kg K) |
| `enthalpy_ice` | `EnthalpyIce` | J/kg |
| `internal_energy_ice` | `InternalEnergyIce` | J/kg |
| `cp_ice` | `CpIce` | J/(kg K) |
| `specvol_ice` | `SpecvolIce` | m³/kg |
| `alpha_wrt_t_ice` | `AlphaWrtTIce` | 1/K |
| `kappa_t_ice` | `KappaTIce` | 1/Pa |
| `pt0_from_t_ice` | `Pt0FromTIce` | °C |
| `kappa_ice` | `KappaIce` | 1/Pa |
| `sound_speed_ice` | `SoundSpeedIce` | m/s |
| `adiabatic_lapse_rate_ice` | `AdiabaticLapseRateIce` | K/Pa |
| `pressure_coefficient_ice` | `PressureCoefficientIce` | Pa/K |
| `helmholtz_energy_ice` | `HelmholtzEnergyIce` | J/kg |
| `chem_potential_water_ice` | `ChemPotentialWaterIce` | J/kg |
| `pt_from_t_ice` | `PtFromTIce` | °C |
| `t_from_pt0_ice` | `TFromPt0Ice` | °C |
| `pt_from_t` | `PtFromT` | °C |
| `pt0_from_t` | `Pt0FromT` | °C |
| `sr_from_sp` | `SrFromSp` | g/kg |
| `sp_from_sr` | `SpFromSr` | dimensionless |
| `sa_from_sp` | `SaFromSp` | g/kg |
| `sp_from_sa` | `SpFromSa` | dimensionless |
| `n_squared` | `NSquared` | 1/s² |
| `n_squared_profile` | `NSquaredProfile` | 1/s², dbar |
| `turner_angle` | `TurnerAngle` | degrees |
| `stability_ratio` | `StabilityRatio` | dimensionless |
| `turner_profile` | `TurnerProfile` | degrees, dimensionless, dbar |
| `grav` | `Grav` | m/s² |

`NSquaredProfile` and `TurnerProfile` take caller-owned input and output slices
and return an error. Inputs `sa`, `ct`, `p` must have equal lengths of at least
two; each output slice must have length `len(p)-1`. Pressure must increase.
`NSquaredProfile` takes `sa, ct, p, grav, n2, pMid`; `TurnerProfile` takes
`sa, ct, p, tu, rsubrho, pMid`. Both compute pairwise midpoint pressures.
They stop on the first failing pair; results from earlier pairs remain written.
Use distinct output buffers that do not overlap input slices.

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
| `Error::InvalidInput { name, reason }` | `InvalidInputError` / `ErrInvalidInput` | Fields `Name`, `Reason` |
| `Error::NoValue { reason }` | `NoValueError` / `ErrNoValue` | Field `Reason` |
| `Error::NoConvergence { reason }` | `NoConvergenceError` / `ErrNoConvergence` | Field `Reason` |

The six numeric constants are typed `float64`; convert with `T(teos10.Sso)`
when using another supported type. Rust trait operations are implemented by
private Go helpers and the standard library, rather than public methods.

## Errors

Check the returned error before using a result. `ErrInvalidInput`, `ErrNoValue`
and `ErrNoConvergence` are the three sentinels. Use
`errors.Is(err, teos10.ErrInvalidInput)` to classify an error, including wrapped
errors. Use `errors.As(err, &detail)` with `var detail *teos10.InvalidInputError`
to read its `Name` and `Reason`. The other detail types are `*teos10.NoValueError`
and `*teos10.NoConvergenceError`, each with `Reason`. Each type implements
`Error()` and `Is(error) bool`; `errors.As` finds the concrete pointer type.

Their error strings preserve the Rust `Display` text (braces denote fields):

| Type | Text |
|---|---|
| `InvalidInputError` | `invalid input {name}: {reason}` |
| `NoValueError` | `no value: {reason}` |
| `NoConvergenceError` | `no convergence: {reason}` |

Invalid inputs include nonfinite values and values outside a function's domain.
A valid input can still give `NoValueError` for an undefined or nonfinite result.
`NoConvergenceError` means a root iteration failed to meet its stopping rule.
The example below shows classification and detail extraction for nonfinite SA.

## Results and bits

The Go functions take the calculation steps of the Rust code. Go's `math`
transcendental functions use algorithms that differ from Rust's `libm`, and Go
computes the `float32` transcendental operations in `float64` before rounding.
Go results can differ from Rust results in the last bits; they are not
bit-identical to the Rust results. The Go tests hold every replayed result
within each fixture row's tolerance, using the same bounds as the Rust tests.
This is a guarantee for the tested fixture states, not every accepted input.

Route O checks `abs(y-o) <= k * eps * scale`, with `eps` equal to `2^-52` for
`float64` and `2^-23` for `float32`. Route X adds `abs(x-o)` to that bound when
an oracle value `x` is available. Each fixture supplies its own `k` and `scale`;
these account for rounding sensitivity and do not specify a uniform relative error.
Products that feed a sum are written `T(x*y) + z` to force rounding of the
product, so no architecture fuses them into an FMA (fused multiply-add).

## Tests

The Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, plus the
following pairs under `tests/data/` (each has `.tsv` and `_f32.tsv` forms):
`ct_derivs`, `entropy_conv`, `ct_props2`, `ct_props3`, `ice_props`, `ice_props2`,
`freezing2`, `freezing3`, `melting` and `turner`. They also check signs,
derivatives, round trips, input checks and profiles against pairwise calls.
The map in `TestEveryRustFunctionHasAGoFunction` checks all 89 public functions.

From the repository root, run the complete project gate with `tools/gate.sh`.
Its Go steps run these commands (tools must already be installed):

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

The formatter commands must print nothing. `golangci-lint` uses
`go/.golangci.yml`, found from the module directory. The gate uses the local Go
toolchain, disables module downloads and checks that no dependency was added.
When a tool is absent it reports the skipped check; without a C compiler it
runs the Go tests without the race detector. Cross builds include big-endian
linux/s390x; they compile the library and do not execute target binaries.

To run just the five checked examples and the two document tests:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

## Example

The snippets below are the marked bodies of `ExampleGibbs` and `Example_errors`
in [`go/example_test.go`](../go/example_test.go). Put each body inside a function
and use the `teos10` import above, plus `fmt`; the error example also needs
`errors` and `math`. Numeric examples print 10 significant digits. Their inputs
come from the first good fixture row of the named function; the error example
uses the first error row (`pt_from_t`, `InvalidInput:sa`).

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
