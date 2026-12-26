# COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

COBOL calls the C library `libricemath_teos10_capi` with `CALL` (GnuCOBOL). The copybook `copybooks/RMTEOS10.cpy` holds the status codes and the error detail record. A scalar goes BY VALUE; the result and the detail go BY REFERENCE.

## Freezing point with dissolved air

`rm_teos10_t_freezing_air` and `rm_teos10_ct_freezing_air` take `sa` (g/kg, 0 or more), `p` (dbar, 0 or more) and `saturation_fraction` (0 to 1, all COMP-2). They give the freezing temperature in degrees C. Out-of-range or NaN input gives status 1 (invalid input) and names the field in `RM-DETAIL-FIELD`.

```cobol
CALL "rm_teos10_t_freezing_air" USING BY VALUE SA P FRAC
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Test: `tests/freezing_air.cob` compares both functions with `tests/data/freezing_air.tsv` and `freezing_air_f32.tsv` at the tolerance of the Rust test (build line in its header comment). The f32 arguments go as doubles that hold the float in their low 4 bytes, because cobc widens a COMP-1 passed BY VALUE.

## Turner profile

`rm_teos10_turner_profile` takes `sa`, `ct`, `p` arrays (BY REFERENCE), their length `n` (BINARY-DOUBLE UNSIGNED, BY VALUE) and the result arrays `tu`, `rsubrho`, `p_mid` (n - 1 values each). Test: `tests/turner_profile.cob` compares each element with `turner_angle` and `stability_ratio` of the same pair, checks `p_mid`, and checks that n = 1 gives status 1 with field `sa`.

## Uncertain numbers

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

A measured input is a value and a std_dev (both COMP-2). Copy `RMTEOS10U` after `RMTEOS10`. For each function there is an entry that ends in `-U`, for example `RM-RHO-T-U`, which holds the name of the C function with the ending `_propagate`. COBOL passes arrays by reference, so the call takes the values, the std_devs and an optional correlation matrix as arrays, in the order of the plain function. The count of inputs is in `RM-RHO-T-U-IN`.

Plain call and uncertain call side by side (`rho_t` takes `sa`, `t` and `p`):

```cobol
*> plain
CALL "rm_teos10_rho_t" USING BY VALUE SA T P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
*> uncertain: RM-U-VALUE(1..3) and RM-U-STD-DEV(1..3) hold the inputs
CALL "rm_teos10_rho_t_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
```

`RM-U-NO-CORR` is a null pointer: the inputs are independent. To give a correlation matrix, pass `BY REFERENCE RM-U-CORR(1)`, row by row (n by n). The value is the same number as the plain result. When every std_dev is 0, the result std_dev is 0. `RM-U-OUT-GRAD(1..n)` holds the derivatives of the output with respect to each input.

How to read the note: `RM-U-OUT-NOTE(1)` is 0 when there is nothing to report. Otherwise it is kind + 256 * (input position + 1). Kind 1 (`RM-NOTE-NEAR-LIMIT`) means that an input is within 2 std_dev of a limit of its range or of a corner. The status is still success and the result is full, and the std_dev has the distance to the corner added. Kind 2 (`RM-NOTE-UNAVAILABLE`) means that the value and std_dev are NaN for this output. To get the text, move the note to `RM-U-NOTE`, copy `RMTEOS10UP` into the procedure division and `PERFORM RM-NOTE-TEXT-U`; the text is in `RM-U-NOTE-TEXT`, for example `near_limit: input 0`. A std_dev that is negative, infinite or NaN gives status 7 (`RM-TEOS10-INVALID-STD-DEV`) with `std_dev` in `RM-DETAIL-FIELD`.

Plain calls do not change.

Test: `tests/uncertain.cob` compares value, std_dev and gradient of each function of `tests/data/uncertain_reference.tsv` with the table, and checks the note, the corner, the std_dev errors and the note text. `cobol/tools/gen_uncertain.py` writes `copybooks/RMTEOS10U.cpy` and `tests/uncertain_dispatch.cpy`.

## Profile functions: geostrophy and stability

`rm_teos10_geo_strf_dyn_height_trapz`, `rm_teos10_geo_strf_montgomery_trapz` and `rm_teos10_n_squared_profile` take the arrays `sa` (g/kg), `ct` (degrees C) and `p` (dbar) BY REFERENCE, then their length `n` (BINARY-DOUBLE UNSIGNED, BY VALUE). The two geostrophy functions then take `p_ref` (dbar, COMP-2, BY VALUE) and write `n` values (m2/s2) BY REFERENCE. `rm_teos10_n_squared_profile` takes `grav` (m/s2, COMP-2, BY VALUE) and writes `n2` (1/s2) and `p_mid` (dbar), `n - 1` values each. A bad input gives status 1 and the name of the input in the error detail: `n` below 2 names `sa`, a `p_ref` outside the profile names `p_ref`. A fault in the C library never crosses the call.

```cobol
CALL "rm_teos10_n_squared_profile" USING BY REFERENCE SA-V CT-V P-V
    BY VALUE WS-N WS-GRAV BY REFERENCE N2-V MID-V RM-ERROR-DETAIL RETURNING RC
```

Test: `tests/profiles.cob` compares the first two functions with `tests/data/geo_frazil.tsv` (relative tolerance 1e-9, as in the Rust test) and checks that `n_squared_profile` equals `n_squared` of each pair bit for bit.

## Replay of the Rust results

`tests/replay.cob` calls every scalar function (double precision) with the arguments of the reference rows and checks the bits of the result, or the status and the field name for an error row. The rows in single precision are not run: cobc widens a COMP-1 passed BY VALUE, so the C library would read other bits. `tools/gate.sh` builds and runs every program of `tests/` and stops with an error when `cobc` is missing.
