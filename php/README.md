# teos10, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-teos10/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-teos10/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-teos10/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-teos10/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

<!-- functions:begin -->

| Function | Inputs (unit) | Result (unit) | Other forms |
|---|---|---|---|
| `adiabaticLapseRateIce` | `t` (degrees C), `p` (dbar) | K/Pa | float: `adiabaticLapseRateIceF32`; uncertain: `adiabaticLapseRateIceMeasured`; `adiabaticLapseRateIcePropagate` |
| `alpha` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | Thermal expansion coefficient in 1/K | float: `alphaF32`; uncertain: `alphaMeasured`; `alphaPropagate` |
| `alphaOnBeta` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | see the section of this function | float: `alphaOnBetaF32`; uncertain: `alphaOnBetaMeasured`; `alphaOnBetaPropagate` |
| `alphaWrtT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Thermal expansion coefficient in 1/K | float: `alphaWrtTF32`; uncertain: `alphaWrtTMeasured`; `alphaWrtTPropagate` |
| `alphaWrtTIce` | `t` (degrees C), `p` (dbar) | 1/K | float: `alphaWrtTIceF32`; uncertain: `alphaWrtTIceMeasured`; `alphaWrtTIcePropagate` |
| `beta` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | Haline contraction coefficient in kg/g | float: `betaF32`; uncertain: `betaMeasured`; `betaPropagate` |
| `betaConstT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Haline contraction coefficient in kg/g | float: `betaConstTF32`; uncertain: `betaConstTMeasured`; `betaConstTPropagate` |
| `chemPotentialRelativeT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Relative chemical potential in J/g | float: `chemPotentialRelativeTF32`; uncertain: `chemPotentialRelativeTMeasured`; `chemPotentialRelativeTPropagate` |
| `chemPotentialWaterIce` | `t` (degrees C), `p` (dbar) | J/kg | float: `chemPotentialWaterIceF32`; uncertain: `chemPotentialWaterIceMeasured`; `chemPotentialWaterIcePropagate` |
| `chemPotentialWaterT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Chemical potential in J/g | float: `chemPotentialWaterTF32`; uncertain: `chemPotentialWaterTMeasured`; `chemPotentialWaterTPropagate` |
| `coriolis` | `lat` (degrees) | see the section of this function | float: `coriolisF32`; uncertain: `coriolisMeasured`; `coriolisPropagate` |
| `cpIce` | `t` (degrees C), `p` (dbar) | J/(kg K) | float: `cpIceF32`; uncertain: `cpIceMeasured`; `cpIcePropagate` |
| `cpT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Isobaric heat capacity in J/(kg K) | float: `cpTF32`; uncertain: `cpTMeasured`; `cpTPropagate` |
| `ctFirstDerivatives` | `sa` (g/kg), `pt` (degrees C) | K per (g/kg) and K per K | float: `ctFirstDerivativesF32`; uncertain: `ctFirstDerivativesMeasured`; `ctFirstDerivativesPropagate` |
| `ctFirstDerivativesWrtT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | K per (g/kg), K per K and K per Pa | float: `ctFirstDerivativesWrtTF32`; uncertain: `ctFirstDerivativesWrtTMeasured`; `ctFirstDerivativesWrtTPropagate` |
| `ctFreezing` | `sa` (g/kg), `p` (dbar) | Freezing Conservative Temperature in degrees C | float: `ctFreezingF32`; uncertain: `ctFreezingMeasured`; `ctFreezingPropagate` |
| `ctFreezingAir` | `sa` (g/kg), `p` (dbar), `saturation_fraction` (no unit) | Freezing Conservative Temperature in degrees C | float: `ctFreezingAirF32`; uncertain: `ctFreezingAirMeasured`; `ctFreezingAirPropagate` |
| `ctFreezingFirstDerivatives` | `sa` (g/kg), `p` (dbar) | see the section of this function | float: `ctFreezingFirstDerivativesF32`; uncertain: `ctFreezingFirstDerivativesMeasured`; `ctFreezingFirstDerivativesPropagate` |
| `ctFromEnthalpy` | `sa` (g/kg), `h` (J/kg), `p` (dbar) | degrees C | float: `ctFromEnthalpyF32`; uncertain: `ctFromEnthalpyMeasured`; `ctFromEnthalpyPropagate` |
| `ctFromEntropy` | `sa` (g/kg), `entropy` (J/(kg K)) | degrees C | float: `ctFromEntropyF32`; uncertain: `ctFromEntropyMeasured`; `ctFromEntropyPropagate` |
| `ctFromPt` | `sa` (g/kg), `pt` (degrees C) | Conservative Temperature in degrees C | float: `ctFromPtF32`; uncertain: `ctFromPtMeasured`; `ctFromPtPropagate` |
| `ctFromT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Conservative Temperature in degrees C | float: `ctFromTF32`; uncertain: `ctFromTMeasured`; `ctFromTPropagate` |
| `ctMaxdensity` | `sa` (g/kg), `p` (dbar) | see the section of this function | float: `ctMaxdensityF32`; uncertain: `ctMaxdensityMeasured`; `ctMaxdensityPropagate` |
| `dilutionCoefficientT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Dilution coefficient in J/g | float: `dilutionCoefficientTF32`; uncertain: `dilutionCoefficientTMeasured`; `dilutionCoefficientTPropagate` |
| `dynamicEnthalpy` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | see the section of this function | float: `dynamicEnthalpyF32`; uncertain: `dynamicEnthalpyMeasured`; `dynamicEnthalpyPropagate` |
| `enthalpy` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | see the section of this function | float: `enthalpyF32`; uncertain: `enthalpyMeasured`; `enthalpyPropagate` |
| `enthalpyIce` | `t` (degrees C), `p` (dbar) | J/kg | float: `enthalpyIceF32`; uncertain: `enthalpyIceMeasured`; `enthalpyIcePropagate` |
| `enthalpyT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Specific enthalpy in J/kg | float: `enthalpyTF32`; uncertain: `enthalpyTMeasured`; `enthalpyTPropagate` |
| `entropyFromCt` | `sa` (g/kg), `ct` (degrees C) | J/(kg K) | float: `entropyFromCtF32`; uncertain: `entropyFromCtMeasured`; `entropyFromCtPropagate` |
| `entropyFromPt` | `sa` (g/kg), `pt` (degrees C) | J/(kg K) | float: `entropyFromPtF32`; uncertain: `entropyFromPtMeasured`; `entropyFromPtPropagate` |
| `entropyIce` | `t` (degrees C), `p` (dbar) | J/(kg K) | float: `entropyIceF32`; uncertain: `entropyIceMeasured`; `entropyIcePropagate` |
| `entropyT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Specific entropy in J/(kg K) | float: `entropyTF32`; uncertain: `entropyTMeasured`; `entropyTPropagate` |
| `frazilProperties` | `sa_bulk` (g/kg), `h_bulk` (J/kg), `p` (dbar) | see the section of this function | float: `frazilPropertiesF32`; uncertain: `frazilPropertiesMeasured`; `frazilPropertiesPropagate` |
| `frazilPropertiesPotential` | `sa_bulk` (g/kg), `h_pot_bulk` (J/kg), `p` (dbar) | see the section of this function | float: `frazilPropertiesPotentialF32`; uncertain: `frazilPropertiesPotentialMeasured`; `frazilPropertiesPotentialPropagate` |
| `frazilRatiosAdiabatic` | `sa` (g/kg), `p` (dbar), `w_ih` (kg/kg) | see the section of this function | float: `frazilRatiosAdiabaticF32`; uncertain: `frazilRatiosAdiabaticMeasured`; `frazilRatiosAdiabaticPropagate` |
| `geoStrfDynHeightTrapz` | `sa` (list, g/kg), `ct` (list, degrees C), `p` (list, dbar), `p_ref` (dbar) | see the section of this function | float: `geoStrfDynHeightTrapzF32` |
| `geoStrfMontgomeryTrapz` | `sa` (list, g/kg), `ct` (list, degrees C), `p` (list, dbar), `p_ref` (dbar) | see the section of this function | float: `geoStrfMontgomeryTrapzF32` |
| `geostrophicVelocity` | `strf_a` (no unit), `strf_b` (no unit), `distance` (m), `lat` (degrees) | see the section of this function | float: `geostrophicVelocityF32`; uncertain: `geostrophicVelocityMeasured`; `geostrophicVelocityPropagate` |
| `gibbs` | `ns` (integer order), `nt` (integer order), `np` (integer order), `sa` (g/kg), `t` (degrees C), `p` (dbar) | The Gibbs energy in J/kg, or the chosen rate of change | float: `gibbsF32`; uncertain: `gibbsMeasured`; `gibbsPropagate` |
| `gibbsIce` | `nt` (integer order), `np` (integer order), `t` (degrees C), `p` (dbar) | The Gibbs energy of ice in J/kg, or the chosen rate of change | float: `gibbsIceF32`; uncertain: `gibbsIceMeasured`; `gibbsIcePropagate` |
| `grav` | `lat` (degrees), `z` (m) | see the section of this function | float: `gravF32`; uncertain: `gravMeasured`; `gravPropagate` |
| `helmholtzEnergyIce` | `t` (degrees C), `p` (dbar) | J/kg | float: `helmholtzEnergyIceF32`; uncertain: `helmholtzEnergyIceMeasured`; `helmholtzEnergyIcePropagate` |
| `internalEnergy` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | see the section of this function | float: `internalEnergyF32`; uncertain: `internalEnergyMeasured`; `internalEnergyPropagate` |
| `internalEnergyIce` | `t` (degrees C), `p` (dbar) | J/kg | float: `internalEnergyIceF32`; uncertain: `internalEnergyIceMeasured`; `internalEnergyIcePropagate` |
| `internalEnergyT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Specific internal energy in J/kg | float: `internalEnergyTF32`; uncertain: `internalEnergyTMeasured`; `internalEnergyTPropagate` |
| `kappa` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | see the section of this function | float: `kappaF32`; uncertain: `kappaMeasured`; `kappaPropagate` |
| `kappaConstT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Isothermal compressibility in 1/Pa | float: `kappaConstTF32`; uncertain: `kappaConstTMeasured`; `kappaConstTPropagate` |
| `kappaIce` | `t` (degrees C), `p` (dbar) | 1/Pa | float: `kappaIceF32`; uncertain: `kappaIceMeasured`; `kappaIcePropagate` |
| `kappaT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Isentropic compressibility in 1/Pa | float: `kappaTF32`; uncertain: `kappaTMeasured`; `kappaTPropagate` |
| `kappaTIce` | `t` (degrees C), `p` (dbar) | 1/Pa | float: `kappaTIceF32`; uncertain: `kappaTIceMeasured`; `kappaTIcePropagate` |
| `latentheatMelting` | `sa` (g/kg), `p` (dbar) | see the section of this function | float: `latentheatMeltingF32`; uncertain: `latentheatMeltingMeasured`; `latentheatMeltingPropagate` |
| `meltingIceEquilibriumSaCtRatio` | `sa` (g/kg), `p` (dbar) | see the section of this function | float: `meltingIceEquilibriumSaCtRatioF32`; uncertain: `meltingIceEquilibriumSaCtRatioMeasured`; `meltingIceEquilibriumSaCtRatioPropagate` |
| `meltingIceIntoSeawater` | `sa` (g/kg), `ct` (degrees C), `p` (dbar), `w_ih` (kg/kg), `t_ih` (degrees C) | see the section of this function | float: `meltingIceIntoSeawaterF32`; uncertain: `meltingIceIntoSeawaterMeasured`; `meltingIceIntoSeawaterPropagate` |
| `meltingIceSaCtRatio` | `sa` (g/kg), `ct` (degrees C), `p` (dbar), `t_ih` (degrees C) | see the section of this function | float: `meltingIceSaCtRatioF32`; uncertain: `meltingIceSaCtRatioMeasured`; `meltingIceSaCtRatioPropagate` |
| `nSquared` | `sa1` (g/kg), `ct1` (degrees C), `p1` (dbar), `sa2` (g/kg), `ct2` (degrees C), `p2` (dbar), `grav` (m/s^2) | The squared buoyancy frequency in 1/s^2 | float: `nSquaredF32`; uncertain: `nSquaredMeasured`; `nSquaredPropagate` |
| `nSquaredProfile` | `sa` (list, g/kg), `ct` (list, degrees C), `p` (list, dbar), `grav` (m/s^2) | Nothing. It writes the stability of each pair into `n2` and the middle pressure into `p_mid` | float: `nSquaredProfileF32` |
| `potEnthalpyFromPt` | `sa` (g/kg), `pt` (degrees C) | Potential enthalpy in J/kg | float: `potEnthalpyFromPtF32`; uncertain: `potEnthalpyFromPtMeasured`; `potEnthalpyFromPtPropagate` |
| `potEnthalpyIceFreezing` | `sa` (g/kg), `p` (dbar) | see the section of this function | float: `potEnthalpyIceFreezingF32`; uncertain: `potEnthalpyIceFreezingMeasured`; `potEnthalpyIceFreezingPropagate` |
| `pressureCoefficientIce` | `t` (degrees C), `p` (dbar) | Pa/K | float: `pressureCoefficientIceF32`; uncertain: `pressureCoefficientIceMeasured`; `pressureCoefficientIcePropagate` |
| `pressureFreezingCt` | `sa` (g/kg), `ct` (degrees C) | see the section of this function | float: `pressureFreezingCtF32`; uncertain: `pressureFreezingCtMeasured`; `pressureFreezingCtPropagate` |
| `pt0FromT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Potential temperature at sea pressure 0, in degrees C | float: `pt0FromTF32`; uncertain: `pt0FromTMeasured`; `pt0FromTPropagate` |
| `pt0FromTIce` | `t` (degrees C), `p` (dbar) | degrees C | float: `pt0FromTIceF32`; uncertain: `pt0FromTIceMeasured`; `pt0FromTIcePropagate` |
| `ptFirstDerivatives` | `sa` (g/kg), `ct` (degrees C) | K per (g/kg) and K per K | float: `ptFirstDerivativesF32`; uncertain: `ptFirstDerivativesMeasured`; `ptFirstDerivativesPropagate` |
| `ptFromCt` | `sa` (g/kg), `ct` (degrees C) | Potential temperature in degrees C | float: `ptFromCtF32`; uncertain: `ptFromCtMeasured`; `ptFromCtPropagate` |
| `ptFromEntropy` | `sa` (g/kg), `entropy` (J/(kg K)) | degrees C | float: `ptFromEntropyF32`; uncertain: `ptFromEntropyMeasured`; `ptFromEntropyPropagate` |
| `ptFromT` | `sa` (g/kg), `t` (degrees C), `p` (dbar), `p_ref` (dbar) | Potential temperature in degrees C | float: `ptFromTF32`; uncertain: `ptFromTMeasured`; `ptFromTPropagate` |
| `ptFromTIce` | `t` (degrees C), `p` (dbar), `p_ref` (dbar) | degrees C | float: `ptFromTIceF32`; uncertain: `ptFromTIceMeasured`; `ptFromTIcePropagate` |
| `rho` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | Density in kg/m^3 | float: `rhoF32`; uncertain: `rhoMeasured`; `rhoPropagate` |
| `rhoIce` | `t` (degrees C), `p` (dbar) | Density in kg/m^3 | float: `rhoIceF32`; uncertain: `rhoIceMeasured`; `rhoIcePropagate` |
| `rhoT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Density in kg/m^3 | float: `rhoTF32`; uncertain: `rhoTMeasured`; `rhoTPropagate` |
| `saFreezingFromCt` | `ct` (degrees C), `p` (dbar) | see the section of this function | float: `saFreezingFromCtF32`; uncertain: `saFreezingFromCtMeasured`; `saFreezingFromCtPropagate` |
| `saFreezingFromT` | `t` (degrees C), `p` (dbar) | see the section of this function | float: `saFreezingFromTF32`; uncertain: `saFreezingFromTMeasured`; `saFreezingFromTPropagate` |
| `saFromRho` | `rho` (kg/m^3), `ct` (degrees C), `p` (dbar) | see the section of this function | float: `saFromRhoF32`; uncertain: `saFromRhoMeasured`; `saFromRhoPropagate` |
| `saFromSp` | `sp` (no unit), `delta_sa` (g/kg) | Absolute Salinity in g/kg | float: `saFromSpF32`; uncertain: `saFromSpMeasured`; `saFromSpPropagate` |
| `sigma0` | `sa` (g/kg), `ct` (degrees C) | Potential density anomaly in kg/m^3 | float: `sigma0F32`; uncertain: `sigma0Measured`; `sigma0Propagate` |
| `sigma1` | `sa` (g/kg), `ct` (degrees C) | kg/m^3 | float: `sigma1F32`; uncertain: `sigma1Measured`; `sigma1Propagate` |
| `sigma2` | `sa` (g/kg), `ct` (degrees C) | kg/m^3 | float: `sigma2F32`; uncertain: `sigma2Measured`; `sigma2Propagate` |
| `sigma3` | `sa` (g/kg), `ct` (degrees C) | kg/m^3 | float: `sigma3F32`; uncertain: `sigma3Measured`; `sigma3Propagate` |
| `sigma4` | `sa` (g/kg), `ct` (degrees C) | kg/m^3 | float: `sigma4F32`; uncertain: `sigma4Measured`; `sigma4Propagate` |
| `soundSpeed` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | Sound speed in m/s | float: `soundSpeedF32`; uncertain: `soundSpeedMeasured`; `soundSpeedPropagate` |
| `soundSpeedIce` | `t` (degrees C), `p` (dbar) | m/s | float: `soundSpeedIceF32`; uncertain: `soundSpeedIceMeasured`; `soundSpeedIcePropagate` |
| `soundSpeedT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Sound speed in m/s | float: `soundSpeedTF32`; uncertain: `soundSpeedTMeasured`; `soundSpeedTPropagate` |
| `spFromSa` | `sa` (g/kg), `delta_sa` (g/kg) | Practical Salinity, with no unit | float: `spFromSaF32`; uncertain: `spFromSaMeasured`; `spFromSaPropagate` |
| `spFromSr` | `sr` (g/kg) | Practical Salinity, with no unit | float: `spFromSrF32`; uncertain: `spFromSrMeasured`; `spFromSrPropagate` |
| `specvol` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | Specific volume in m^3/kg | float: `specvolF32`; uncertain: `specvolMeasured`; `specvolPropagate` |
| `specvolAnomStandard` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | see the section of this function | float: `specvolAnomStandardF32`; uncertain: `specvolAnomStandardMeasured`; `specvolAnomStandardPropagate` |
| `specvolIce` | `t` (degrees C), `p` (dbar) | m^3/kg | float: `specvolIceF32`; uncertain: `specvolIceMeasured`; `specvolIcePropagate` |
| `specvolT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Specific volume in m^3/kg | float: `specvolTF32`; uncertain: `specvolTMeasured`; `specvolTPropagate` |
| `srFromSp` | `sp` (no unit) | Reference Salinity in g/kg | float: `srFromSpF32`; uncertain: `srFromSpMeasured`; `srFromSpPropagate` |
| `stabilityRatio` | `sa1` (g/kg), `ct1` (degrees C), `p1` (dbar), `sa2` (g/kg), `ct2` (degrees C), `p2` (dbar) | see the section of this function | float: `stabilityRatioF32`; uncertain: `stabilityRatioMeasured`; `stabilityRatioPropagate` |
| `tFreezing` | `sa` (g/kg), `p` (dbar) | Freezing temperature in degrees C | float: `tFreezingF32`; uncertain: `tFreezingMeasured`; `tFreezingPropagate` |
| `tFreezingAir` | `sa` (g/kg), `p` (dbar), `saturation_fraction` (no unit) | Freezing temperature in degrees C | float: `tFreezingAirF32`; uncertain: `tFreezingAirMeasured`; `tFreezingAirPropagate` |
| `tFreezingDp` | `sa` (g/kg), `p` (dbar) | see the section of this function | float: `tFreezingDpF32`; uncertain: `tFreezingDpMeasured`; `tFreezingDpPropagate` |
| `tFreezingDsa` | `sa` (g/kg), `p` (dbar) | see the section of this function | float: `tFreezingDsaF32`; uncertain: `tFreezingDsaMeasured`; `tFreezingDsaPropagate` |
| `tFromCt` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | In-situ temperature in degrees C | float: `tFromCtF32`; uncertain: `tFromCtMeasured`; `tFromCtPropagate` |
| `tFromPt0Ice` | `pt0` (degrees C), `p` (dbar) | degrees C | float: `tFromPt0IceF32`; uncertain: `tFromPt0IceMeasured`; `tFromPt0IcePropagate` |
| `turnerAngle` | `sa1` (g/kg), `ct1` (degrees C), `p1` (dbar), `sa2` (g/kg), `ct2` (degrees C), `p2` (dbar) | see the section of this function | float: `turnerAngleF32`; uncertain: `turnerAngleMeasured`; `turnerAnglePropagate` |
| `turnerProfile` | `sa` (list, g/kg), `ct` (list, degrees C), `p` (list, dbar) | see the section of this function | float: `turnerProfileF32` |

### adiabaticLapseRateIce

`Teos10::adiabaticLapseRateIce(float $t, float $p)`

**In plain words:** The adiabatic lapse rate of ice.

### alpha

`Teos10::alpha(float $sa, float $ct, float $p)`

**In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

### alphaWrtT

`Teos10::alphaWrtT(float $sa, float $t, float $p)`

**In plain words:** Tells you how much the water expands when it gets warmer.

### alphaWrtTIce

`Teos10::alphaWrtTIce(float $t, float $p)`

**In plain words:** The thermal expansion coefficient of ice.

### beta

`Teos10::beta(float $sa, float $ct, float $p)`

**In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

### betaConstT

`Teos10::betaConstT(float $sa, float $t, float $p)`

**In plain words:** Tells you how much the water shrinks when you add salt.

### chemPotentialRelativeT

`Teos10::chemPotentialRelativeT(float $sa, float $t, float $p)`

**In plain words:** Tells you the chemical potential of the salt relative to the water.

### chemPotentialWaterIce

`Teos10::chemPotentialWaterIce(float $t, float $p)`

**In plain words:** The chemical potential of water in ice.

### chemPotentialWaterT

`Teos10::chemPotentialWaterT(float $sa, float $t, float $p)`

**In plain words:** Tells you the chemical potential of the water itself in seawater.

### cpIce

`Teos10::cpIce(float $t, float $p)`

**In plain words:** The isobaric heat capacity of ice.

### cpT

`Teos10::cpT(float $sa, float $t, float $p)`

**In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

### ctFirstDerivatives

`Teos10::ctFirstDerivatives(float $sa, float $pt)`

**In plain words:** The two first derivatives of Conservative Temperature with Absolute Salinity and potential temperature.

### ctFirstDerivativesWrtT

`Teos10::ctFirstDerivativesWrtT(float $sa, float $t, float $p)`

**In plain words:** The three first derivatives of Conservative Temperature with Absolute Salinity, in-situ temperature and pressure.

### ctFreezing

`Teos10::ctFreezing(float $sa, float $p)`

**In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

### ctFreezingAir

`Teos10::ctFreezingAir(float $sa, float $p, float $saturation_fraction)`

**In plain words:** The same freezing point as a Conservative Temperature. Plain call: `ct_freezing_air(sa, p, 1.0)`.

### ctFromEnthalpy

`Teos10::ctFromEnthalpy(float $sa, float $h, float $p)`

**In plain words:** The Conservative Temperature from specific enthalpy.

### ctFromEntropy

`Teos10::ctFromEntropy(float $sa, float $entropy)`

**In plain words:** The Conservative Temperature from specific entropy.

### ctFromPt

`Teos10::ctFromPt(float $sa, float $pt)`

**In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

### ctFromT

`Teos10::ctFromT(float $sa, float $t, float $p)`

**In plain words:** Changes the temperature that you measure into Conservative Temperature.

### dilutionCoefficientT

`Teos10::dilutionCoefficientT(float $sa, float $t, float $p)`

**In plain words:** Tells you how the chemical potential of the water changes when you add salt.

### enthalpyIce

`Teos10::enthalpyIce(float $t, float $p)`

**In plain words:** The specific enthalpy of ice.

### enthalpyT

`Teos10::enthalpyT(float $sa, float $t, float $p)`

**In plain words:** Tells you the heat content of the water at its pressure.

### entropyFromCt

`Teos10::entropyFromCt(float $sa, float $ct)`

**In plain words:** The specific entropy from Conservative Temperature.

### entropyFromPt

`Teos10::entropyFromPt(float $sa, float $pt)`

**In plain words:** The specific entropy from potential temperature.

### entropyIce

`Teos10::entropyIce(float $t, float $p)`

**In plain words:** The specific entropy of ice.

### entropyT

`Teos10::entropyT(float $sa, float $t, float $p)`

**In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

### gibbs

`Teos10::gibbs(int $ns, int $nt, int $np, float $sa, float $t, float $p)`

**In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

### gibbsIce

`Teos10::gibbsIce(int $nt, int $np, float $t, float $p)`

**In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

### helmholtzEnergyIce

`Teos10::helmholtzEnergyIce(float $t, float $p)`

**In plain words:** The Helmholtz energy of ice.

### internalEnergyIce

`Teos10::internalEnergyIce(float $t, float $p)`

**In plain words:** The specific internal energy of ice.

### internalEnergyT

`Teos10::internalEnergyT(float $sa, float $t, float $p)`

**In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

### kappaConstT

`Teos10::kappaConstT(float $sa, float $t, float $p)`

**In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

### kappaIce

`Teos10::kappaIce(float $t, float $p)`

**In plain words:** The isentropic compressibility of ice.

### kappaT

`Teos10::kappaT(float $sa, float $t, float $p)`

**In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

### kappaTIce

`Teos10::kappaTIce(float $t, float $p)`

**In plain words:** The isothermal compressibility of ice.

### nSquared

`Teos10::nSquared(float $sa1, float $ct1, float $p1, float $sa2, float $ct2, float $p2, float $grav)`

**In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

### nSquaredProfile

`Teos10::nSquaredProfile(array $sa, array $ct, array $p, float $grav)`

**In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

### potEnthalpyFromPt

`Teos10::potEnthalpyFromPt(float $sa, float $pt)`

**In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

### pressureCoefficientIce

`Teos10::pressureCoefficientIce(float $t, float $p)`

**In plain words:** The pressure coefficient of ice.

### pt0FromT

`Teos10::pt0FromT(float $sa, float $t, float $p)`

**In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

### pt0FromTIce

`Teos10::pt0FromTIce(float $t, float $p)`

**In plain words:** The potential temperature of ice at zero sea pressure.

### ptFirstDerivatives

`Teos10::ptFirstDerivatives(float $sa, float $ct)`

**In plain words:** The two first derivatives of potential temperature with Absolute Salinity and Conservative Temperature.

### ptFromCt

`Teos10::ptFromCt(float $sa, float $ct)`

**In plain words:** Changes Conservative Temperature into potential temperature.

### ptFromEntropy

`Teos10::ptFromEntropy(float $sa, float $entropy)`

**In plain words:** The potential temperature from specific entropy.

### ptFromT

`Teos10::ptFromT(float $sa, float $t, float $p, float $p_ref)`

**In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

### ptFromTIce

`Teos10::ptFromTIce(float $t, float $p, float $p_ref)`

**In plain words:** The potential temperature of ice at a reference pressure.

### rho

`Teos10::rho(float $sa, float $ct, float $p)`

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

### rhoIce

`Teos10::rhoIce(float $t, float $p)`

**In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

### rhoT

`Teos10::rhoT(float $sa, float $t, float $p)`

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

### saFromSp

`Teos10::saFromSp(float $sp, float $delta_sa)`

**In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

### sigma0

`Teos10::sigma0(float $sa, float $ct)`

**In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

### sigma1

`Teos10::sigma1(float $sa, float $ct)`

**In plain words:** The potential density anomaly at 1000 dbar.

### sigma2

`Teos10::sigma2(float $sa, float $ct)`

**In plain words:** The potential density anomaly at 2000 dbar.

### sigma3

`Teos10::sigma3(float $sa, float $ct)`

**In plain words:** The potential density anomaly at 3000 dbar.

### sigma4

`Teos10::sigma4(float $sa, float $ct)`

**In plain words:** The potential density anomaly at 4000 dbar.

### soundSpeed

`Teos10::soundSpeed(float $sa, float $ct, float $p)`

**In plain words:** Tells you how fast sound travels in the water.

### soundSpeedIce

`Teos10::soundSpeedIce(float $t, float $p)`

**In plain words:** The speed of sound in ice.

### soundSpeedT

`Teos10::soundSpeedT(float $sa, float $t, float $p)`

**In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

### spFromSa

`Teos10::spFromSa(float $sa, float $delta_sa)`

**In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

### spFromSr

`Teos10::spFromSr(float $sr)`

**In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

### specvol

`Teos10::specvol(float $sa, float $ct, float $p)`

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

### specvolIce

`Teos10::specvolIce(float $t, float $p)`

**In plain words:** The specific volume of ice.

### specvolT

`Teos10::specvolT(float $sa, float $t, float $p)`

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

### srFromSp

`Teos10::srFromSp(float $sp)`

**In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

### tFreezing

`Teos10::tFreezing(float $sa, float $p)`

**In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

### tFreezingAir

`Teos10::tFreezingAir(float $sa, float $p, float $saturation_fraction)`

**In plain words:** Tells you the freezing point of seawater that holds dissolved air. Plain call: `t_freezing_air(sa, p, 1.0)` for fully air-saturated water. With fraction 0 you get `t_freezing`.

### tFromCt

`Teos10::tFromCt(float $sa, float $ct, float $p)`

**In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

### tFromPt0Ice

`Teos10::tFromPt0Ice(float $pt0, float $p)`

**In plain words:** The in-situ temperature of ice from its potential temperature at zero sea pressure.

### gibbsPropagate (`gibbs_propagate`)

**In plain words:** Gives the Gibbs energy of seawater, the spread of the result and the full gradient, from arrays of values and standard deviations.

### gibbsMeasured (`gibbs_u`)

**In plain words:** Gives the Gibbs energy of seawater for inputs that come with a spread, and gives the spread of the result. Use it when each input is a measured number.

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
