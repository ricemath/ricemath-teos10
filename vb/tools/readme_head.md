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
@EXAMPLE@```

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

@SKIP@

## Table of functions

The table below has one line for each function. The method has the name of the function in Pascal case. The sections after it give the inputs, the result and the cases where the method fails. Each section is the same as on the page [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md), with the Visual Basic signature.

@TABLE@
