# teos10, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-teos10/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-teos10/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-teos10/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-teos10/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

ricemath-teos10 is a library for people who work with seawater. It turns a few measurements into useful numbers. You give it the salt content, the temperature and the depth of the water. It tells you, for example, how heavy the water is, how fast sound travels in it and at what temperature it freezes. Ocean scientists, ship designers and sonar engineers need these numbers. The numbers follow TEOS-10, the international standard for seawater. Example: you measure water at a depth of 1000 m with a salinity of 35 g/kg and a temperature of 10 degrees C. The library tells you that one cubic metre of it weighs about 1031 kg.

This page is for the Go package `teos10`. The package is pure Go. It needs no cgo and no other module.

## Install

Install the Go package with `go get ricemath.com/teos10@v0.1.2`. To build it from a checkout instead:

```sh
git clone https://github.com/ricemath/ricemath-teos10.git
go work init . /path/to/ricemath-teos10/go
```

Run the second command in the folder of your own module. Write the real path of the checkout in place of `/path/to/ricemath-teos10`. The command makes a Go workspace. The workspace finds the package `ricemath.com/teos10` in the checkout.

- Use Go 1.24 or later.
- The package builds on every platform that Go supports. It was built for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
- Import line: `import "ricemath.com/teos10"`.

## Quick start

This program calls `Gibbs` and prints the result:

```go
package main

import (
	"fmt"

	"ricemath.com/teos10"
)

func main() {
	v, err := teos10.Gibbs[float64](0, 0, 0, 0.0, -2.0, 0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("gibbs: %.10g J/kg\n", v)
}
```

```text
gibbs: 70.05995189 J/kg
```

This program gives a wrong salinity. It shows the error and how to test it:

```go
package main

import (
	"errors"
	"fmt"

	"ricemath.com/teos10"
)

func main() {
	_, err := teos10.RhoT[float64](-1, 10, 1000)
	if errors.Is(err, teos10.ErrInvalidInput) {
		fmt.Println("invalid input:", err)
	}
}
```

```text
invalid input: invalid input sa: must be finite and at least 0
```

## Functions

Each function is generic over the type `Float`. Select the precision in square brackets, for example `teos10.RhoT[float64](35, 10, 1000)`. Each example below is a block of statements. Put it in a function with the imports `fmt` and `ricemath.com/teos10`.

### Words to know

- **TEOS-10**: The international standard for the properties of seawater, from 2010.
- **Gibbs function**: One formula for seawater from which all other properties follow by taking rates of change.
- **Absolute Salinity (`sa`)**: The mass of dissolved salt in 1 kg of seawater, in g/kg.
- **Practical Salinity (`sp`)**: The salinity that an instrument gets from the electrical conductivity of the water. It has no unit.
- **Reference Salinity (`sr`)**: Practical Salinity changed into g/kg with a fixed factor.
- **Absolute Salinity Anomaly (`delta_sa`)**: The small difference between Absolute Salinity and Reference Salinity at one place in the ocean.
- **In-situ temperature (`t`)**: The temperature that a thermometer shows in the water, in degrees C (ITS-90).
- **Potential temperature (`pt`)**: The temperature that the water would have if you moved it to the surface without heat exchange.
- **Conservative Temperature (`ct`)**: A temperature that measures the heat content of the water, in degrees C.
- **Sea pressure (`p`)**: The water pressure above the air pressure at the surface, in dbar. 10 dbar is about 10 m of depth.
- **Specific volume**: The space that 1 kg of the water fills, in m^3/kg.
- **Enthalpy**: The heat content of the water, in J/kg.
- **Entropy**: A measure of the heat that the water cannot turn into work.
- **Buoyancy frequency**: A measure of how strongly the layers of water resist mixing up and down.
- **Newton search**: A method that finds a number by trying better and better guesses.
- **dbar**: A unit of pressure: one tenth of a bar.

### Index

- [`ChemPotentialRelativeT`](#chempotentialrelativet)
- [`ChemPotentialWaterT`](#chempotentialwatert)
- [`DilutionCoefficientT`](#dilutioncoefficientt)
- [`CtFromPt`](#ctfrompt)
- [`CtFromT`](#ctfromt)
- [`PotEnthalpyFromPt`](#potenthalpyfrompt)
- [`PtFromCt`](#ptfromct)
- [`TFromCt`](#tfromct)
- [`Alpha`](#alpha)
- [`Beta`](#beta)
- [`Rho`](#rho)
- [`Sigma0`](#sigma0)
- [`SoundSpeed`](#soundspeed)
- [`Specvol`](#specvol)
- [`AlphaWrtT`](#alphawrtt)
- [`BetaConstT`](#betaconstt)
- [`KappaConstT`](#kappaconstt)
- [`KappaT`](#kappat)
- [`RhoT`](#rhot)
- [`SoundSpeedT`](#soundspeedt)
- [`SpecvolT`](#specvolt)
- [`CpT`](#cpt)
- [`EnthalpyT`](#enthalpyt)
- [`EntropyT`](#entropyt)
- [`InternalEnergyT`](#internalenergyt)
- [`CtFreezing`](#ctfreezing)
- [`TFreezing`](#tfreezing)
- [`Gibbs`](#gibbs)
- [`GibbsIce`](#gibbsice)
- [`RhoIce`](#rhoice)
- [`PtFromT`](#ptfromt)
- [`Pt0FromT`](#pt0fromt)
- [`SaFromSp`](#safromsp)
- [`SpFromSa`](#spfromsa)
- [`SpFromSr`](#spfromsr)
- [`SrFromSp`](#srfromsp)
- [`NSquared`](#nsquared)
- [`NSquaredProfile`](#nsquaredprofile)

### Other functions

The package has more functions. They are in the table below. Use the Go name from the first column.

| Function | Description |
|---|---|
| `EntropyFromPt` | Rust name `entropy_from_pt`; result unit: J/(kg K) |
| `EntropyFromCt` | Rust name `entropy_from_ct`; result unit: J/(kg K) |
| `PtFromEntropy` | Rust name `pt_from_entropy`; result unit: °C |
| `CtFromEntropy` | Rust name `ct_from_entropy`; result unit: °C |
| `CtFirstDerivatives` | Rust name `ct_first_derivatives`; result unit: K/(g/kg), K/K |
| `CtFirstDerivativesWrtT` | Rust name `ct_first_derivatives_wrt_t`; result unit: K/(g/kg), K/K, K/Pa |
| `PtFirstDerivatives` | Rust name `pt_first_derivatives`; result unit: K/(g/kg), K/K |
| `CtFromEnthalpy` | Rust name `ct_from_enthalpy`; result unit: °C |
| `SpecvolIce` | Rust name `specvol_ice`; result unit: m³/kg |
| `AlphaWrtTIce` | Rust name `alpha_wrt_t_ice`; result unit: 1/K |
| `SoundSpeedIce` | Rust name `sound_speed_ice`; result unit: m/s |
| `Sigma1` | Rust name `sigma1`; result unit: kg/m³ |
| `Sigma2` | Rust name `sigma2`; result unit: kg/m³ |
| `Sigma3` | Rust name `sigma3`; result unit: kg/m³ |
| `Sigma4` | Rust name `sigma4`; result unit: kg/m³ |
| `Enthalpy` | Rust name `enthalpy`; result unit: J/kg |
| `InternalEnergy` | Rust name `internal_energy`; result unit: J/kg |
| `DynamicEnthalpy` | Rust name `dynamic_enthalpy`; result unit: J/kg |
| `Kappa` | Rust name `kappa`; result unit: 1/Pa |
| `KappaTIce` | Rust name `kappa_t_ice`; result unit: 1/Pa |
| `KappaIce` | Rust name `kappa_ice`; result unit: 1/Pa |
| `AlphaOnBeta` | Rust name `alpha_on_beta`; result unit: g/(kg K) |
| `SpecvolAnomStandard` | Rust name `specvol_anom_standard`; result unit: m³/kg |
| `SaFromRho` | Rust name `sa_from_rho`; result unit: g/kg |
| `CtMaxdensity` | Rust name `ct_maxdensity`; result unit: °C |
| `EntropyIce` | Rust name `entropy_ice`; result unit: J/(kg K) |
| `CpIce` | Rust name `cp_ice`; result unit: J/(kg K) |
| `EnthalpyIce` | Rust name `enthalpy_ice`; result unit: J/kg |
| `InternalEnergyIce` | Rust name `internal_energy_ice`; result unit: J/kg |
| `HelmholtzEnergyIce` | Rust name `helmholtz_energy_ice`; result unit: J/kg |
| `ChemPotentialWaterIce` | Rust name `chem_potential_water_ice`; result unit: J/kg |
| `TFreezingDsa` | Rust name `t_freezing_dsa`; result unit: K/(g/kg) |
| `TFreezingDp` | Rust name `t_freezing_dp`; result unit: K/Pa |
| `TFreezingAir` | Rust name `t_freezing_air`; result unit: °C |
| `CtFreezingAir` | Rust name `ct_freezing_air`; result unit: °C |
| `LatentheatMelting` | Rust name `latentheat_melting`; result unit: J/kg |
| `PotEnthalpyIceFreezing` | Rust name `pot_enthalpy_ice_freezing`; result unit: J/kg |
| `SaFreezingFromT` | Rust name `sa_freezing_from_t`; result unit: g/kg |
| `SaFreezingFromCt` | Rust name `sa_freezing_from_ct`; result unit: g/kg |
| `MeltingIceSaCtRatio` | Rust name `melting_ice_sa_ct_ratio`; result unit: g/(kg K) |
| `MeltingIceEquilibriumSaCtRatio` | Rust name `melting_ice_equilibrium_sa_ct_ratio`; result unit: g/(kg K) |
| `MeltingIceIntoSeawater` | Rust name `melting_ice_into_seawater`; result unit: g/kg, °C |
| `CtFreezingFirstDerivatives` | Rust name `ct_freezing_first_derivatives`; result unit: K/(g/kg), K/Pa |
| `PressureFreezingCt` | Rust name `pressure_freezing_ct`; result unit: dbar |
| `Pt0FromTIce` | Rust name `pt0_from_t_ice`; result unit: °C |
| `PtFromTIce` | Rust name `pt_from_t_ice`; result unit: °C |
| `TFromPt0Ice` | Rust name `t_from_pt0_ice`; result unit: °C |
| `AdiabaticLapseRateIce` | Rust name `adiabatic_lapse_rate_ice`; result unit: K/Pa |
| `PressureCoefficientIce` | Rust name `pressure_coefficient_ice`; result unit: Pa/K |
| `TurnerAngle` | Rust name `turner_angle`; result unit: degrees |
| `StabilityRatio` | Rust name `stability_ratio`; result unit: dimensionless |
| `TurnerProfile` | Rust name `turner_profile`; result unit: degrees, dimensionless, dbar |
| `Grav` | Rust name `grav`; result unit: m/s² |
| `Coriolis` | Rust name `coriolis`; result unit: 1/s |
| `GeoStrfDynHeightTrapz` | Rust name `geo_strf_dyn_height_trapz`; result unit: m²/s² |
| `GeoStrfMontgomeryTrapz` | Rust name `geo_strf_montgomery_trapz`; result unit: m²/s² |
| `GeostrophicVelocity` | Rust name `geostrophic_velocity`; result unit: m/s |
| `FrazilRatiosAdiabatic` | Rust name `frazil_ratios_adiabatic`; result unit: (g/kg)/K, (g/kg)/Pa, K/Pa |
| `FrazilProperties` | Rust name `frazil_properties`; result unit: g/kg, °C, dimensionless |
| `FrazilPropertiesPotential` | Rust name `frazil_properties_potential`; result unit: g/kg, °C, dimensionless |

The type `Float`, the string `Version` and the constants `Sso`, `Ups`, `Cp0`, `T0`, `P0` and `DbarToPa` are also in the package.

### `ChemPotentialRelativeT`

**In plain words:** Tells you the chemical potential of the salt relative to the water.

- **Call:** `func ChemPotentialRelativeT[T Float](sa, t, p T) (T, error)`. Write `ChemPotentialRelativeT[float64]` for double precision or `ChemPotentialRelativeT[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Relative chemical potential in J/g.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is 0 or below, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.ChemPotentialRelativeT[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
60.36353043
```

- **Method:** It takes the salinity derivative of the Gibbs function.

### `ChemPotentialWaterT`

**In plain words:** Tells you the chemical potential of the water itself in seawater.

- **Call:** `func ChemPotentialWaterT[T Float](sa, t, p T) (T, error)`. Write `ChemPotentialWaterT[float64]` for double precision or `ChemPotentialWaterT[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Chemical potential in J/g.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.ChemPotentialWaterT[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
6.872471045
```

- **Method:** It combines the Gibbs function with its salinity derivative.

### `DilutionCoefficientT`

**In plain words:** Tells you how the chemical potential of the water changes when you add salt.

- **Call:** `func DilutionCoefficientT[T Float](sa, t, p T) (T, error)`. Write `DilutionCoefficientT[float64]` for double precision or `DilutionCoefficientT[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Dilution coefficient in J/g.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is 0 or below, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.DilutionCoefficientT[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
73.71875549
```

- **Method:** It combines the second salinity derivative of the Gibbs function with the salinity.

### `CtFromPt`

**In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

- **Call:** `func CtFromPt[T Float](sa, pt T) (T, error)`. Write `CtFromPt[float64]` for double precision or `CtFromPt[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `pt` | `T` | °C | potential temperature in degrees C. | Any finite number. |

- **Result:** `T` and an `error`. Conservative Temperature in degrees C.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.CtFromPt[float64](35, 10)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
9.992854755
```

- **Method:** It divides the potential enthalpy by a fixed heat capacity.

### `CtFromT`

**In plain words:** Changes the temperature that you measure into Conservative Temperature.

- **Call:** `func CtFromT[T Float](sa, t, p T) (T, error)`. Write `CtFromT[float64]` for double precision or `CtFromT[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Conservative Temperature in degrees C.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoConvergence)`: the internal search for a temperature does not settle. Use values inside the normal range of the ocean.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.CtFromT[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
9.872263956
```

- **Method:** It finds the potential temperature first, then converts it.

### `PotEnthalpyFromPt`

**In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

- **Call:** `func PotEnthalpyFromPt[T Float](sa, pt T) (T, error)`. Write `PotEnthalpyFromPt[float64]` for double precision or `PotEnthalpyFromPt[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `pt` | `T` | °C | potential temperature in degrees C. | Any finite number. |

- **Result:** `T` and an `error`. Potential enthalpy in J/kg.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.PotEnthalpyFromPt[float64](35, 10)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
39890.1567
```

- **Method:** It evaluates the Gibbs function and its temperature derivative at pressure 0.

### `PtFromCt`

**In plain words:** Changes Conservative Temperature into potential temperature.

- **Call:** `func PtFromCt[T Float](sa, ct T) (T, error)`. Write `PtFromCt[float64]` for double precision or `PtFromCt[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `T` | °C | Conservative Temperature in degrees C. | Any finite number. |

- **Result:** `T` and an `error`. Potential temperature in degrees C.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoConvergence)`: the internal search for a temperature does not settle. Use values inside the normal range of the ocean.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.PtFromCt[float64](35, 10)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
10.00714691
```

- **Method:** It solves the `CtFromPt` relation for the potential temperature with a Newton search.

### `TFromCt`

**In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

- **Call:** `func TFromCt[T Float](sa, ct, p T) (T, error)`. Write `TFromCt[float64]` for double precision or `TFromCt[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `T` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. In-situ temperature in degrees C.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoConvergence)`: the internal search for a temperature does not settle. Use values inside the normal range of the ocean.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.TFromCt[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
10.12867286
```

- **Method:** It finds the potential temperature first, then moves it to the pressure `p` with a Newton search.

### `Alpha`

**In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

- **Call:** `func Alpha[T Float](sa, ct, p T) (T, error)`. Write `Alpha[float64]` for double precision or `Alpha[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `T` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Thermal expansion coefficient in 1/K.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoConvergence)`: the internal search for a temperature does not settle. Use values inside the normal range of the ocean.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.Alpha[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
0.0001863098056
```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `Beta`

**In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

- **Call:** `func Beta[T Float](sa, ct, p T) (T, error)`. Write `Beta[float64]` for double precision or `Beta[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
| `ct` | `T` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Haline contraction coefficient in kg/g.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is 0 or below, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoConvergence)`: the internal search for a temperature does not settle. Use values inside the normal range of the ocean.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.Beta[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
0.0007430298887
```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `Rho`

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

- **Call:** `func Rho[T Float](sa, ct, p T) (T, error)`. Write `Rho[float64]` for double precision or `Rho[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `T` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Density in kg/m^3.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoConvergence)`: the internal search for a temperature does not settle. Use values inside the normal range of the ocean.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.Rho[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
1031.281156
```

- **Method:** It converts to in-situ temperature, then takes 1 divided by the first pressure derivative of the Gibbs function.

### `Sigma0`

**In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

- **Call:** `func Sigma0[T Float](sa, ct T) (T, error)`. Write `Sigma0[float64]` for double precision or `Sigma0[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `T` | °C | Conservative Temperature in degrees C. | Any finite number. |

- **Result:** `T` and an `error`. Potential density anomaly in kg/m^3.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, or `sa` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoConvergence)`: the internal search for a temperature does not settle. Use values inside the normal range of the ocean.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.Sigma0[float64](35, 10)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
26.82464093
```

- **Method:** It calls `rho` at pressure 0 and subtracts 1000.

### `SoundSpeed`

**In plain words:** Tells you how fast sound travels in the water.

- **Call:** `func SoundSpeed[T Float](sa, ct, p T) (T, error)`. Write `SoundSpeed[float64]` for double precision or `SoundSpeed[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `T` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Sound speed in m/s.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoConvergence)`: the internal search for a temperature does not settle. Use values inside the normal range of the ocean.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.SoundSpeed[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
1506.399703
```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `Specvol`

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

- **Call:** `func Specvol[T Float](sa, ct, p T) (T, error)`. Write `Specvol[float64]` for double precision or `Specvol[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `T` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Specific volume in m^3/kg.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoConvergence)`: the internal search for a temperature does not settle. Use values inside the normal range of the ocean.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.Specvol[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
0.000969667674
```

- **Method:** It converts to in-situ temperature, then takes the first pressure derivative of the Gibbs function.

### `AlphaWrtT`

**In plain words:** Tells you how much the water expands when it gets warmer.

- **Call:** `func AlphaWrtT[T Float](sa, t, p T) (T, error)`. Write `AlphaWrtT[float64]` for double precision or `AlphaWrtT[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Thermal expansion coefficient in 1/K.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.AlphaWrtT[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
0.0001837734786
```

- **Method:** It divides a mixed temperature and pressure derivative of the Gibbs function by the specific volume.

### `BetaConstT`

**In plain words:** Tells you how much the water shrinks when you add salt.

- **Call:** `func BetaConstT[T Float](sa, t, p T) (T, error)`. Write `BetaConstT[float64]` for double precision or `BetaConstT[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Haline contraction coefficient in kg/g.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.BetaConstT[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
0.0007469623583
```

- **Method:** It divides a mixed salinity and pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### `KappaConstT`

**In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

- **Call:** `func KappaConstT[T Float](sa, t, p T) (T, error)`. Write `KappaConstT[float64]` for double precision or `KappaConstT[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Isothermal compressibility in 1/Pa.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.KappaConstT[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
4.299012429e-10
```

- **Method:** It divides the second pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### `KappaT`

**In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

- **Call:** `func KappaT[T Float](sa, t, p T) (T, error)`. Write `KappaT[float64]` for double precision or `KappaT[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Isentropic compressibility in 1/Pa.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.KappaT[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
4.275623326e-10
```

- **Method:** It combines three second derivatives of the Gibbs function.

### `RhoT`

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

- **Call:** `func RhoT[T Float](sa, t, p T) (T, error)`. Write `RhoT[float64]` for double precision or `RhoT[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Density in kg/m^3.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.RhoT[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
1031.305621
```

- **Method:** It takes 1 divided by the first pressure derivative of the Gibbs function.

### `SoundSpeedT`

**In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

- **Call:** `func SoundSpeedT[T Float](sa, t, p T) (T, error)`. Write `SoundSpeedT[float64]` for double precision or `SoundSpeedT[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Sound speed in m/s.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.SoundSpeedT[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
1505.936254
```

- **Method:** It combines the specific volume with three second derivatives of the Gibbs function.

### `SpecvolT`

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

- **Call:** `func SpecvolT[T Float](sa, t, p T) (T, error)`. Write `SpecvolT[float64]` for double precision or `SpecvolT[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Specific volume in m^3/kg.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.SpecvolT[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
0.000969644671
```

- **Method:** It takes the first pressure derivative of the Gibbs function.

### `CpT`

**In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

- **Call:** `func CpT[T Float](sa, t, p T) (T, error)`. Write `CpT[float64]` for double precision or `CpT[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Isobaric heat capacity in J/(kg K).
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.CpT[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
3964.434966
```

- **Method:** It multiplies the second temperature derivative of the Gibbs function by the absolute temperature, with a minus sign.

### `EnthalpyT`

**In plain words:** Tells you the heat content of the water at its pressure.

- **Call:** `func EnthalpyT[T Float](sa, t, p T) (T, error)`. Write `EnthalpyT[float64]` for double precision or `EnthalpyT[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Specific enthalpy in J/kg.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.EnthalpyT[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
49126.16608
```

- **Method:** It subtracts the absolute temperature times the temperature derivative from the Gibbs function.

### `EntropyT`

**In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

- **Call:** `func EntropyT[T Float](sa, t, p T) (T, error)`. Write `EntropyT[float64]` for double precision or `EntropyT[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Specific entropy in J/(kg K).
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.EntropyT[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
141.7657477
```

- **Method:** It takes the negative temperature derivative of the Gibbs function.

### `InternalEnergyT`

**In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

- **Call:** `func InternalEnergyT[T Float](sa, t, p T) (T, error)`. Write `InternalEnergyT[float64]` for double precision or `InternalEnergyT[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Specific internal energy in J/kg.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.InternalEnergyT[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
39331.47013
```

- **Method:** It subtracts the pressure term from the specific enthalpy.

### `CtFreezing`

**In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

- **Call:** `func CtFreezing[T Float](sa, p T) (T, error)`. Write `CtFreezing[float64]` for double precision or `CtFreezing[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Freezing Conservative Temperature in degrees C.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: `sa` or `p` is not a finite number or is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoConvergence)`: the internal search for a temperature does not settle. Use values inside the normal range of the ocean.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.CtFreezing[float64](35, 0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
-1.906912342
```

- **Method:** It finds the freezing temperature, then converts it to Conservative Temperature.

### `TFreezing`

**In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

- **Call:** `func TFreezing[T Float](sa, p T) (T, error)`. Write `TFreezing[float64]` for double precision or `TFreezing[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Freezing temperature in degrees C.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: `sa` or `p` is not a finite number or is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoConvergence)`: the internal search for a temperature does not settle. Use values inside the normal range of the ocean.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.TFreezing[float64](35, 0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
-1.909725189
```

- **Method:** It finds the temperature at which the water and the ice have the same chemical potential, with a Newton search.

### `Gibbs`

**In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

- **Call:** `func Gibbs[T Float](ns, nt, np uint32, sa, t, p T) (T, error)`. Write `Gibbs[float64]` for double precision or `Gibbs[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ns` | `uint32` | count | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2. |
| `nt` | `uint32` | count | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2. |
| `np` | `uint32` | count | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2. |
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. The Gibbs energy in J/kg, or the chosen rate of change.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: `ns + nt + np` is more than 2. Correct the input value.
- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number. Correct the input value.
- `errors.Is(err, teos10.ErrInvalidInput)`: `sa` or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrInvalidInput)`: `sa` is 0 and `ns` is 1 or more. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.Gibbs[float64](0, 0, 0, 35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
8985.19461
```

- **Method:** It sums the terms of the TEOS-10 Gibbs polynomial and takes the requested derivative.

### `GibbsIce`

**In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

- **Call:** `func GibbsIce[T Float](nt, np uint32, t, p T) (T, error)`. Write `GibbsIce[float64]` for double precision or `GibbsIce[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nt` | `uint32` | count | how many times to take the rate of change with respect to temperature and pressure. | Whole numbers; `nt + np` is at most 2. |
| `np` | `uint32` | count | how many times to take the rate of change with respect to temperature and pressure. | Whole numbers; `nt + np` is at most 2. |
| `t` | `T` | °C | ice temperature in degrees C (ITS-90). | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. The Gibbs energy of ice in J/kg, or the chosen rate of change.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: `nt + np` is more than 2. Correct the input value.
- `errors.Is(err, teos10.ErrInvalidInput)`: `t` is not a finite number. Correct the input value.
- `errors.Is(err, teos10.ErrInvalidInput)`: `p` is not finite or is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.GibbsIce[float64](0, 0, -10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
-1608.633809
```

- **Method:** It evaluates the IAPWS-06 Gibbs polynomial of ice Ih and its derivatives.

### `RhoIce`

**In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

- **Call:** `func RhoIce[T Float](t, p T) (T, error)`. Write `RhoIce[float64]` for double precision or `RhoIce[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `T` | °C | ice temperature in degrees C (ITS-90). | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Density in kg/m^3.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: `t` is not a finite number. Correct the input value.
- `errors.Is(err, teos10.ErrInvalidInput)`: `p` is not finite or is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.RhoIce[float64](-10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
919.2285052
```

- **Method:** It takes 1 divided by the first pressure derivative of the Gibbs function of ice.

### `PtFromT`

**In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

- **Call:** `func PtFromT[T Float](sa, t, p, pRef T) (T, error)`. Write `PtFromT[float64]` for double precision or `PtFromT[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |
| `pRef` | `T` | dbar | reference sea pressure in dbar. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Potential temperature in degrees C.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0, or `pRef` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoConvergence)`: the internal search for a temperature does not settle. Use values inside the normal range of the ocean.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.PtFromT[float64](35, 10, 1000, 0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
9.879380073
```

- **Method:** It keeps entropy constant and finds the temperature with a Newton search.

### `Pt0FromT`

**In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

- **Call:** `func Pt0FromT[T Float](sa, t, p T) (T, error)`. Write `Pt0FromT[float64]` for double precision or `Pt0FromT[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `T` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `T` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Potential temperature at sea pressure 0, in degrees C.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoConvergence)`: the internal search for a temperature does not settle. Use values inside the normal range of the ocean.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.Pt0FromT[float64](35, 10, 1000)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
9.879380073
```

- **Method:** It calls `PtFromT` with a reference pressure of 0.

### `SaFromSp`

**In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

- **Call:** `func SaFromSp[T Float](sp, deltaSa T) (T, error)`. Write `SaFromSp[float64]` for double precision or `SaFromSp[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sp` | `T` | none | Practical Salinity. It has no unit. | Any finite number, 0 or more. |
| `deltaSa` | `T` | g/kg | the Absolute Salinity Anomaly in g/kg. You supply it. | Any finite number. |

- **Result:** `T` and an `error`. Absolute Salinity in g/kg.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: `sp` is not a finite number or is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrInvalidInput)`: `deltaSa` is not a finite number. Correct the input value.
- `errors.Is(err, teos10.ErrInvalidInput)`: the result is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.SaFromSp[float64](35, 0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
35.16504
```

- **Method:** It multiplies Practical Salinity by a fixed factor and adds the anomaly.

### `SpFromSa`

**In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

- **Call:** `func SpFromSa[T Float](sa, deltaSa T) (T, error)`. Write `SpFromSa[float64]` for double precision or `SpFromSa[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `T` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `deltaSa` | `T` | g/kg | the Absolute Salinity Anomaly in g/kg. You supply it. | Any finite number. |

- **Result:** `T` and an `error`. Practical Salinity, with no unit.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: `sa` is not a finite number or is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrInvalidInput)`: `deltaSa` is not a finite number. Correct the input value.
- `errors.Is(err, teos10.ErrInvalidInput)`: `sa - delta_sa` is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.SpFromSa[float64](35.2, 0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
35.03479592
```

- **Method:** It subtracts the anomaly and divides by a fixed factor.

### `SpFromSr`

**In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

- **Call:** `func SpFromSr[T Float](sr T) (T, error)`. Write `SpFromSr[float64]` for double precision or `SpFromSr[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sr` | `T` | g/kg | Reference Salinity in g/kg. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Practical Salinity, with no unit.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: `sr` is not a finite number or is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.SpFromSr[float64](35.16504)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
35
```

- **Method:** It divides Reference Salinity by a fixed factor.

### `SrFromSp`

**In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

- **Call:** `func SrFromSp[T Float](sp T) (T, error)`. Write `SrFromSp[float64]` for double precision or `SrFromSp[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sp` | `T` | none | Practical Salinity. It has no unit. | Any finite number, 0 or more. |

- **Result:** `T` and an `error`. Reference Salinity in g/kg.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: `sp` is not a finite number or is below 0. Correct the input value.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.SrFromSp[float64](35)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
35.16504
```

- **Method:** It multiplies Practical Salinity by a fixed factor.

### `NSquared`

**In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

- **Call:** `func NSquared[T Float](sa1, sa2, ct1, ct2, p1, p2, grav T) (T, error)`. Write `NSquared[float64]` for double precision or `NSquared[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa1` | `T` | g/kg | Absolute Salinity in g/kg at the upper and the lower point. | Finite numbers, more than 0. |
| `sa2` | `T` | g/kg | Absolute Salinity in g/kg at the upper and the lower point. | Finite numbers, more than 0. |
| `ct1` | `T` | °C | Conservative Temperature in degrees C at the two points. | Finite numbers. |
| `ct2` | `T` | °C | Conservative Temperature in degrees C at the two points. | Finite numbers. |
| `p1` | `T` | dbar | sea pressure in dbar at the two points. | `p1` is 0 or more, and `p2` is more than `p1`. |
| `p2` | `T` | dbar | sea pressure in dbar at the two points. | `p1` is 0 or more, and `p2` is more than `p1`. |
| `grav` | `T` | m/s² | gravity in m/s^2. | A finite number, more than 0. |

- **Result:** `T` and an `error`. The squared buoyancy frequency in 1/s^2.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: an input is not a finite number, `sa1` or `sa2` is 0 or below, `p1` is below 0, `p2` is not more than `p1`, or `grav` is 0 or below. Correct the input value.
- `errors.Is(err, teos10.ErrNoConvergence)`: the internal search for a temperature does not settle. Use values inside the normal range of the ocean.
- `errors.Is(err, teos10.ErrNoValue)`: the result is too large for the number type. Use smaller input values.

- **Example:**

```go
v, err := teos10.NSquared[float64](35, 10, 0, 35.1, 9, 100, 9.81)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
2.35031467e-05
```

- **Method:** It averages `alpha`, `beta` and density at the midpoint and multiplies by the changes of salinity and temperature.

### `NSquaredProfile`

**In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

- **Call:** `func NSquaredProfile[T Float](sa, ct, p []T, grav T, n2, pMid []T) error`. Write `NSquaredProfile[float64]` for double precision or `NSquaredProfile[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `[]T` | g/kg | lists with the same length, at least 2, in the units of `NSquared`. | same length for all three; at least 2 points |
| `ct` | `[]T` | °C | lists with the same length, at least 2, in the units of `NSquared`. | same length for all three; at least 2 points |
| `p` | `[]T` | dbar | lists with the same length, at least 2, in the units of `NSquared`. | same length for all three; at least 2 points |
| `grav` | `T` | m/s² | gravity in m/s^2. | A finite number, more than 0. |
| `n2` | `[]T` | 1/s² | output lists. | Each one has one place less than `sa`. |
| `pMid` | `[]T` | dbar | output lists. | Each one has one place less than `sa`. |

- **Result:** nothing (it returns only an `error`). Nothing. It writes the stability of each pair into `n2` and the middle pressure into `pMid`.
- **Errors:**

- `errors.Is(err, teos10.ErrInvalidInput)`: a list is too short, or the lists have different lengths. Correct the lists.
- The errors of `NSquared`, when one pair fails. The pairs before the failure stay written in `n2` and `pMid`. Correct the values of that pair.

- **Example:**

```go
sa := []float64{35.0, 35.1, 35.2}
ct := []float64{10, 9, 8}
p := []float64{0, 100, 200}
n2 := make([]float64, 2)
pMid := make([]float64, 2)
err := teos10.NSquaredProfile(sa, ct, p, 9.81, n2, pMid)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("n2: %.6g\n", n2)
fmt.Printf("pMid: %.6g\n", pMid)
```

```text
n2: [2.35031e-05 2.27631e-05]
pMid: [50 150]
```

- **Method:** It calls `NSquared` for each pair of neighbouring points.

### Statistics in a bulk call

`teos10.Bulk` stays as it is (pure Go). The package `ricemath.com/teos10/cgo` (build tags `cgo` and `ricemath_capi`) has a second function, `BulkWithStats(name, inputs, out, status, opts)`, that also returns a `*BulkStatistics`. The C library counts and merges; no statistic is calculated in Go. The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row is counted in `Failed` and left out of the other statistics.

```text
opts := &teos10cgo.BulkOptions{Limits: []float64{1025}, Histogram: &teos10cgo.HistogramSpec{Low: 1000, High: 1050, Bins: 5}}
s, err := teos10cgo.BulkWithStats("rho", [][]float64{sa, ct, p}, out, status, opts)
err = s.Merge(other) // s now holds the statistics of the joined input
```

`BulkSummary.Merge(other)` joins two summaries through the C library and updates the receiver. `OutputCount(name)` returns the number of result columns, or -1 for an unknown bulk name. Both are in the `cgo` package.

A nil `opts` asks for the summary only. `Merge` needs equal limits, histogram and number of groups, else it returns `ErrBulkStatsMismatch`.

## Errors

A function that can fail returns an `error` as its last result. Check it before you use the result.

- `ErrInvalidInput`: an input is wrong. The error type is `*InvalidInputError`, with the fields `Name` and `Reason`.
- `ErrNoValue`: the result has no finite value. The error type is `*NoValueError`, with the field `Reason`.
- `ErrNoConvergence`: an internal search did not settle. The error type is `*NoConvergenceError`, with the field `Reason`.

Use `errors.Is` to find the kind of an error. Use `errors.As` to read the fields. This program does both:

```go
package main

import (
	"errors"
	"fmt"

	"ricemath.com/teos10"
)

func main() {
	_, err := teos10.SrFromSp[float64](-5)
	var bad *teos10.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Println("name:", bad.Name)
		fmt.Println("reason:", bad.Reason)
	}
	fmt.Println("is ErrInvalidInput:", errors.Is(err, teos10.ErrInvalidInput))
	fmt.Println("is ErrNoValue:", errors.Is(err, teos10.ErrNoValue))
}
```

```text
name: sp
reason: must be finite and at least 0
is ErrInvalidInput: true
is ErrNoValue: false
```

## Number types

- `Float` is the type set `~float32 | ~float64`. All floating arguments and the result of one call have the same type.
- `float64` is double precision. `float32` is single precision. Each function works with both.
- `Gibbs` and `GibbsIce` take the orders of the rates of change as `uint32`.
- `NSquaredProfile` takes slices of `T` and writes into the slices `n2` and `pMid`.
- A function with two results of a physical kind, such as `MeltingIceIntoSeawater`, returns two values of type `T` and then the `error`.

## Accuracy

The Go code takes the same calculation steps as the Rust code of the library. Go results can differ from Rust results in the last bits. The results are not bit-identical.

The tests compare each Go result with a reference value from an independent calculation. A result passes when its error is within a bound of `k * eps * scale`. Here `eps` is the size of the smallest rounding step of the number type, and `scale` and `k` come from the reference row. For the Rust library on the same rows, the largest error was 2.553 of this unit for `float64` and 1.98 for `float32`. This is true for the tested states. It is not a guarantee for every input that the functions accept.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-teos10/blob/main/CHANGELOG.md).

- **Go package 0.1.2.** Install it with `go get ricemath.com/teos10@v0.1.2`. The package has every public function of the Rust crate, the error types and an optional cgo package.
- **Rust crate 0.1.1 (2026-12-08).** The 38 functions are the same as in 0.1.0.
- **Rust crate 0.1.0 (2026-12-08).** First release. It has 38 seawater functions from the TEOS-10 Gibbs function. They work for `f32` and `f64`.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-teos10/issues).

Not in this language: gibbs_u, gibbs_propagate, gibbs_ice_u, gibbs_ice_propagate.

## Technical notes

This part is for maintainers.

### Versions

Each release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.2`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](https://github.com/ricemath/ricemath-teos10/blob/main/go/CHANGELOG.md).

### Documentation

- https://pkg.go.dev/ricemath.com/teos10
- https://github.com/ricemath/ricemath-teos10/blob/HEAD/docs/go.md

### Licence

MIT OR Apache-2.0. See [LICENSE-MIT](https://github.com/ricemath/ricemath-teos10/blob/main/go/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-teos10/blob/main/go/LICENSE-APACHE).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
