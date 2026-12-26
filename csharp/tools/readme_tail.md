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

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-teos10/issues).

The source of this page is at https://github.com/ricemath/ricemath-teos10/tree/main/csharp .

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE).

@FOOTER@
