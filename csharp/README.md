# teos10, for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-teos10/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-teos10/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-teos10/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-teos10/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

ricemath-teos10 is a library for people who work with seawater. It turns a few measurements into useful numbers. You give it the salt content, the temperature and the depth of the water. It tells you, for example, how heavy the water is, how fast sound travels in it and at what temperature it freezes.

This page is for the assembly `RiceMath.Teos10`. It targets .NET 10 and has no other package. It calls the C library of this project through `LibraryImport`. It works from C#, F# and Visual Basic.

## Install

The package is not on NuGet yet.

Until then, build it from the source. You need a copy of this repository, the Rust toolchain and the .NET SDK. Run these steps in the folder of the copy:

1. Build the C library:

```sh
cargo build --release -p ricemath-teos10-capi
```

   The library is in `target/release/` (`libricemath_teos10_capi.so` on Linux, `libricemath_teos10_capi.dylib` on macOS, `ricemath_teos10_capi.dll` on Windows).

2. Build the assembly:

```sh
dotnet build csharp/src/RiceMath.Teos10.csproj -c Release
```

3. In your own project, add a reference to the project file:

```sh
dotnet add reference path/to/csharp/src/RiceMath.Teos10.csproj
```

4. Set the environment variable `RICEMATH_TEOS10_LIB` to the full path of the C library from step 1, then run your program:

```sh
export RICEMATH_TEOS10_LIB=/path/to/target/release/libricemath_teos10_capi.so
```

If you prefer, you can reference the built assembly instead of the project:

```xml
<ItemGroup>
  <Reference Include="RiceMath.Teos10">
    <HintPath>path/to/RiceMath.Teos10.dll</HintPath>
  </Reference>
</ItemGroup>
```

When the package is on NuGet, this command installs it:

```sh
dotnet add package RiceMath.Teos10
```

To build and test the package yourself, build the C library, then run `bash csharp/pack.sh`. It packs the library of this platform into `target/csharp/pkg` and replays the reference test values against that package (the `readme-example` test runs the example of this page). This project only builds and tests the package; the upload is done elsewhere.

The package has the C library in `runtimes/<rid>/native/` for these platforms: linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. It has no library for win-arm64, because no workflow of this project builds that platform. On win-arm64 build the C library yourself and set `RICEMATH_TEOS10_LIB` (see below).

The assembly needs the C library `ricemath_teos10_capi` (`libricemath_teos10_capi.so` on Linux, `libricemath_teos10_capi.dylib` on macOS, `ricemath_teos10_capi.dll` on Windows). The loader looks in this order:

1. The file named by the environment variable `RICEMATH_TEOS10_LIB`.
2. The library that ships with the package.
3. The system search path.

If none works, the error message names `RICEMATH_TEOS10_LIB` and the file name it expected.

## Quick start

This program calls `RhoT` and prints the result:

```csharp
using RiceMath.Teos10;

double rho = Teos10.RhoT(35.0, 10.0, 1000.0);
Console.WriteLine($"density: {rho.ToString("R", System.Globalization.CultureInfo.InvariantCulture)} kg/m^3");
```

Output:

```text
density: 1031.305621388466 kg/m^3
```

Salinity is 35 g/kg, temperature is 10 degrees C and pressure is 1000 dbar.

Each function has a `double` form. Where the library has an f32 form, an overload takes `float`. Write `35.0` for a double and `35.0f` for a float.

### F#

```fsharp
open RiceMath.Teos10

let rho = Teos10.RhoT(35.0, 10.0, 1000.0)
printfn "density: %s kg/m^3" (rho.ToString("R", System.Globalization.CultureInfo.InvariantCulture))
```

### Visual Basic

```vb
Imports RiceMath.Teos10

Module Example
    Sub Main()
        Dim rho As Double = Teos10.RhoT(35.0, 10.0, 1000.0)
        Console.WriteLine("density: " & rho.ToString("R", System.Globalization.CultureInfo.InvariantCulture) & " kg/m^3")
    End Sub
End Module
```

Both programs print the same line as the C# program.

## Errors

A function that rejects its input throws `Teos10Exception`. Read it like this:

```csharp
using RiceMath.Teos10;

try
{
    Teos10.RhoT(-1.0, 10.0, 0.0);
}
catch (Teos10Exception e)
{
    Console.WriteLine($"{e.Kind} in {e.Field}: {e.Reason}");
}
```

Output:

```text
InvalidInput in sa: must be finite and at least 0
```

- `Kind`: an `ErrorKind`: `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`.
- `Position`: the zero-based position of the failed argument, or null.
- `Field` and `Reason`: the name of the failed argument and the reason in plain words.
- `Expected`, `Found`, `Index`, `ExpectedValue`, `FoundValue`: extra numbers, or null when the library gave none.

A call that fails does not stop the program. The assembly never gives a status code to the caller.

## Number types and results

- A function with one result returns a `double` or a `float`.
- A function with two or three results returns a `Pair<T>` or a `Triple<T>` (a `readonly record struct`).
- A function for a profile takes `ReadOnlySpan<double>` or `ReadOnlySpan<float>` and returns arrays. The spans of a profile must have the same length.
- The library has no callback function, so no method takes a delegate.
- Each call has its own memory. Methods are safe to call from more than one thread.

## Functions that are not in C#

The C library has no function for the propagation of uncertainty, so `gibbs_u` and `gibbs_propagate` have no C# method. They are in the Rust crate only.

The status-code helpers `rm_teos10_error_kind` and `rm_teos10_error_kind_name` of the C library have no method either. The assembly turns a status code into `Teos10Exception` and never gives a code back, so there is nothing to decode.

Not in this language: gibbs_propagate, gibbs_u, gibbs_ice_u, gibbs_ice_propagate.

## Functions


### SrFromSp

**In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.

**Result:** Reference Salinity in g/kg.

**It fails when:** `sp` is not a finite number or is below 0; or the result is too large for the number type.

**In C#:** `Teos10.SrFromSp(double sp)` returns `double`. The overload with `float` takes and returns `float`.

### SpFromSr

**In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

**Inputs:**

- `sr`: Reference Salinity in g/kg. Any finite number, 0 or more.

**Result:** Practical Salinity, with no unit.

**It fails when:** `sr` is not a finite number or is below 0; or the result is too large for the number type.

**In C#:** `Teos10.SpFromSr(double sr)` returns `double`. The overload with `float` takes and returns `float`.

### SaFromSp

**In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Absolute Salinity in g/kg.

**It fails when:** `sp` is not a finite number or is below 0; `delta_sa` is not a finite number; the result is below 0; or the result is too large for the number type.

**In C#:** `Teos10.SaFromSp(double sp, double deltaSa)` returns `double`. The overload with `float` takes and returns `float`.

### SpFromSa

**In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Practical Salinity, with no unit.

**It fails when:** `sa` is not a finite number or is below 0; `delta_sa` is not a finite number; `sa - delta_sa` is below 0; or the result is too large for the number type.

**In C#:** `Teos10.SpFromSa(double sa, double deltaSa)` returns `double`. The overload with `float` takes and returns `float`.

### PtFromT

**In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.
- `p_ref`: reference sea pressure in dbar. Any finite number, 0 or more.

**Result:** Potential temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0, or `p_ref` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In C#:** `Teos10.PtFromT(double sa, double t, double p, double pRef)` returns `double`. The overload with `float` takes and returns `float`.

### Pt0FromT

**In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Potential temperature at sea pressure 0, in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In C#:** `Teos10.Pt0FromT(double sa, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### RhoT

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In C#:** `Teos10.RhoT(double sa, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### SpecvolT

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In C#:** `Teos10.SpecvolT(double sa, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### AlphaWrtT

**In plain words:** Tells you how much the water expands when it gets warmer.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In C#:** `Teos10.AlphaWrtT(double sa, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### BetaConstT

**In plain words:** Tells you how much the water shrinks when you add salt.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In C#:** `Teos10.BetaConstT(double sa, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### KappaT

**In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isentropic compressibility in 1/Pa.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In C#:** `Teos10.KappaT(double sa, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### KappaConstT

**In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isothermal compressibility in 1/Pa.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In C#:** `Teos10.KappaConstT(double sa, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### SoundSpeedT

**In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In C#:** `Teos10.SoundSpeedT(double sa, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### Gibbs

**In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

**Inputs:**

- `ns`, `nt`, `np`: how many times to take the rate of change with respect to salinity, temperature and pressure. Whole numbers; `ns + nt + np` is at most 2.
- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy in J/kg, or the chosen rate of change.

**It fails when:** `ns + nt + np` is more than 2; an input is not a finite number; `sa` or `p` is below 0; `sa` is 0 and `ns` is 1 or more; or the result is too large for the number type.

**In C#:** `Teos10.Gibbs(uint ns, uint nt, uint np, double sa, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### PotEnthalpyFromPt

**In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Potential enthalpy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

**In C#:** `Teos10.PotEnthalpyFromPt(double sa, double pt)` returns `double`. The overload with `float` takes and returns `float`.

### CtFromPt

**In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Conservative Temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

**In C#:** `Teos10.CtFromPt(double sa, double pt)` returns `double`. The overload with `float` takes and returns `float`.

### PtFromCt

**In plain words:** Changes Conservative Temperature into potential temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In C#:** `Teos10.PtFromCt(double sa, double ct)` returns `double`. The overload with `float` takes and returns `float`.

### CtFromT

**In plain words:** Changes the temperature that you measure into Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Conservative Temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In C#:** `Teos10.CtFromT(double sa, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### TFromCt

**In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** In-situ temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In C#:** `Teos10.TFromCt(double sa, double ct, double p)` returns `double`. The overload with `float` takes and returns `float`.

### Rho

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In C#:** `Teos10.Rho(double sa, double ct, double p)` returns `double`. The overload with `float` takes and returns `float`.

### Specvol

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In C#:** `Teos10.Specvol(double sa, double ct, double p)` returns `double`. The overload with `float` takes and returns `float`.

### Alpha

**In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In C#:** `Teos10.Alpha(double sa, double ct, double p)` returns `double`. The overload with `float` takes and returns `float`.

### Beta

**In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In C#:** `Teos10.Beta(double sa, double ct, double p)` returns `double`. The overload with `float` takes and returns `float`.

### SoundSpeed

**In plain words:** Tells you how fast sound travels in the water.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In C#:** `Teos10.SoundSpeed(double sa, double ct, double p)` returns `double`. The overload with `float` takes and returns `float`.

### Sigma0

**In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential density anomaly in kg/m^3.

**It fails when:** an input is not a finite number, or `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In C#:** `Teos10.Sigma0(double sa, double ct)` returns `double`. The overload with `float` takes and returns `float`.

### EntropyT

**In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific entropy in J/(kg K).

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In C#:** `Teos10.EntropyT(double sa, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### EnthalpyT

**In plain words:** Tells you the heat content of the water at its pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific enthalpy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In C#:** `Teos10.EnthalpyT(double sa, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### InternalEnergyT

**In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific internal energy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In C#:** `Teos10.InternalEnergyT(double sa, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### CpT

**In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isobaric heat capacity in J/(kg K).

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In C#:** `Teos10.CpT(double sa, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### ChemPotentialWaterT

**In plain words:** Tells you the chemical potential of the water itself in seawater.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Chemical potential in J/g.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In C#:** `Teos10.ChemPotentialWaterT(double sa, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### ChemPotentialRelativeT

**In plain words:** Tells you the chemical potential of the salt relative to the water.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Relative chemical potential in J/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

**In C#:** `Teos10.ChemPotentialRelativeT(double sa, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### DilutionCoefficientT

**In plain words:** Tells you how the chemical potential of the water changes when you add salt.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Dilution coefficient in J/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

**In C#:** `Teos10.DilutionCoefficientT(double sa, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### TFreezing

**In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing temperature in degrees C.

**It fails when:** `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In C#:** `Teos10.TFreezing(double sa, double p)` returns `double`. The overload with `float` takes and returns `float`.

### CtFreezing

**In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing Conservative Temperature in degrees C.

**It fails when:** `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In C#:** `Teos10.CtFreezing(double sa, double p)` returns `double`. The overload with `float` takes and returns `float`.

### RhoIce

**In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

**Inputs:**

- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

**In C#:** `Teos10.RhoIce(double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### NSquared

**In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

**Inputs:**

- `sa1`, `sa2`: Absolute Salinity in g/kg at the upper and the lower point. Finite numbers, more than 0.
- `ct1`, `ct2`: Conservative Temperature in degrees C at the two points. Finite numbers.
- `p1`, `p2`: sea pressure in dbar at the two points. `p1` is 0 or more, and `p2` is more than `p1`.
- `grav`: gravity in m/s^2. A finite number, more than 0.

**Result:** The squared buoyancy frequency in 1/s^2.

**It fails when:** an input is not a finite number, `sa1` or `sa2` is 0 or below, `p1` is below 0, `p2` is not more than `p1`, or `grav` is 0 or below; the internal search for a temperature does not settle; or the result is too large for the number type.

**In C#:** `Teos10.NSquared(double sa1, double ct1, double p1, double sa2, double ct2, double p2, double grav)` returns `double`. The overload with `float` takes and returns `float`.

### GibbsIce

**In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

**Inputs:**

- `nt`, `np`: how many times to take the rate of change with respect to temperature and pressure. Whole numbers; `nt + np` is at most 2.
- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy of ice in J/kg, or the chosen rate of change.

**It fails when:** `nt + np` is more than 2; `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

**In C#:** `Teos10.GibbsIce(uint nt, uint np, double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### NSquaredProfile

**In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

**Inputs:**

- `sa`, `ct`, `p`: lists with the same length, at least 2, in the units of `n_squared`.
- `grav`: gravity in m/s^2. A finite number, more than 0.
- `n2`, `p_mid`: output lists. Each one has one place less than `sa`.

**Result:** Nothing. It writes the stability of each pair into `n2` and the middle pressure into `p_mid`.

**It fails when:** a list is too short or the lists have different lengths; or one pair fails like `n_squared`. The pairs before the failure stay written.

**In C#:** `Teos10.NSquaredProfile(ReadOnlySpan<double> sa, ReadOnlySpan<double> ct, ReadOnlySpan<double> p, double grav)` returns `NSquaredProfile<double>`. The overload with `float` takes and returns `float`.

### Coriolis

**Inputs:**

- `lat`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.Coriolis(double lat)` returns `double`. The overload with `float` takes and returns `float`.

### GeostrophicVelocity

**Inputs:**

- `strfA`: input of the function, in the units of the other functions.
- `strfB`: input of the function, in the units of the other functions.
- `distance`: input of the function, in the units of the other functions.
- `lat`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.GeostrophicVelocity(double strfA, double strfB, double distance, double lat)` returns `double`. The overload with `float` takes and returns `float`.

### GeoStrfDynHeightTrapz

**Inputs:**

- `pRef`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.GeoStrfDynHeightTrapz(ReadOnlySpan<double> sa, ReadOnlySpan<double> ct, ReadOnlySpan<double> p, double pRef)` returns `double[]`. The overload with `float` takes and returns `float`.

### GeoStrfMontgomeryTrapz

**Inputs:**

- `pRef`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.GeoStrfMontgomeryTrapz(ReadOnlySpan<double> sa, ReadOnlySpan<double> ct, ReadOnlySpan<double> p, double pRef)` returns `double[]`. The overload with `float` takes and returns `float`.

### EntropyFromPt

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `pt`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.EntropyFromPt(double sa, double pt)` returns `double`. The overload with `float` takes and returns `float`.

### PtFromEntropy

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `entropy`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.PtFromEntropy(double sa, double entropy)` returns `double`. The overload with `float` takes and returns `float`.

### EntropyFromCt

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.EntropyFromCt(double sa, double ct)` returns `double`. The overload with `float` takes and returns `float`.

### CtFromEntropy

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `entropy`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.CtFromEntropy(double sa, double entropy)` returns `double`. The overload with `float` takes and returns `float`.

### CtFirstDerivatives

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `pt`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.CtFirstDerivatives(double sa, double pt)` returns `Pair<double>`. The overload with `float` takes and returns `float`.

### CtFirstDerivativesWrtT

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.CtFirstDerivativesWrtT(double sa, double t, double p)` returns `Triple<double>`. The overload with `float` takes and returns `float`.

### PtFirstDerivatives

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.PtFirstDerivatives(double sa, double ct)` returns `Pair<double>`. The overload with `float` takes and returns `float`.

### CtFromEnthalpy

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `h`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.CtFromEnthalpy(double sa, double h, double p)` returns `double`. The overload with `float` takes and returns `float`.

### Sigma1

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.Sigma1(double sa, double ct)` returns `double`. The overload with `float` takes and returns `float`.

### Sigma2

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.Sigma2(double sa, double ct)` returns `double`. The overload with `float` takes and returns `float`.

### Sigma3

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.Sigma3(double sa, double ct)` returns `double`. The overload with `float` takes and returns `float`.

### Sigma4

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.Sigma4(double sa, double ct)` returns `double`. The overload with `float` takes and returns `float`.

### Enthalpy

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.Enthalpy(double sa, double ct, double p)` returns `double`. The overload with `float` takes and returns `float`.

### InternalEnergy

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.InternalEnergy(double sa, double ct, double p)` returns `double`. The overload with `float` takes and returns `float`.

### Kappa

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.Kappa(double sa, double ct, double p)` returns `double`. The overload with `float` takes and returns `float`.

### AlphaOnBeta

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.AlphaOnBeta(double sa, double ct, double p)` returns `double`. The overload with `float` takes and returns `float`.

### SpecvolAnomStandard

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.SpecvolAnomStandard(double sa, double ct, double p)` returns `double`. The overload with `float` takes and returns `float`.

### DynamicEnthalpy

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.DynamicEnthalpy(double sa, double ct, double p)` returns `double`. The overload with `float` takes and returns `float`.

### SaFromRho

**Inputs:**

- `rho`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.SaFromRho(double rho, double ct, double p)` returns `double`. The overload with `float` takes and returns `float`.

### CtMaxdensity

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.CtMaxdensity(double sa, double p)` returns `double`. The overload with `float` takes and returns `float`.

### TFreezingDsa

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.TFreezingDsa(double sa, double p)` returns `double`. The overload with `float` takes and returns `float`.

### TFreezingDp

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.TFreezingDp(double sa, double p)` returns `double`. The overload with `float` takes and returns `float`.

### LatentheatMelting

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.LatentheatMelting(double sa, double p)` returns `double`. The overload with `float` takes and returns `float`.

### SaFreezingFromT

**Inputs:**

- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.SaFreezingFromT(double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### MeltingIceSaCtRatio

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.
- `tIh`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.MeltingIceSaCtRatio(double sa, double ct, double p, double tIh)` returns `double`. The overload with `float` takes and returns `float`.

### MeltingIceEquilibriumSaCtRatio

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.MeltingIceEquilibriumSaCtRatio(double sa, double p)` returns `double`. The overload with `float` takes and returns `float`.

### MeltingIceIntoSeawater

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.
- `wIh`: input of the function, in the units of the other functions.
- `tIh`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.MeltingIceIntoSeawater(double sa, double ct, double p, double wIh, double tIh)` returns `Pair<double>`. The overload with `float` takes and returns `float`.

### CtFreezingFirstDerivatives

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.CtFreezingFirstDerivatives(double sa, double p)` returns `Pair<double>`. The overload with `float` takes and returns `float`.

### SaFreezingFromCt

**Inputs:**

- `ct`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.SaFreezingFromCt(double ct, double p)` returns `double`. The overload with `float` takes and returns `float`.

### FrazilRatiosAdiabatic

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.
- `wIh`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.FrazilRatiosAdiabatic(double sa, double p, double wIh)` returns `Triple<double>`. The overload with `float` takes and returns `float`.

### FrazilProperties

**Inputs:**

- `saBulk`: input of the function, in the units of the other functions.
- `hBulk`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.FrazilProperties(double saBulk, double hBulk, double p)` returns `Triple<double>`. The overload with `float` takes and returns `float`.

### FrazilPropertiesPotential

**Inputs:**

- `saBulk`: input of the function, in the units of the other functions.
- `hPotBulk`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.FrazilPropertiesPotential(double saBulk, double hPotBulk, double p)` returns `Triple<double>`. The overload with `float` takes and returns `float`.

### PressureFreezingCt

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `ct`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.PressureFreezingCt(double sa, double ct)` returns `double`. The overload with `float` takes and returns `float`.

### PotEnthalpyIceFreezing

**Inputs:**

- `sa`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.PotEnthalpyIceFreezing(double sa, double p)` returns `double`. The overload with `float` takes and returns `float`.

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

**In C#:** `Teos10.TurnerAngle(double sa1, double ct1, double p1, double sa2, double ct2, double p2)` returns `double`. The overload with `float` takes and returns `float`.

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

**In C#:** `Teos10.StabilityRatio(double sa1, double ct1, double p1, double sa2, double ct2, double p2)` returns `double`. The overload with `float` takes and returns `float`.

### TurnerProfile

**Inputs:**



**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.TurnerProfile(ReadOnlySpan<double> sa, ReadOnlySpan<double> ct, ReadOnlySpan<double> p)` returns `TurnerProfile<double>`. The overload with `float` takes and returns `float`.

### Grav

**Inputs:**

- `lat`: input of the function, in the units of the other functions.
- `z`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.Grav(double lat, double z)` returns `double`. The overload with `float` takes and returns `float`.

### EntropyIce

**Inputs:**

- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.EntropyIce(double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### EnthalpyIce

**Inputs:**

- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.EnthalpyIce(double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### InternalEnergyIce

**Inputs:**

- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.InternalEnergyIce(double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### CpIce

**Inputs:**

- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.CpIce(double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### SpecvolIce

**Inputs:**

- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.SpecvolIce(double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### AlphaWrtTIce

**Inputs:**

- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.AlphaWrtTIce(double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### KappaTIce

**Inputs:**

- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.KappaTIce(double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### Pt0FromTIce

**Inputs:**

- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.Pt0FromTIce(double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### KappaIce

**Inputs:**

- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.KappaIce(double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### SoundSpeedIce

**Inputs:**

- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.SoundSpeedIce(double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### AdiabaticLapseRateIce

**Inputs:**

- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.AdiabaticLapseRateIce(double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### PressureCoefficientIce

**Inputs:**

- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.PressureCoefficientIce(double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### HelmholtzEnergyIce

**Inputs:**

- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.HelmholtzEnergyIce(double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### ChemPotentialWaterIce

**Inputs:**

- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.ChemPotentialWaterIce(double t, double p)` returns `double`. The overload with `float` takes and returns `float`.

### PtFromTIce

**Inputs:**

- `t`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.
- `pRef`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.PtFromTIce(double t, double p, double pRef)` returns `double`. The overload with `float` takes and returns `float`.

### TFromPt0Ice

**Inputs:**

- `pt0`: input of the function, in the units of the other functions.
- `p`: input of the function, in the units of the other functions.

**Result:** the value that the function name says.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

**In C#:** `Teos10.TFromPt0Ice(double pt0, double p)` returns `double`. The overload with `float` takes and returns `float`.

### TFreezingAir

**In plain words:** Tells you the freezing point of seawater that holds dissolved air. Plain call: `t_freezing_air(sa, p, 1.0)` for fully air-saturated water. With fraction 0 you get `t_freezing`.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. Finite, 0 or more.
- `p`: sea pressure in dbar. Finite, 0 or more.
- `saturation_fraction`: air saturation from 0 (air-free) to 1 (saturated).

**Result:** Freezing temperature in degrees C.

**It fails when:** an input is not finite, `sa` or `p` is below 0, or `saturation_fraction` is outside 0 to 1.

**In C#:** `Teos10.TFreezingAir(double sa, double p, double saturationFraction)` returns `double`. The overload with `float` takes and returns `float`.

### CtFreezingAir

**In plain words:** The same freezing point as a Conservative Temperature. Plain call: `ct_freezing_air(sa, p, 1.0)`.

**Inputs:** as `t_freezing_air`.

**Result:** Freezing Conservative Temperature in degrees C.

**It fails when:** as `t_freezing_air`.

**In C#:** `Teos10.CtFreezingAir(double sa, double p, double saturationFraction)` returns `double`. The overload with `float` takes and returns `float`.

## Plain and uncertain calls side by side

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

A plain call takes numbers and gives a number. The uncertain call has the same name, takes one `Measured` (a value and a standard deviation) for each input, in the same order, and gives a `Result`. `Measured.Exact(x)` is an input with no uncertainty.

```csharp
using RiceMath.Teos10;

double plain = Teos10.RhoT(35.0, 10.0, 1000.0);
Result uncertain = Teos10.RhoT(new Measured(35.0, 0.1), new Measured(10.0, 0.05), new Measured(1000.0, 1.0));
Console.WriteLine(FormattableString.Invariant($"plain: {plain:R}"));
Console.WriteLine(FormattableString.Invariant($"uncertain: {uncertain.Value:R} +/- {uncertain.StdDev:R}"));
```

Output:

```text
plain: 1031.305621388466
uncertain: 1031.305621388466 +/- 0.07774184587163409
```

`uncertain.Value` has the same bits as `plain`. `uncertain.Gradient` gives the rate of change of the result for each input, in the order of the arguments. A function with two or three results gives a `Pair<Result>` or a `Triple<Result>`. Plain calls do not change: a call with `double` or `float` arguments compiles and runs as before, with no cast.

For inputs that are not independent, call the method with the ending `Propagate`, for example `Teos10.RhoTPropagate(values, stdDevs, corr)`. It takes `ReadOnlySpan<double>` for the values, the standard deviations and the correlation matrix (row by row; leave it out for independent inputs).

### How a warning looks

When an input plus or minus 2 standard deviations leaves its range, you still get the full result. `Result.Warnings` names the input, and `ToString()` shows it:

```csharp
Result near = Teos10.RhoT(new Measured(0.1, 1.0), Measured.Exact(10.0), Measured.Exact(1000.0));
Console.WriteLine(FormattableString.Invariant($"warning: {near.Warnings[0]}"));
```

Output:

```text
warning: near_limit: sa
```

### Errors

A standard deviation that is negative, infinite or NaN throws `Teos10Exception` with the kind `InvalidStdDev`. An output that is unavailable (a jump at a seam) throws `Teos10Exception` with the kind `StdDevUnavailable` and the reason when you read `Value`, `StdDev` or `Gradient`; `IsAvailable` tests it first. A value outside the range is an error, as in the plain call.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-teos10/blob/main/CHANGELOG.md).

- **C# assembly 0.1.0 (not released yet).** The assembly has a method for every function of the C library, the error type `Teos10Exception` and the loader.
- **Rust crate 0.1.1 (2026-12-08).** The 38 functions are the same as in 0.1.0.
- **Rust crate 0.1.0 (2026-12-08).** First release. It has 38 seawater functions from the TEOS-10 Gibbs function. They work for `f32` and `f64`.

## Bulk call

`Bulk.Call("rho", [sa, ct, p], result, status)` runs a function for a whole column with one call into the C library. A column of length 1 is used for every row. A bad row has NaN in `result` and its code in `status`.

### Statistics in the bulk call

Pass `statistics: stats` to get the statistics of the results. The C library counts the rows; no C# loop runs. A call with no `statistics` works as before. A failed row is counted and left out of the other statistics.

```csharp
var stats = new BulkStatistics(limits: [1020.0, 1026.0], histogram: (1015.0, 1035.0, 8), groups: ids);
Bulk.Call("rho", [sa, ct, p], result, status, statistics: stats);
double? mean = stats.Summary.Mean;   // also Count, Failed, M2, Variance, MinRow, MinValue, MaxRow, MaxValue
var below = stats.Limits[0].Below;   // Limit, Below, AtOrAbove
var bins = stats.Histogram!.Counts;  // Low, High, Counts, Below, Above
var first = stats.Groups![0].Count;  // one summary for each group number
```

Use the same `stats` for the next chunk of a file; `FirstRow` goes on. `stats.Merge(other)` joins the statistics of two parts of a split run. It throws `ArgumentException` when the limits, the histogram or the number of groups differ. The mean, the smallest and the largest value are null when no row is valid.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-teos10/issues).

The source of this page is at https://github.com/ricemath/ricemath-teos10/tree/main/csharp .

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
