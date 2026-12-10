# teos10

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/teos10.svg)](https://pkg.go.dev/ricemath.com/teos10)

Package `teos10` calculates the thermodynamic properties of seawater and ice with the TEOS-10 equations. It is a port of the Rust crate `ricemath-teos10` of the same repository.

## Install

```sh
go get ricemath.com/teos10@latest
```

Use Go 1.24 or later (the `go` line of [go.mod](go.mod)). The package needs no cgo and no other module.

## Example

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

## Functions

Select the precision explicitly, for example `teos10.Rho[float64](35, 10, 1000)`. Every function below is generic over `Float`.

| Function | Description |
|---|---|
| `ChemPotentialWaterT` | Rust `chem_potential_water_t`; result unit: J/g |
| `ChemPotentialRelativeT` | Rust `chem_potential_relative_t`; result unit: J/g |
| `DilutionCoefficientT` | Rust `dilution_coefficient_t`; result unit: J/g |
| `EntropyFromPt` | Rust `entropy_from_pt`; result unit: J/(kg K) |
| `EntropyFromCt` | Rust `entropy_from_ct`; result unit: J/(kg K) |
| `PtFromEntropy` | Rust `pt_from_entropy`; result unit: °C |
| `CtFromEntropy` | Rust `ct_from_entropy`; result unit: °C |
| `PotEnthalpyFromPt` | Rust `pot_enthalpy_from_pt`; result unit: J/kg |
| `CtFromPt` | Rust `ct_from_pt`; result unit: °C |
| `PtFromCt` | Rust `pt_from_ct`; result unit: °C |
| `CtFromT` | Rust `ct_from_t`; result unit: °C |
| `TFromCt` | Rust `t_from_ct`; result unit: °C |
| `CtFirstDerivatives` | Rust `ct_first_derivatives`; result unit: K/(g/kg), K/K |
| `CtFirstDerivativesWrtT` | Rust `ct_first_derivatives_wrt_t`; result unit: K/(g/kg), K/K, K/Pa |
| `PtFirstDerivatives` | Rust `pt_first_derivatives`; result unit: K/(g/kg), K/K |
| `CtFromEnthalpy` | Rust `ct_from_enthalpy`; result unit: °C |
| `Rho` | Rust `rho`; result unit: kg/m³ |
| `RhoT` | Rust `rho_t`; result unit: kg/m³ |
| `RhoIce` | Rust `rho_ice`; result unit: kg/m³ |
| `Specvol` | Rust `specvol`; result unit: m³/kg |
| `SpecvolT` | Rust `specvol_t`; result unit: m³/kg |
| `SpecvolIce` | Rust `specvol_ice`; result unit: m³/kg |
| `Alpha` | Rust `alpha`; result unit: 1/K |
| `AlphaWrtT` | Rust `alpha_wrt_t`; result unit: 1/K |
| `AlphaWrtTIce` | Rust `alpha_wrt_t_ice`; result unit: 1/K |
| `Beta` | Rust `beta`; result unit: kg/g |
| `BetaConstT` | Rust `beta_const_t`; result unit: kg/g |
| `SoundSpeed` | Rust `sound_speed`; result unit: m/s |
| `SoundSpeedT` | Rust `sound_speed_t`; result unit: m/s |
| `SoundSpeedIce` | Rust `sound_speed_ice`; result unit: m/s |
| `Sigma0` | Rust `sigma0`; result unit: kg/m³ |
| `Sigma1` | Rust `sigma1`; result unit: kg/m³ |
| `Sigma2` | Rust `sigma2`; result unit: kg/m³ |
| `Sigma3` | Rust `sigma3`; result unit: kg/m³ |
| `Sigma4` | Rust `sigma4`; result unit: kg/m³ |
| `Enthalpy` | Rust `enthalpy`; result unit: J/kg |
| `InternalEnergy` | Rust `internal_energy`; result unit: J/kg |
| `DynamicEnthalpy` | Rust `dynamic_enthalpy`; result unit: J/kg |
| `Kappa` | Rust `kappa`; result unit: 1/Pa |
| `KappaT` | Rust `kappa_t`; result unit: 1/Pa |
| `KappaConstT` | Rust `kappa_const_t`; result unit: 1/Pa |
| `KappaTIce` | Rust `kappa_t_ice`; result unit: 1/Pa |
| `KappaIce` | Rust `kappa_ice`; result unit: 1/Pa |
| `AlphaOnBeta` | Rust `alpha_on_beta`; result unit: g/(kg K) |
| `SpecvolAnomStandard` | Rust `specvol_anom_standard`; result unit: m³/kg |
| `SaFromRho` | Rust `sa_from_rho`; result unit: g/kg |
| `CtMaxdensity` | Rust `ct_maxdensity`; result unit: °C |
| `EntropyT` | Rust `entropy_t`; result unit: J/(kg K) |
| `CpT` | Rust `cp_t`; result unit: J/(kg K) |
| `EntropyIce` | Rust `entropy_ice`; result unit: J/(kg K) |
| `CpIce` | Rust `cp_ice`; result unit: J/(kg K) |
| `EnthalpyT` | Rust `enthalpy_t`; result unit: J/kg |
| `InternalEnergyT` | Rust `internal_energy_t`; result unit: J/kg |
| `EnthalpyIce` | Rust `enthalpy_ice`; result unit: J/kg |
| `InternalEnergyIce` | Rust `internal_energy_ice`; result unit: J/kg |
| `HelmholtzEnergyIce` | Rust `helmholtz_energy_ice`; result unit: J/kg |
| `ChemPotentialWaterIce` | Rust `chem_potential_water_ice`; result unit: J/kg |
| `TFreezing` | Rust `t_freezing`; result unit: °C |
| `CtFreezing` | Rust `ct_freezing`; result unit: °C |
| `TFreezingDsa` | Rust `t_freezing_dsa`; result unit: K/(g/kg) |
| `TFreezingDp` | Rust `t_freezing_dp`; result unit: K/Pa |
| `LatentheatMelting` | Rust `latentheat_melting`; result unit: J/kg |
| `PotEnthalpyIceFreezing` | Rust `pot_enthalpy_ice_freezing`; result unit: J/kg |
| `SaFreezingFromT` | Rust `sa_freezing_from_t`; result unit: g/kg |
| `SaFreezingFromCt` | Rust `sa_freezing_from_ct`; result unit: g/kg |
| `MeltingIceSaCtRatio` | Rust `melting_ice_sa_ct_ratio`; result unit: g/(kg K) |
| `MeltingIceEquilibriumSaCtRatio` | Rust `melting_ice_equilibrium_sa_ct_ratio`; result unit: g/(kg K) |
| `MeltingIceIntoSeawater` | Rust `melting_ice_into_seawater`; result unit: g/kg, °C |
| `CtFreezingFirstDerivatives` | Rust `ct_freezing_first_derivatives`; result unit: K/(g/kg), K/Pa |
| `PressureFreezingCt` | Rust `pressure_freezing_ct`; result unit: dbar |
| `Gibbs` | Rust `gibbs`; result unit: J/kg / ((g/kg)^ns K^nt Pa^np) |
| `GibbsIce` | Rust `gibbs_ice`; result unit: J/kg / (K^nt Pa^np) |
| `Pt0FromTIce` | Rust `pt0_from_t_ice`; result unit: °C |
| `PtFromTIce` | Rust `pt_from_t_ice`; result unit: °C |
| `TFromPt0Ice` | Rust `t_from_pt0_ice`; result unit: °C |
| `PtFromT` | Rust `pt_from_t`; result unit: °C |
| `Pt0FromT` | Rust `pt0_from_t`; result unit: °C |
| `AdiabaticLapseRateIce` | Rust `adiabatic_lapse_rate_ice`; result unit: K/Pa |
| `PressureCoefficientIce` | Rust `pressure_coefficient_ice`; result unit: Pa/K |
| `SrFromSp` | Rust `sr_from_sp`; result unit: g/kg |
| `SaFromSp` | Rust `sa_from_sp`; result unit: g/kg |
| `SpFromSr` | Rust `sp_from_sr`; result unit: dimensionless |
| `SpFromSa` | Rust `sp_from_sa`; result unit: dimensionless |
| `NSquared` | Rust `n_squared`; result unit: 1/s² |
| `NSquaredProfile` | Rust `n_squared_profile`; result unit: 1/s², dbar |
| `TurnerAngle` | Rust `turner_angle`; result unit: degrees |
| `StabilityRatio` | Rust `stability_ratio`; result unit: dimensionless |
| `TurnerProfile` | Rust `turner_profile`; result unit: degrees, dimensionless, dbar |
| `Grav` | Rust `grav`; result unit: m/s² |
| `Float` | Type set `~float32 \| ~float64` |
| `Version` | Version string |
| `Sso`, `Ups`, `Cp0`, `T0`, `P0`, `DbarToPa` | Numeric constants of type `float64` |

## Errors

A function that can fail returns an error as its last result. Check it before you use the result. The sentinels are `ErrInvalidInput`, `ErrNoValue` and `ErrNoConvergence`. Use `errors.Is` to classify an error. The detail types are `*InvalidInputError` (fields `Name`, `Reason`), `*NoValueError` and `*NoConvergenceError` (field `Reason`). Use `errors.As` to read them.

## Accuracy

The Go code takes the calculation steps of the Rust code. Go results can differ from Rust results in the last bits. They are not bit-identical. The tests hold every replayed result within the tolerance of its fixture row, for the tested fixture states. This is not a guarantee for every accepted input.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.1`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/teos10
- https://github.com/ricemath/ricemath-teos10/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
