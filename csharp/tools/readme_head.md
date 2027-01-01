# teos10, for C# and .NET

@LANGUAGES@

ricemath-teos10 is a library for people who work with seawater. It turns a few measurements into useful numbers. You give it the salt content, the temperature and the depth of the water. It tells you, for example, how heavy the water is, how fast sound travels in it and at what temperature it freezes.

This page is for the assembly `RiceMath.Teos10`. It targets .NET 10 and has no other package. It calls the C library of this project through `LibraryImport`. It works from C#, F# and Visual Basic.

## Install

Install the package with:

```sh
dotnet add package RiceMath.Teos10
```

If the registry does not have this version, build it from the source. You need a copy of this repository, the Rust toolchain and the .NET SDK. Run these steps in the folder of the copy:

```sh
dotnet build csharp/src/RiceMath.Teos10.csproj -c Release
```

```xml
<ItemGroup>
  <Reference Include="RiceMath.Teos10">
    <HintPath>path/to/RiceMath.Teos10.dll</HintPath>
  </Reference>
</ItemGroup>
```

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

## Statistics of a bulk call

A bulk call can count statistics of its rows. Pass a `BulkStatistics` object to `Bulk.Call`. To join the counts of two parts of the input, call `Merge` on the first object with the second one. The result is the same as one call on all rows.

```csharp
var stats = new BulkStatistics(limits: [1020.0, 1026.0]);
Bulk.Call("rho", inputs, result, status, statistics: stats);
var all = stats.Merge(other);
```

`BulkSummary.Merge(other)` returns a new summary of both parts. The input summaries retain their values.

## Functions that are not in C#

The C library has no function for the propagation of uncertainty, so `gibbs_u` and `gibbs_propagate` have no C# method. They are in the Rust crate only.

The status-code helpers `rm_teos10_error_kind` and `rm_teos10_error_kind_name` of the C library have no method either. The assembly turns a status code into `Teos10Exception` and never gives a code back, so there is nothing to decode.

Not in this language: @MISSING@.

## Functions

