# teos10, for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-teos10/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-teos10/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-teos10/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-teos10/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

ricemath-teos10 is a library for people who work with seawater. It turns a few measurements into useful numbers. You give it the salt content, the temperature and the depth of the water. It tells you, for example, how heavy the water is, how fast sound travels in it and at what temperature it freezes.

This page is for Visual Basic (VB.NET) on .NET 10 or newer. There is no separate Visual Basic package: your program calls the assembly `RiceMath.Teos10` of the page [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md). That assembly calls the C library of this project. VBA in Office (Excel macros) is not covered here; for Excel use the page [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md).

## Install

Install the package with:

```sh
dotnet add package RiceMath.Teos10
```

If the registry does not have this version, build it from the source. You need a copy of this repository, the Rust toolchain and the .NET SDK 10 or newer. Run these steps in the folder of the copy:

1. Build the C library:

```sh
cargo build --release -p ricemath-teos10-capi
```

   The library is in `target/release/` (`libricemath_teos10_capi.so` on Linux, `libricemath_teos10_capi.dylib` on macOS, `ricemath_teos10_capi.dll` on Windows).

2. In your Visual Basic project file, add a project reference to the assembly:

```xml
<ItemGroup>
  <ProjectReference Include="path/to/csharp/src/RiceMath.Teos10.csproj" />
</ItemGroup>
```

3. Set the environment variable `RICEMATH_TEOS10_LIB` to the full path of the C library from step 1, then run your program:

```sh
export RICEMATH_TEOS10_LIB=/path/to/target/release/libricemath_teos10_capi.so
```

If the variable is not set, the assembly looks for the library that ships with a package, and then in the system search path. If none works, the error message names `RICEMATH_TEOS10_LIB`.

## Quick start

This program is `vb/example/Program.vb`. It makes a plain call, a call with a standard deviation for each input, a call that gives a note, and a call that is rejected:

```vb
Imports System.Globalization
Imports RiceMath.Teos10

Module Example
    Function R(x As Double) As String
        Return x.ToString("R", CultureInfo.InvariantCulture)
    End Function

    Sub Main()
        ' A plain call: numbers in, one number out.
        Dim plain As Double = Teos10.RhoT(35.0, 10.0, 1000.0)
        Console.WriteLine("plain: " & R(plain))

        ' A call with a standard deviation for each input.
        Dim sure As Result = Teos10.RhoT(New Measured(35.0, 0.1), New Measured(10.0, 0.05), New Measured(1000.0, 1.0))
        Console.WriteLine("uncertain: " & R(sure.Value) & " +/- " & R(sure.StdDev))

        ' A note: an input is near the limit of its range.
        Dim near As Result = Teos10.RhoT(New Measured(0.1, 1.0), Measured.Exact(10.0), Measured.Exact(1000.0))
        Console.WriteLine("note: " & near.Warnings(0))

        ' A rejected input: the exception has the kind and the field.
        Try
            Teos10.RhoT(-1.0, 10.0, 0.0)
        Catch e As Teos10Exception
            Console.WriteLine(e.Kind.ToString() & " in " & e.Field & ": " & e.Reason)
        End Try
    End Sub
End Module
```

Output:

```text
plain: 1031.305621388466
uncertain: 1031.305621388466 +/- 0.07774184587163409
note: near_limit: sa
InvalidInput in sa: must be finite and at least 0
```

Salinity is 35 g/kg, temperature is 10 degrees C and pressure is 1000 dbar. Each function has a `Double` form. Where the library has a `Single` form, an overload takes `Single`. Write `35.0` for a `Double` and `35.0F` for a `Single`.

Use `Option Strict On`. Write `Imports RiceMath.Teos10` at the top of the file.

## Errors

A function that rejects its input throws `Teos10Exception`. Catch it with `Try` and `Catch`. The last line of the output above comes from this code:

```vb
Try
    Teos10.RhoT(-1.0, 10.0, 0.0)
Catch e As Teos10Exception
    Console.WriteLine(e.Kind.ToString() & " in " & e.Field & ": " & e.Reason)
End Try
```

- `Kind`: an `ErrorKind`: `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic`, `UnknownError`, or `InvalidStdDev` and `StdDevUnavailable` for a call with a standard deviation.
- `Position`: the zero-based position of the failed argument, or `Nothing`.
- `Field` and `Reason`: the name of the failed argument and the reason in plain words.

A call that fails does not stop the program. Your code can go on after the `Catch`.

## A result with a standard deviation and its note

A plain call takes numbers and gives a number. The same method name also takes one `Measured` (a value and a standard deviation) for each input, in the same order, and gives a `Result`. `Measured.Exact(x)` is an input with no uncertainty.

- `Result.Value` is the value. It has the same bits as the plain call.
- `Result.StdDev` is the standard deviation of the result. The second output line above shows the value, then `+/-`, then the standard deviation.
- `Result.Gradient` gives the rate of change of the result for each input, in the order of the arguments.
- `Result.Warnings` is the list of notes. When an input plus or minus 2 standard deviations leaves its range, you still get the full result and a note that names the input. The third output line above shows `near_limit: sa`.

A standard deviation that is negative, infinite or NaN throws `Teos10Exception` with the kind `InvalidStdDev`. An output that is unavailable throws with the kind `StdDevUnavailable` when you read `Value`, `StdDev` or `Gradient`; `IsAvailable` tests it first. A value outside the range is an error, as in the plain call.

For inputs that are not independent, call the method with the ending `Propagate`, for example `Teos10.RhoTPropagate(values, stdDevs, corr)`. It takes arrays of `Double` for the values, the standard deviations and the correlation matrix (row by row; leave it out for independent inputs).

## Number types and results

- A function with one result returns a `Double` or a `Single`.
- A function with two or three results returns a `Pair(Of Double)` or a `Triple(Of Double)`. Read `First`, `Second` and `Third`.
- A function for a profile takes arrays (`Double()` or `Single()`) and returns a structure that has arrays. The arrays of a profile must have the same length.
- `Bulk.Call("rho", New Double()() {sa, ct, p}, result, status)` runs a function for a whole column with one call. A bad row has NaN in `result` and its code in `status`.
- Each call has its own memory. Methods are safe to call from more than one thread.

## Functions that are not in Visual Basic

The C library has no function for the propagation of uncertainty of the Rust crate, so `gibbs_u` and `gibbs_propagate` have no method. They are in the Rust crate only.

Not in this language: gibbs_propagate, gibbs_u.

## Table of functions

The table below has one line for each function. The method has the name of the function in Pascal case. The sections after it give the inputs, the result and the cases where the method fails. Each section is the same as on the page [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md), with the Visual Basic signature.

| Method | Visual Basic signature |
| --- | --- |
| SrFromSp | `Teos10.SrFromSp(sp As Double) As Double` |
| SpFromSr | `Teos10.SpFromSr(sr As Double) As Double` |
| SaFromSp | `Teos10.SaFromSp(sp As Double, deltaSa As Double) As Double` |
| SpFromSa | `Teos10.SpFromSa(sa As Double, deltaSa As Double) As Double` |
| PtFromT | `Teos10.PtFromT(sa As Double, t As Double, p As Double, pRef As Double) As Double` |
| Pt0FromT | `Teos10.Pt0FromT(sa As Double, t As Double, p As Double) As Double` |
| RhoT | `Teos10.RhoT(sa As Double, t As Double, p As Double) As Double` |
| SpecvolT | `Teos10.SpecvolT(sa As Double, t As Double, p As Double) As Double` |
| AlphaWrtT | `Teos10.AlphaWrtT(sa As Double, t As Double, p As Double) As Double` |
| BetaConstT | `Teos10.BetaConstT(sa As Double, t As Double, p As Double) As Double` |
| KappaT | `Teos10.KappaT(sa As Double, t As Double, p As Double) As Double` |
| KappaConstT | `Teos10.KappaConstT(sa As Double, t As Double, p As Double) As Double` |
| SoundSpeedT | `Teos10.SoundSpeedT(sa As Double, t As Double, p As Double) As Double` |
| Gibbs | `Teos10.Gibbs(ns As UInteger, nt As UInteger, np As UInteger, sa As Double, t As Double, p As Double) As Double` |
| PotEnthalpyFromPt | `Teos10.PotEnthalpyFromPt(sa As Double, pt As Double) As Double` |
| CtFromPt | `Teos10.CtFromPt(sa As Double, pt As Double) As Double` |
| PtFromCt | `Teos10.PtFromCt(sa As Double, ct As Double) As Double` |
| CtFromT | `Teos10.CtFromT(sa As Double, t As Double, p As Double) As Double` |
| TFromCt | `Teos10.TFromCt(sa As Double, ct As Double, p As Double) As Double` |
| Rho | `Teos10.Rho(sa As Double, ct As Double, p As Double) As Double` |
| Specvol | `Teos10.Specvol(sa As Double, ct As Double, p As Double) As Double` |
| Alpha | `Teos10.Alpha(sa As Double, ct As Double, p As Double) As Double` |
| Beta | `Teos10.Beta(sa As Double, ct As Double, p As Double) As Double` |
| SoundSpeed | `Teos10.SoundSpeed(sa As Double, ct As Double, p As Double) As Double` |
| Sigma0 | `Teos10.Sigma0(sa As Double, ct As Double) As Double` |
| EntropyT | `Teos10.EntropyT(sa As Double, t As Double, p As Double) As Double` |
| EnthalpyT | `Teos10.EnthalpyT(sa As Double, t As Double, p As Double) As Double` |
| InternalEnergyT | `Teos10.InternalEnergyT(sa As Double, t As Double, p As Double) As Double` |
| CpT | `Teos10.CpT(sa As Double, t As Double, p As Double) As Double` |
| ChemPotentialWaterT | `Teos10.ChemPotentialWaterT(sa As Double, t As Double, p As Double) As Double` |
| ChemPotentialRelativeT | `Teos10.ChemPotentialRelativeT(sa As Double, t As Double, p As Double) As Double` |
| DilutionCoefficientT | `Teos10.DilutionCoefficientT(sa As Double, t As Double, p As Double) As Double` |
| TFreezing | `Teos10.TFreezing(sa As Double, p As Double) As Double` |
| CtFreezing | `Teos10.CtFreezing(sa As Double, p As Double) As Double` |
| RhoIce | `Teos10.RhoIce(t As Double, p As Double) As Double` |
| NSquared | `Teos10.NSquared(sa1 As Double, ct1 As Double, p1 As Double, sa2 As Double, ct2 As Double, p2 As Double, grav As Double) As Double` |
| GibbsIce | `Teos10.GibbsIce(nt As UInteger, np As UInteger, t As Double, p As Double) As Double` |
| NSquaredProfile | `Teos10.NSquaredProfile(sa As Double(), ct As Double(), p As Double(), grav As Double) As NSquaredProfile(Of Double)` |
| Coriolis | `Teos10.Coriolis(lat As Double) As Double` |
| GeostrophicVelocity | `Teos10.GeostrophicVelocity(strfA As Double, strfB As Double, distance As Double, lat As Double) As Double` |
| GeoStrfDynHeightTrapz | `Teos10.GeoStrfDynHeightTrapz(sa As Double(), ct As Double(), p As Double(), pRef As Double) As Double()` |
| GeoStrfMontgomeryTrapz | `Teos10.GeoStrfMontgomeryTrapz(sa As Double(), ct As Double(), p As Double(), pRef As Double) As Double()` |
| EntropyFromPt | `Teos10.EntropyFromPt(sa As Double, pt As Double) As Double` |
| PtFromEntropy | `Teos10.PtFromEntropy(sa As Double, entropy As Double) As Double` |
| EntropyFromCt | `Teos10.EntropyFromCt(sa As Double, ct As Double) As Double` |
| CtFromEntropy | `Teos10.CtFromEntropy(sa As Double, entropy As Double) As Double` |
| CtFirstDerivatives | `Teos10.CtFirstDerivatives(sa As Double, pt As Double) As Pair(Of Double)` |
| CtFirstDerivativesWrtT | `Teos10.CtFirstDerivativesWrtT(sa As Double, t As Double, p As Double) As Triple(Of Double)` |
| PtFirstDerivatives | `Teos10.PtFirstDerivatives(sa As Double, ct As Double) As Pair(Of Double)` |
| CtFromEnthalpy | `Teos10.CtFromEnthalpy(sa As Double, h As Double, p As Double) As Double` |
| Sigma1 | `Teos10.Sigma1(sa As Double, ct As Double) As Double` |
| Sigma2 | `Teos10.Sigma2(sa As Double, ct As Double) As Double` |
| Sigma3 | `Teos10.Sigma3(sa As Double, ct As Double) As Double` |
| Sigma4 | `Teos10.Sigma4(sa As Double, ct As Double) As Double` |
| Enthalpy | `Teos10.Enthalpy(sa As Double, ct As Double, p As Double) As Double` |
| InternalEnergy | `Teos10.InternalEnergy(sa As Double, ct As Double, p As Double) As Double` |
| Kappa | `Teos10.Kappa(sa As Double, ct As Double, p As Double) As Double` |
| AlphaOnBeta | `Teos10.AlphaOnBeta(sa As Double, ct As Double, p As Double) As Double` |
| SpecvolAnomStandard | `Teos10.SpecvolAnomStandard(sa As Double, ct As Double, p As Double) As Double` |
| DynamicEnthalpy | `Teos10.DynamicEnthalpy(sa As Double, ct As Double, p As Double) As Double` |
| SaFromRho | `Teos10.SaFromRho(rho As Double, ct As Double, p As Double) As Double` |
| CtMaxdensity | `Teos10.CtMaxdensity(sa As Double, p As Double) As Double` |
| TFreezingDsa | `Teos10.TFreezingDsa(sa As Double, p As Double) As Double` |
| TFreezingDp | `Teos10.TFreezingDp(sa As Double, p As Double) As Double` |
| LatentheatMelting | `Teos10.LatentheatMelting(sa As Double, p As Double) As Double` |
| SaFreezingFromT | `Teos10.SaFreezingFromT(t As Double, p As Double) As Double` |
| MeltingIceSaCtRatio | `Teos10.MeltingIceSaCtRatio(sa As Double, ct As Double, p As Double, tIh As Double) As Double` |
| MeltingIceEquilibriumSaCtRatio | `Teos10.MeltingIceEquilibriumSaCtRatio(sa As Double, p As Double) As Double` |
| MeltingIceIntoSeawater | `Teos10.MeltingIceIntoSeawater(sa As Double, ct As Double, p As Double, wIh As Double, tIh As Double) As Pair(Of Double)` |
| CtFreezingFirstDerivatives | `Teos10.CtFreezingFirstDerivatives(sa As Double, p As Double) As Pair(Of Double)` |
| SaFreezingFromCt | `Teos10.SaFreezingFromCt(ct As Double, p As Double) As Double` |
| FrazilRatiosAdiabatic | `Teos10.FrazilRatiosAdiabatic(sa As Double, p As Double, wIh As Double) As Triple(Of Double)` |
| FrazilProperties | `Teos10.FrazilProperties(saBulk As Double, hBulk As Double, p As Double) As Triple(Of Double)` |
| FrazilPropertiesPotential | `Teos10.FrazilPropertiesPotential(saBulk As Double, hPotBulk As Double, p As Double) As Triple(Of Double)` |
| PressureFreezingCt | `Teos10.PressureFreezingCt(sa As Double, ct As Double) As Double` |
| PotEnthalpyIceFreezing | `Teos10.PotEnthalpyIceFreezing(sa As Double, p As Double) As Double` |
| TurnerAngle | `Teos10.TurnerAngle(sa1 As Double, ct1 As Double, p1 As Double, sa2 As Double, ct2 As Double, p2 As Double) As Double` |
| StabilityRatio | `Teos10.StabilityRatio(sa1 As Double, ct1 As Double, p1 As Double, sa2 As Double, ct2 As Double, p2 As Double) As Double` |
| TurnerProfile | `Teos10.TurnerProfile(sa As Double(), ct As Double(), p As Double()) As TurnerProfile(Of Double)` |
| Grav | `Teos10.Grav(lat As Double, z As Double) As Double` |
| EntropyIce | `Teos10.EntropyIce(t As Double, p As Double) As Double` |
| EnthalpyIce | `Teos10.EnthalpyIce(t As Double, p As Double) As Double` |
| InternalEnergyIce | `Teos10.InternalEnergyIce(t As Double, p As Double) As Double` |
| CpIce | `Teos10.CpIce(t As Double, p As Double) As Double` |
| SpecvolIce | `Teos10.SpecvolIce(t As Double, p As Double) As Double` |
| AlphaWrtTIce | `Teos10.AlphaWrtTIce(t As Double, p As Double) As Double` |
| KappaTIce | `Teos10.KappaTIce(t As Double, p As Double) As Double` |
| Pt0FromTIce | `Teos10.Pt0FromTIce(t As Double, p As Double) As Double` |
| KappaIce | `Teos10.KappaIce(t As Double, p As Double) As Double` |
| SoundSpeedIce | `Teos10.SoundSpeedIce(t As Double, p As Double) As Double` |
| AdiabaticLapseRateIce | `Teos10.AdiabaticLapseRateIce(t As Double, p As Double) As Double` |
| PressureCoefficientIce | `Teos10.PressureCoefficientIce(t As Double, p As Double) As Double` |
| HelmholtzEnergyIce | `Teos10.HelmholtzEnergyIce(t As Double, p As Double) As Double` |
| ChemPotentialWaterIce | `Teos10.ChemPotentialWaterIce(t As Double, p As Double) As Double` |
| PtFromTIce | `Teos10.PtFromTIce(t As Double, p As Double, pRef As Double) As Double` |
| TFromPt0Ice | `Teos10.TFromPt0Ice(pt0 As Double, p As Double) As Double` |
| TFreezingAir | `Teos10.TFreezingAir(sa As Double, p As Double, saturationFraction As Double) As Double` |
| CtFreezingAir | `Teos10.CtFreezingAir(sa As Double, p As Double, saturationFraction As Double) As Double` |

## Functions

### SrFromSp

**In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.

**Result:** Reference Salinity in g/kg.

**It fails when:** `sp` is not a finite number or is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.SrFromSp(sp As Double) As Double`. The overload with `Single` takes and returns `Single`.

### SpFromSr

**In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

**Inputs:**

- `sr`: Reference Salinity in g/kg. Any finite number, 0 or more.

**Result:** Practical Salinity, with no unit.

**It fails when:** `sr` is not a finite number or is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.SpFromSr(sr As Double) As Double`. The overload with `Single` takes and returns `Single`.

### SaFromSp

**In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Absolute Salinity in g/kg.

**It fails when:** `sp` is not a finite number or is below 0; `delta_sa` is not a finite number; the result is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.SaFromSp(sp As Double, deltaSa As Double) As Double`. The overload with `Single` takes and returns `Single`.

### SpFromSa

**In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Practical Salinity, with no unit.

**It fails when:** `sa` is not a finite number or is below 0; `delta_sa` is not a finite number; `sa - delta_sa` is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.SpFromSa(sa As Double, deltaSa As Double) As Double`. The overload with `Single` takes and returns `Single`.

### PtFromT

**In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.
- `p_ref`: reference sea pressure in dbar. Any finite number, 0 or more.

**Result:** Potential temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0, or `p_ref` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Visual Basic:** `Teos10.PtFromT(sa As Double, t As Double, p As Double, pRef As Double) As Double`. The overload with `Single` takes and returns `Single`.

### Pt0FromT

**In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Potential temperature at sea pressure 0, in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Visual Basic:** `Teos10.Pt0FromT(sa As Double, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### RhoT

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.RhoT(sa As Double, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### SpecvolT

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.SpecvolT(sa As Double, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### AlphaWrtT

**In plain words:** Tells you how much the water expands when it gets warmer.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.AlphaWrtT(sa As Double, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### BetaConstT

**In plain words:** Tells you how much the water shrinks when you add salt.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.BetaConstT(sa As Double, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### KappaT

**In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isentropic compressibility in 1/Pa.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.KappaT(sa As Double, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### KappaConstT

**In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isothermal compressibility in 1/Pa.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.KappaConstT(sa As Double, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### SoundSpeedT

**In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.SoundSpeedT(sa As Double, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### Gibbs

**In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

**Inputs:**

- `ns`, `nt`, `np`: how many times to take the rate of change with respect to salinity, temperature and pressure. Whole numbers; `ns + nt + np` is at most 2.
- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy in J/kg, or the chosen rate of change.

**It fails when:** `ns + nt + np` is more than 2; an input is not a finite number; `sa` or `p` is below 0; `sa` is 0 and `ns` is 1 or more; or the result is too large for the number type.

**In Visual Basic:** `Teos10.Gibbs(ns As UInteger, nt As UInteger, np As UInteger, sa As Double, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### PotEnthalpyFromPt

**In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Potential enthalpy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.PotEnthalpyFromPt(sa As Double, pt As Double) As Double`. The overload with `Single` takes and returns `Single`.

### CtFromPt

**In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Conservative Temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.CtFromPt(sa As Double, pt As Double) As Double`. The overload with `Single` takes and returns `Single`.

### PtFromCt

**In plain words:** Changes Conservative Temperature into potential temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Visual Basic:** `Teos10.PtFromCt(sa As Double, ct As Double) As Double`. The overload with `Single` takes and returns `Single`.

### CtFromT

**In plain words:** Changes the temperature that you measure into Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Conservative Temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Visual Basic:** `Teos10.CtFromT(sa As Double, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### TFromCt

**In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** In-situ temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Visual Basic:** `Teos10.TFromCt(sa As Double, ct As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### Rho

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Visual Basic:** `Teos10.Rho(sa As Double, ct As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### Specvol

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Visual Basic:** `Teos10.Specvol(sa As Double, ct As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### Alpha

**In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Visual Basic:** `Teos10.Alpha(sa As Double, ct As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### Beta

**In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Visual Basic:** `Teos10.Beta(sa As Double, ct As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### SoundSpeed

**In plain words:** Tells you how fast sound travels in the water.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Visual Basic:** `Teos10.SoundSpeed(sa As Double, ct As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### Sigma0

**In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential density anomaly in kg/m^3.

**It fails when:** an input is not a finite number, or `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Visual Basic:** `Teos10.Sigma0(sa As Double, ct As Double) As Double`. The overload with `Single` takes and returns `Single`.

### EntropyT

**In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific entropy in J/(kg K).

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.EntropyT(sa As Double, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### EnthalpyT

**In plain words:** Tells you the heat content of the water at its pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific enthalpy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.EnthalpyT(sa As Double, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### InternalEnergyT

**In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific internal energy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.InternalEnergyT(sa As Double, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### CpT

**In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isobaric heat capacity in J/(kg K).

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.CpT(sa As Double, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### ChemPotentialWaterT

**In plain words:** Tells you the chemical potential of the water itself in seawater.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Chemical potential in J/g.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.ChemPotentialWaterT(sa As Double, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### ChemPotentialRelativeT

**In plain words:** Tells you the chemical potential of the salt relative to the water.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Relative chemical potential in J/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.ChemPotentialRelativeT(sa As Double, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### DilutionCoefficientT

**In plain words:** Tells you how the chemical potential of the water changes when you add salt.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Dilution coefficient in J/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.DilutionCoefficientT(sa As Double, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### TFreezing

**In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing temperature in degrees C.

**It fails when:** `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Visual Basic:** `Teos10.TFreezing(sa As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### CtFreezing

**In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing Conservative Temperature in degrees C.

**It fails when:** `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Visual Basic:** `Teos10.CtFreezing(sa As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### RhoIce

**In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

**Inputs:**

- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.RhoIce(t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### NSquared

**In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

**Inputs:**

- `sa1`, `sa2`: Absolute Salinity in g/kg at the upper and the lower point. Finite numbers, more than 0.
- `ct1`, `ct2`: Conservative Temperature in degrees C at the two points. Finite numbers.
- `p1`, `p2`: sea pressure in dbar at the two points. `p1` is 0 or more, and `p2` is more than `p1`.
- `grav`: gravity in m/s^2. A finite number, more than 0.

**Result:** The squared buoyancy frequency in 1/s^2.

**It fails when:** an input is not a finite number, `sa1` or `sa2` is 0 or below, `p1` is below 0, `p2` is not more than `p1`, or `grav` is 0 or below; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Visual Basic:** `Teos10.NSquared(sa1 As Double, ct1 As Double, p1 As Double, sa2 As Double, ct2 As Double, p2 As Double, grav As Double) As Double`. The overload with `Single` takes and returns `Single`.

### GibbsIce

**In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

**Inputs:**

- `nt`, `np`: how many times to take the rate of change with respect to temperature and pressure. Whole numbers; `nt + np` is at most 2.
- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy of ice in J/kg, or the chosen rate of change.

**It fails when:** `nt + np` is more than 2; `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

**In Visual Basic:** `Teos10.GibbsIce(nt As UInteger, np As UInteger, t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### NSquaredProfile

**In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

**Inputs:**

- `sa`, `ct`, `p`: lists with the same length, at least 2, in the units of `n_squared`.
- `grav`: gravity in m/s^2. A finite number, more than 0.
- `n2`, `p_mid`: output lists. Each one has one place less than `sa`.

**Result:** Nothing. It writes the stability of each pair into `n2` and the middle pressure into `p_mid`.

**It fails when:** a list is too short or the lists have different lengths; or one pair fails like `n_squared`. The pairs before the failure stay written.

**In Visual Basic:** `Teos10.NSquaredProfile(sa As Double(), ct As Double(), p As Double(), grav As Double) As NSquaredProfile(Of Double)`. The overload with `Single` takes and returns `Single`.

### Coriolis

**Inputs:**

- `lat`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.Coriolis(lat As Double) As Double`. The overload with `Single` takes and returns `Single`.

### GeostrophicVelocity

**Inputs:**

- `strfA`: input of the function, in the units of the other functions.
- `strfB`: input of the function, in the units of the other functions.
- `distance`: input of the function, in the units of the other functions.
- `lat`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.GeostrophicVelocity(strfA As Double, strfB As Double, distance As Double, lat As Double) As Double`. The overload with `Single` takes and returns `Single`.

### GeoStrfDynHeightTrapz

**Inputs:**

- `pRef`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.GeoStrfDynHeightTrapz(sa As Double(), ct As Double(), p As Double(), pRef As Double) As Double()`. The overload with `Single` takes and returns `Single`.

### GeoStrfMontgomeryTrapz

**Inputs:**

- `pRef`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.GeoStrfMontgomeryTrapz(sa As Double(), ct As Double(), p As Double(), pRef As Double) As Double()`. The overload with `Single` takes and returns `Single`.

### EntropyFromPt

**In plain words:** The specific entropy from potential temperature.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `pt`: potential temperature in degrees C. Finite.
**Result:** J/(kg K).
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.entropy_from_pt(35.0, 10.0)` gives `143.4662072467082`.

**In Visual Basic:** `Teos10.EntropyFromPt(sa As Double, pt As Double) As Double`. The overload with `Single` takes and returns `Single`.

### PtFromEntropy

**In plain words:** The potential temperature from specific entropy.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `entropy`: specific entropy in J/(kg K). Finite.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.pt_from_entropy(35.0, 300.0)` gives `21.316732894017516`.

**In Visual Basic:** `Teos10.PtFromEntropy(sa As Double, entropy As Double) As Double`. The overload with `Single` takes and returns `Single`.

### EntropyFromCt

**In plain words:** The specific entropy from Conservative Temperature.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** J/(kg K).
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.entropy_from_ct(35.0, 10.0)` gives `143.56694012765777`.

**In Visual Basic:** `Teos10.EntropyFromCt(sa As Double, ct As Double) As Double`. The overload with `Single` takes and returns `Single`.

### CtFromEntropy

**In plain words:** The Conservative Temperature from specific entropy.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `entropy`: specific entropy in J/(kg K). Finite.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.ct_from_entropy(35.0, 300.0)` gives `21.316560267327095`.

**In Visual Basic:** `Teos10.CtFromEntropy(sa As Double, entropy As Double) As Double`. The overload with `Single` takes and returns `Single`.

### CtFirstDerivatives

**In plain words:** The two first derivatives of Conservative Temperature with Absolute Salinity and potential temperature.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `pt`: potential temperature in degrees C. Finite.
**Result:** K per (g/kg) and K per K.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.ct_first_derivatives(35.0, 10.0)` gives `(-0.018425761797586742, 0.9997670190831555)`.

**In Visual Basic:** `Teos10.CtFirstDerivatives(sa As Double, pt As Double) As Pair(Of Double)`. The overload with `Single` takes and returns `Single`.

### CtFirstDerivativesWrtT

**In plain words:** The three first derivatives of Conservative Temperature with Absolute Salinity, in-situ temperature and pressure.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** K per (g/kg), K per K and K per Pa.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.ct_first_derivatives_wrt_t(35.0, 10.0, 100.0)` gives `(-0.018554574394478277, 0.9990360999793452, -1.1591780116862879e-08)`.

**In Visual Basic:** `Teos10.CtFirstDerivativesWrtT(sa As Double, t As Double, p As Double) As Triple(Of Double)`. The overload with `Single` takes and returns `Single`.

### PtFirstDerivatives

**In plain words:** The two first derivatives of potential temperature with Absolute Salinity and Conservative Temperature.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** K per (g/kg) and K per K.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.pt_first_derivatives(35.0, 10.0)` gives `(0.018439599145996948, 1.0002320249445085)`.

**In Visual Basic:** `Teos10.PtFirstDerivatives(sa As Double, ct As Double) As Pair(Of Double)`. The overload with `Single` takes and returns `Single`.

### CtFromEnthalpy

**In plain words:** The Conservative Temperature from specific enthalpy.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `h`: specific enthalpy in J/kg. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.ct_from_enthalpy(35.0, 40000.0, 100.0)` gives `9.776469045755055`.

**In Visual Basic:** `Teos10.CtFromEnthalpy(sa As Double, h As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### Sigma1

**In plain words:** The potential density anomaly at 1000 dbar.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** kg/m^3.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.sigma1(35.0, 10.0)` gives `31.281156245312104`.

**In Visual Basic:** `Teos10.Sigma1(sa As Double, ct As Double) As Double`. The overload with `Single` takes and returns `Single`.

### Sigma2

**In plain words:** The potential density anomaly at 2000 dbar.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** kg/m^3.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.sigma2(35.0, 10.0)` gives `35.63890805482765`.

**In Visual Basic:** `Teos10.Sigma2(sa As Double, ct As Double) As Double`. The overload with `Single` takes and returns `Single`.

### Sigma3

**In plain words:** The potential density anomaly at 3000 dbar.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** kg/m^3.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.sigma3(35.0, 10.0)` gives `39.900149512706776`.

**In Visual Basic:** `Teos10.Sigma3(sa As Double, ct As Double) As Double`. The overload with `Single` takes and returns `Single`.

### Sigma4

**In plain words:** The potential density anomaly at 4000 dbar.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** kg/m^3.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.sigma4(35.0, 10.0)` gives `44.067187441569104`.

**In Visual Basic:** `Teos10.Sigma4(sa As Double, ct As Double) As Double`. The overload with `Single` takes and returns `Single`.

### Enthalpy

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.Enthalpy(sa As Double, ct As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### InternalEnergy

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.InternalEnergy(sa As Double, ct As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### Kappa

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.Kappa(sa As Double, ct As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### AlphaOnBeta

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.AlphaOnBeta(sa As Double, ct As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### SpecvolAnomStandard

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.SpecvolAnomStandard(sa As Double, ct As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### DynamicEnthalpy

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.DynamicEnthalpy(sa As Double, ct As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### SaFromRho

**Inputs:**

- `rho`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.SaFromRho(rho As Double, ct As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### CtMaxdensity

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.CtMaxdensity(sa As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### TFreezingDsa

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.TFreezingDsa(sa As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### TFreezingDp

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.TFreezingDp(sa As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### LatentheatMelting

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.LatentheatMelting(sa As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### SaFreezingFromT

**Inputs:**

- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.SaFreezingFromT(t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### MeltingIceSaCtRatio

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.
- `tIh`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.MeltingIceSaCtRatio(sa As Double, ct As Double, p As Double, tIh As Double) As Double`. The overload with `Single` takes and returns `Single`.

### MeltingIceEquilibriumSaCtRatio

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.MeltingIceEquilibriumSaCtRatio(sa As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### MeltingIceIntoSeawater

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.
- `wIh`: input of the function, in the units of the other functions.
- `tIh`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.MeltingIceIntoSeawater(sa As Double, ct As Double, p As Double, wIh As Double, tIh As Double) As Pair(Of Double)`. The overload with `Single` takes and returns `Single`.

### CtFreezingFirstDerivatives

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.CtFreezingFirstDerivatives(sa As Double, p As Double) As Pair(Of Double)`. The overload with `Single` takes and returns `Single`.

### SaFreezingFromCt

**Inputs:**

- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.SaFreezingFromCt(ct As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### FrazilRatiosAdiabatic

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.
- `wIh`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.FrazilRatiosAdiabatic(sa As Double, p As Double, wIh As Double) As Triple(Of Double)`. The overload with `Single` takes and returns `Single`.

### FrazilProperties

**Inputs:**

- `saBulk`: input of the function, in the units of the other functions.
- `hBulk`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.FrazilProperties(saBulk As Double, hBulk As Double, p As Double) As Triple(Of Double)`. The overload with `Single` takes and returns `Single`.

### FrazilPropertiesPotential

**Inputs:**

- `saBulk`: input of the function, in the units of the other functions.
- `hPotBulk`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.FrazilPropertiesPotential(saBulk As Double, hPotBulk As Double, p As Double) As Triple(Of Double)`. The overload with `Single` takes and returns `Single`.

### PressureFreezingCt

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.PressureFreezingCt(sa As Double, ct As Double) As Double`. The overload with `Single` takes and returns `Single`.

### PotEnthalpyIceFreezing

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.PotEnthalpyIceFreezing(sa As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### TurnerAngle

**Inputs:**

- `sa1`: input of the function, in the units of the other functions.
- `ct1`: input of the function, in the units of the other functions.
- `p1`: input of the function, in the units of the other functions.
- `sa2`: input of the function, in the units of the other functions.
- `ct2`: input of the function, in the units of the other functions.
- `p2`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.TurnerAngle(sa1 As Double, ct1 As Double, p1 As Double, sa2 As Double, ct2 As Double, p2 As Double) As Double`. The overload with `Single` takes and returns `Single`.

### StabilityRatio

**Inputs:**

- `sa1`: input of the function, in the units of the other functions.
- `ct1`: input of the function, in the units of the other functions.
- `p1`: input of the function, in the units of the other functions.
- `sa2`: input of the function, in the units of the other functions.
- `ct2`: input of the function, in the units of the other functions.
- `p2`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.StabilityRatio(sa1 As Double, ct1 As Double, p1 As Double, sa2 As Double, ct2 As Double, p2 As Double) As Double`. The overload with `Single` takes and returns `Single`.

### TurnerProfile

**Inputs:**



**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.TurnerProfile(sa As Double(), ct As Double(), p As Double()) As TurnerProfile(Of Double)`. The overload with `Single` takes and returns `Single`.

### Grav

**Inputs:**

- `lat`: input of the function, in the units of the other functions.
- `z`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In Visual Basic:** `Teos10.Grav(lat As Double, z As Double) As Double`. The overload with `Single` takes and returns `Single`.

### EntropyIce

**In plain words:** The specific entropy of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/(kg K).
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.entropy_ice(-10.0, 100.0)` gives `-1297.7754874001123`.

**In Visual Basic:** `Teos10.EntropyIce(t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### EnthalpyIce

**In plain words:** The specific enthalpy of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/kg.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.enthalpy_ice(-10.0, 100.0)` gives `-352914.1648305413`.

**In Visual Basic:** `Teos10.EnthalpyIce(t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### InternalEnergyIce

**In plain words:** The specific internal energy of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/kg.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.internal_energy_ice(-10.0, 100.0)` gives `-354113.5095531509`.

**In Visual Basic:** `Teos10.InternalEnergyIce(t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### CpIce

**In plain words:** The isobaric heat capacity of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/(kg K).
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.cp_ice(-10.0, 100.0)` gives `2022.945436767887`.

**In Visual Basic:** `Teos10.CpIce(t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### SpecvolIce

**In plain words:** The specific volume of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** m^3/kg.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.specvol_ice(-10.0, 100.0)` gives `0.0010890016322244482`.

**In Visual Basic:** `Teos10.SpecvolIce(t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### AlphaWrtTIce

**In plain words:** The thermal expansion coefficient of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** 1/K.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.alpha_wrt_t_ice(-10.0, 100.0)` gives `0.00015471477117556587`.

**In Visual Basic:** `Teos10.AlphaWrtTIce(t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### KappaTIce

**In plain words:** The isothermal compressibility of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** 1/Pa.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.kappa_t_ice(-10.0, 100.0)` gives `1.1595089012802497e-10`.

**In Visual Basic:** `Teos10.KappaTIce(t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### Pt0FromTIce

**In plain words:** The potential temperature of ice at zero sea pressure.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.pt0_from_t_ice(-10.0, 100.0)` gives `-10.021928913819735`.

**In Visual Basic:** `Teos10.Pt0FromTIce(t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### KappaIce

**In plain words:** The isentropic compressibility of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** 1/Pa.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.kappa_ice(-10.0, 100.0)` gives `1.1256001892064586e-10`.

**In Visual Basic:** `Teos10.KappaIce(t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### SoundSpeedIce

**In plain words:** The speed of sound in ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** m/s.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.sound_speed_ice(-10.0, 100.0)` gives `3110.442566570281`.

**In Visual Basic:** `Teos10.SoundSpeedIce(t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### AdiabaticLapseRateIce

**In plain words:** The adiabatic lapse rate of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** K/Pa.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.adiabatic_lapse_rate_ice(-10.0, 100.0)` gives `2.1916919642606466e-08`.

**In Visual Basic:** `Teos10.AdiabaticLapseRateIce(t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### PressureCoefficientIce

**In plain words:** The pressure coefficient of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** Pa/K.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.pressure_coefficient_ice(-10.0, 100.0)` gives `1334312.923382826`.

**In Visual Basic:** `Teos10.PressureCoefficientIce(t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### HelmholtzEnergyIce

**In plain words:** The Helmholtz energy of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/kg.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.helmholtz_energy_ice(-10.0, 100.0)` gives `-12603.89004381138`.

**In Visual Basic:** `Teos10.HelmholtzEnergyIce(t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### ChemPotentialWaterIce

**In plain words:** The chemical potential of water in ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/kg.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.chem_potential_water_ice(-10.0, 100.0)` gives `-11404.54532120179`.

**In Visual Basic:** `Teos10.ChemPotentialWaterIce(t As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### PtFromTIce

**In plain words:** The potential temperature of ice at a reference pressure.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
- `p_ref`: reference sea pressure in dbar. 0 or more.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.pt_from_t_ice(-10.0, 100.0, 0.0)` gives `-10.021928913819735`.

**In Visual Basic:** `Teos10.PtFromTIce(t As Double, p As Double, pRef As Double) As Double`. The overload with `Single` takes and returns `Single`.

### TFromPt0Ice

**In plain words:** The in-situ temperature of ice from its potential temperature at zero sea pressure.

**Inputs:**
- `pt0`: potential temperature at zero sea pressure in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.t_from_pt0_ice(-10.0, 100.0)` gives `-9.978069351425493`.

**In Visual Basic:** `Teos10.TFromPt0Ice(pt0 As Double, p As Double) As Double`. The overload with `Single` takes and returns `Single`.

### TFreezingAir

**In plain words:** Tells you the freezing point of seawater that holds dissolved air. Plain call: `t_freezing_air(sa, p, 1.0)` for fully air-saturated water. With fraction 0 you get `t_freezing`.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. Finite, 0 or more.
- `p`: sea pressure in dbar. Finite, 0 or more.
- `saturation_fraction`: air saturation from 0 (air-free) to 1 (saturated).

**Result:** Freezing temperature in degrees C.

**It fails when:** an input is not finite, `sa` or `p` is below 0, or `saturation_fraction` is outside 0 to 1.

**In Visual Basic:** `Teos10.TFreezingAir(sa As Double, p As Double, saturationFraction As Double) As Double`. The overload with `Single` takes and returns `Single`.

### CtFreezingAir

**In plain words:** The same freezing point as a Conservative Temperature. Plain call: `ct_freezing_air(sa, p, 1.0)`.

**Inputs:** as `t_freezing_air`.

**Result:** Freezing Conservative Temperature in degrees C.

**It fails when:** as `t_freezing_air`.

**In Visual Basic:** `Teos10.CtFreezingAir(sa As Double, p As Double, saturationFraction As Double) As Double`. The overload with `Single` takes and returns `Single`.

## Release notes

- **Visual Basic example and tests (not released yet).** The page has an example that the gate runs, and a test program that replays the reference data from Visual Basic.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
