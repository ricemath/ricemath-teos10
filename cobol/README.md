# COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-teos10/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-teos10/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-teos10/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-teos10/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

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

## Functions

Each function below is a C function of `libricemath_teos10_capi` that COBOL calls with `CALL`. The words after "In plain words" are the same as in the [function reference](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/functions.md). The status code is 0 for success. Every call passes the error detail record `RM-ERROR-DETAIL` and takes the status from `RETURNING RC`.

### gibbs

**In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

**Call:** the C function `rm_teos10_gibbs` with the types `ns` (BINARY-LONG UNSIGNED), `nt` (BINARY-LONG UNSIGNED), `np` (BINARY-LONG UNSIGNED), `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_gibbs" USING BY VALUE NS NT NP SA T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `ns`, `nt`, `np`: how many times to take the rate of change with respect to salinity, temperature and pressure. Whole numbers; `ns + nt + np` is at most 2.
- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy in J/kg, or the chosen rate of change.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: `ns + nt + np` is more than 2; an input is not a finite number; `sa` or `p` is below 0; `sa` is 0 and `ns` is 1 or more; or the result is too large for the number type.

### gibbs_propagate

**In plain words:** Gives the Gibbs energy of seawater, the spread of the result and the full gradient, from arrays of values and standard deviations.

**Call:** the C function `rm_teos10_gibbs_propagate` with the types `ns` (BINARY-LONG UNSIGNED), `nt` (BINARY-LONG UNSIGNED), `np` (BINARY-LONG UNSIGNED), `value` (array or result by reference, COMP-2), `std-dev` (array or result by reference, COMP-2), `corr` (array or result by reference, COMP-2), `out-value` (array or result by reference, COMP-2), `out-std-dev` (array or result by reference, COMP-2), `out-note` (array or result by reference, COMP-2), `out-grad` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_gibbs_propagate" USING BY VALUE NS NT NP BY REFERENCE VALUE STD-DEV CORR OUT-VALUE OUT-STD-DEV OUT-NOTE OUT-GRAD RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `ns`, `nt`, `np`: how many times to take the rate of change. Whole numbers.
- values and standard deviations of `sa`, `t`, `p`, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `gibbs_u` and the partial rate of change for each input.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: a standard deviation is negative, infinite or not a number; the matrix is not valid; or `gibbs` fails for the values.

Not in this language: `gibbs_u`. Use this call; the call of the uncertain numbers is in the section Uncertain numbers.

### pt_from_t

**In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

**Call:** the C function `rm_teos10_pt_from_t` with the types `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `p-ref` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_pt_from_t" USING BY VALUE SA T P P-REF BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.
- `p_ref`: reference sea pressure in dbar. Any finite number, 0 or more.

**Result:** Potential temperature in degrees C.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0, or `p_ref` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

### pt0_from_t

**In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

**Call:** the C function `rm_teos10_pt0_from_t` with the types `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_pt0_from_t" USING BY VALUE SA T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Potential temperature at sea pressure 0, in degrees C.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

### pot_enthalpy_from_pt

**In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

**Call:** the C function `rm_teos10_pot_enthalpy_from_pt` with the types `sa` (COMP-2), `pt` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_pot_enthalpy_from_pt" USING BY VALUE SA PT BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Potential enthalpy in J/kg.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

### ct_from_pt

**In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

**Call:** the C function `rm_teos10_ct_from_pt` with the types `sa` (COMP-2), `pt` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_ct_from_pt" USING BY VALUE SA PT BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Conservative Temperature in degrees C.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

### pt_from_ct

**In plain words:** Changes Conservative Temperature into potential temperature.

**Call:** the C function `rm_teos10_pt_from_ct` with the types `sa` (COMP-2), `ct` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_pt_from_ct" USING BY VALUE SA CT BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential temperature in degrees C.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

### ct_from_t

**In plain words:** Changes the temperature that you measure into Conservative Temperature.

**Call:** the C function `rm_teos10_ct_from_t` with the types `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_ct_from_t" USING BY VALUE SA T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Conservative Temperature in degrees C.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

### t_from_ct

**In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

**Call:** the C function `rm_teos10_t_from_ct` with the types `sa` (COMP-2), `ct` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_t_from_ct" USING BY VALUE SA CT P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** In-situ temperature in degrees C.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

### rho_t

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Call:** the C function `rm_teos10_rho_t` with the types `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_rho_t" USING BY VALUE SA T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

### specvol_t

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

**Call:** the C function `rm_teos10_specvol_t` with the types `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_specvol_t" USING BY VALUE SA T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

### alpha_wrt_t

**In plain words:** Tells you how much the water expands when it gets warmer.

**Call:** the C function `rm_teos10_alpha_wrt_t` with the types `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_alpha_wrt_t" USING BY VALUE SA T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

### beta_const_t

**In plain words:** Tells you how much the water shrinks when you add salt.

**Call:** the C function `rm_teos10_beta_const_t` with the types `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_beta_const_t" USING BY VALUE SA T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

### kappa_t

**In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

**Call:** the C function `rm_teos10_kappa_t` with the types `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_kappa_t" USING BY VALUE SA T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isentropic compressibility in 1/Pa.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

### kappa_const_t

**In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

**Call:** the C function `rm_teos10_kappa_const_t` with the types `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_kappa_const_t" USING BY VALUE SA T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isothermal compressibility in 1/Pa.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

### sound_speed_t

**In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

**Call:** the C function `rm_teos10_sound_speed_t` with the types `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_sound_speed_t" USING BY VALUE SA T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

### entropy_t

**In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

**Call:** the C function `rm_teos10_entropy_t` with the types `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_entropy_t" USING BY VALUE SA T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific entropy in J/(kg K).

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

### enthalpy_t

**In plain words:** Tells you the heat content of the water at its pressure.

**Call:** the C function `rm_teos10_enthalpy_t` with the types `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_enthalpy_t" USING BY VALUE SA T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific enthalpy in J/kg.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

### internal_energy_t

**In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

**Call:** the C function `rm_teos10_internal_energy_t` with the types `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_internal_energy_t" USING BY VALUE SA T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific internal energy in J/kg.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

### cp_t

**In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

**Call:** the C function `rm_teos10_cp_t` with the types `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_cp_t" USING BY VALUE SA T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isobaric heat capacity in J/(kg K).

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

### rho

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Call:** the C function `rm_teos10_rho` with the types `sa` (COMP-2), `ct` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_rho" USING BY VALUE SA CT P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

### specvol

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

**Call:** the C function `rm_teos10_specvol` with the types `sa` (COMP-2), `ct` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_specvol" USING BY VALUE SA CT P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

### alpha

**In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

**Call:** the C function `rm_teos10_alpha` with the types `sa` (COMP-2), `ct` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_alpha" USING BY VALUE SA CT P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

### beta

**In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

**Call:** the C function `rm_teos10_beta` with the types `sa` (COMP-2), `ct` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_beta" USING BY VALUE SA CT P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is 0 or below, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

### sound_speed

**In plain words:** Tells you how fast sound travels in the water.

**Call:** the C function `rm_teos10_sound_speed` with the types `sa` (COMP-2), `ct` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_sound_speed" USING BY VALUE SA CT P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

### sigma0

**In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

**Call:** the C function `rm_teos10_sigma0` with the types `sa` (COMP-2), `ct` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_sigma0" USING BY VALUE SA CT BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential density anomaly in kg/m^3.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, or `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

### sr_from_sp

**In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

**Call:** the C function `rm_teos10_sr_from_sp` with the types `sp` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_sr_from_sp" USING BY VALUE SP BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.

**Result:** Reference Salinity in g/kg.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: `sp` is not a finite number or is below 0; or the result is too large for the number type.

### sp_from_sr

**In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

**Call:** the C function `rm_teos10_sp_from_sr` with the types `sr` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_sp_from_sr" USING BY VALUE SR BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sr`: Reference Salinity in g/kg. Any finite number, 0 or more.

**Result:** Practical Salinity, with no unit.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: `sr` is not a finite number or is below 0; or the result is too large for the number type.

### sa_from_sp

**In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

**Call:** the C function `rm_teos10_sa_from_sp` with the types `sp` (COMP-2), `delta-sa` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_sa_from_sp" USING BY VALUE SP DELTA-SA BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Absolute Salinity in g/kg.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: `sp` is not a finite number or is below 0; `delta_sa` is not a finite number; the result is below 0; or the result is too large for the number type.

### sp_from_sa

**In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

**Call:** the C function `rm_teos10_sp_from_sa` with the types `sa` (COMP-2), `delta-sa` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_sp_from_sa" USING BY VALUE SA DELTA-SA BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Practical Salinity, with no unit.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: `sa` is not a finite number or is below 0; `delta_sa` is not a finite number; `sa - delta_sa` is below 0; or the result is too large for the number type.

### chem_potential_water_t

**In plain words:** Tells you the chemical potential of the water itself in seawater.

**Call:** the C function `rm_teos10_chem_potential_water_t` with the types `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_chem_potential_water_t" USING BY VALUE SA T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Chemical potential in J/g.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

### chem_potential_relative_t

**In plain words:** Tells you the chemical potential of the salt relative to the water.

**Call:** the C function `rm_teos10_chem_potential_relative_t` with the types `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_chem_potential_relative_t" USING BY VALUE SA T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Relative chemical potential in J/g.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

### dilution_coefficient_t

**In plain words:** Tells you how the chemical potential of the water changes when you add salt.

**Call:** the C function `rm_teos10_dilution_coefficient_t` with the types `sa` (COMP-2), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_dilution_coefficient_t" USING BY VALUE SA T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Dilution coefficient in J/g.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

### gibbs_ice

**In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

**Call:** the C function `rm_teos10_gibbs_ice` with the types `nt` (BINARY-LONG UNSIGNED), `np` (BINARY-LONG UNSIGNED), `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_gibbs_ice" USING BY VALUE NT NP T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `nt`, `np`: how many times to take the rate of change with respect to temperature and pressure. Whole numbers; `nt + np` is at most 2.
- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy of ice in J/kg, or the chosen rate of change.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: `nt + np` is more than 2; `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

### rho_ice

**In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

**Call:** the C function `rm_teos10_rho_ice` with the types `t` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_rho_ice" USING BY VALUE T P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

### t_freezing

**In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

**Call:** the C function `rm_teos10_t_freezing` with the types `sa` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_t_freezing" USING BY VALUE SA P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing temperature in degrees C.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

### ct_freezing

**In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

**Call:** the C function `rm_teos10_ct_freezing` with the types `sa` (COMP-2), `p` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_ct_freezing" USING BY VALUE SA P BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing Conservative Temperature in degrees C.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

### n_squared

**In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

**Call:** the C function `rm_teos10_n_squared` with the types `sa1` (COMP-2), `ct1` (COMP-2), `p1` (COMP-2), `sa2` (COMP-2), `ct2` (COMP-2), `p2` (COMP-2), `grav` (COMP-2), `out` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_n_squared" USING BY VALUE SA1 CT1 P1 SA2 CT2 P2 GRAV BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa1`, `sa2`: Absolute Salinity in g/kg at the upper and the lower point. Finite numbers, more than 0.
- `ct1`, `ct2`: Conservative Temperature in degrees C at the two points. Finite numbers.
- `p1`, `p2`: sea pressure in dbar at the two points. `p1` is 0 or more, and `p2` is more than `p1`.
- `grav`: gravity in m/s^2. A finite number, more than 0.

**Result:** The squared buoyancy frequency in 1/s^2.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: an input is not a finite number, `sa1` or `sa2` is 0 or below, `p1` is below 0, `p2` is not more than `p1`, or `grav` is 0 or below; the internal search for a temperature does not settle; or the result is too large for the number type.

### n_squared_profile

**In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

**Call:** the C function `rm_teos10_n_squared_profile` with the types `sa` (array or result by reference, COMP-2), `ct` (array or result by reference, COMP-2), `p` (array or result by reference, COMP-2), `n` (BINARY-DOUBLE UNSIGNED), `grav` (COMP-2), `n2` (array or result by reference, COMP-2), `p-mid` (array or result by reference, COMP-2). The last two items are the error detail record and the status code.

```cobol
CALL "rm_teos10_n_squared_profile" USING BY REFERENCE SA CT P BY VALUE N GRAV BY REFERENCE N2 P-MID RM-ERROR-DETAIL RETURNING RC
```

**Inputs:**

- `sa`, `ct`, `p`: lists with the same length, at least 2, in the units of `n_squared`.
- `grav`: gravity in m/s^2. A finite number, more than 0.
- `n2`, `p_mid`: output lists. Each one has one place less than `sa`.

**Result:** Nothing. It writes the stability of each pair into `n2` and the middle pressure into `p_mid`.

**Errors:** status 1 (invalid input) or another code of `RMTEOS10.cpy`. It fails when: a list is too short or the lists have different lengths; or one pair fails like `n_squared`. The pairs before the failure stay written.

Not in this language: gibbs_u, call_batch_stats, rm_teos10_bulk_call_stats, rm_teos10_bulk_stats_merge, rm_teos10_bulk_summary_merge (the statistics of the bulk call).

## Ice, entropy and Conservative Temperature calls

All scalar inputs below are COMP-2 and go BY VALUE in the order shown.
Declare `OUT` as a group of COMP-2 items for functions with several results,
and pass the group BY REFERENCE. `RC` is BINARY-LONG.
For uncertain inputs, copy `RMTEOS10U` after `RMTEOS10` and fill
`RM-U-VALUE` and `RM-U-STD-DEV` in the same input order. The public
`RM-<NAME>-U` entries use the array-based propagation interface described above;
the correlation pointer is null for independent inputs. Each result has its own
value, standard deviation and note; gradients are in result-major order.
These entries avoid passing a C measured record BY VALUE from COBOL.
The array interface requests a full gradient even for exact inputs. At a
singular salinity slope (for example entropy at `sa = 0`), it returns status 8
(`RM-TEOS10-STD-DEV-UNAVAILABLE`); scalar measured calls can instead retain
an exact result. Check the status before reading any output.

Replay: `tests/replay.cob` checks the plain calls and exact-input uncertain
calls against `tests/data/` through the generated native replay stream,
including every component of derivative results and input errors.
`tests/uncertain.cob` also checks nonzero uncertainty and gradients for the ice
functions against `tests/data/uncertain_reference.tsv`.

### adiabatic_lapse_rate_ice

**In plain words:** The adiabatic lapse rate of ice.

**Inputs:**

- `t`: In-situ temperature in degrees C, finite.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** K/Pa. Allocate 1 consecutive COMP-2 result item.

```cobol
CALL "rm_teos10_adiabatic_lapse_rate_ice" USING BY VALUE T P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Uncertain call:** `RM-ADIABATIC-LAPSE-RATE-ICE-U` (the entry in `RMTEOS10U`).
There are 2 inputs and 1 results; allocate 2 gradient items.

```cobol
CALL "rm_teos10_adiabatic_lapse_rate_ice_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
```

**Errors:** Check `RC` and `RM-ERROR-DETAIL` before using results.
Invalid inputs give status 1; invalid standard deviations give status 7.
An unavailable full gradient gives status 8. Other failures use the status
codes in the copybooks. The uncertain note and correlation rules are those
of Uncertain numbers above.

### alpha_on_beta

**In plain words:** The ratio of thermal expansion to haline contraction.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and greater than 0.
- `ct`: Conservative Temperature in degrees C, finite.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** g/kg Allocate 1 consecutive COMP-2 result item.

```cobol
CALL "rm_teos10_alpha_on_beta" USING BY VALUE SA CT P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Uncertain call:** `RM-ALPHA-ON-BETA-U` (the entry in `RMTEOS10U`).
There are 3 inputs and 1 results; allocate 3 gradient items.

```cobol
CALL "rm_teos10_alpha_on_beta_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
```

**Errors:** Check `RC` and `RM-ERROR-DETAIL` before using results.
Invalid inputs give status 1; invalid standard deviations give status 7.
An unavailable full gradient gives status 8. Other failures use the status
codes in the copybooks. The uncertain note and correlation rules are those
of Uncertain numbers above.

### alpha_wrt_t_ice

**In plain words:** The thermal expansion coefficient of ice.

**Inputs:**

- `t`: In-situ temperature in degrees C, finite.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** 1/K. Allocate 1 consecutive COMP-2 result item.

```cobol
CALL "rm_teos10_alpha_wrt_t_ice" USING BY VALUE T P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Uncertain call:** `RM-ALPHA-WRT-T-ICE-U` (the entry in `RMTEOS10U`).
There are 2 inputs and 1 results; allocate 2 gradient items.

```cobol
CALL "rm_teos10_alpha_wrt_t_ice_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
```

**Errors:** Check `RC` and `RM-ERROR-DETAIL` before using results.
Invalid inputs give status 1; invalid standard deviations give status 7.
An unavailable full gradient gives status 8. Other failures use the status
codes in the copybooks. The uncertain note and correlation rules are those
of Uncertain numbers above.

### chem_potential_water_ice

**In plain words:** The chemical potential of water in ice.

**Inputs:**

- `t`: In-situ temperature in degrees C, finite.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** J/kg. Allocate 1 consecutive COMP-2 result item.

```cobol
CALL "rm_teos10_chem_potential_water_ice" USING BY VALUE T P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Uncertain call:** `RM-CHEM-POTENTIAL-WATER-ICE-U` (the entry in `RMTEOS10U`).
There are 2 inputs and 1 results; allocate 2 gradient items.

```cobol
CALL "rm_teos10_chem_potential_water_ice_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
```

**Errors:** Check `RC` and `RM-ERROR-DETAIL` before using results.
Invalid inputs give status 1; invalid standard deviations give status 7.
An unavailable full gradient gives status 8. Other failures use the status
codes in the copybooks. The uncertain note and correlation rules are those
of Uncertain numbers above.

### cp_ice

**In plain words:** The isobaric heat capacity of ice.

**Inputs:**

- `t`: In-situ temperature in degrees C, finite.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** J/(kg K). Allocate 1 consecutive COMP-2 result item.

```cobol
CALL "rm_teos10_cp_ice" USING BY VALUE T P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Uncertain call:** `RM-CP-ICE-U` (the entry in `RMTEOS10U`).
There are 2 inputs and 1 results; allocate 2 gradient items.

```cobol
CALL "rm_teos10_cp_ice_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
```

**Errors:** Check `RC` and `RM-ERROR-DETAIL` before using results.
Invalid inputs give status 1; invalid standard deviations give status 7.
An unavailable full gradient gives status 8. Other failures use the status
codes in the copybooks. The uncertain note and correlation rules are those
of Uncertain numbers above.

### ct_first_derivatives

**In plain words:** The two first derivatives of Conservative Temperature with Absolute Salinity and potential temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and at least 0.
- `pt`: Potential temperature in degrees C, finite.

**Result:** K per (g/kg) and K per K. Allocate 2 consecutive COMP-2 result items.

```cobol
CALL "rm_teos10_ct_first_derivatives" USING BY VALUE SA PT
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Uncertain call:** `RM-CT-FIRST-DERIVATIVES-U` (the entry in `RMTEOS10U`).
There are 2 inputs and 2 results; allocate 4 gradient items.

```cobol
CALL "rm_teos10_ct_first_derivatives_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
```

**Errors:** Check `RC` and `RM-ERROR-DETAIL` before using results.
Invalid inputs give status 1; invalid standard deviations give status 7.
An unavailable full gradient gives status 8. Other failures use the status
codes in the copybooks. The uncertain note and correlation rules are those
of Uncertain numbers above.

### ct_first_derivatives_wrt_t

**In plain words:** The three first derivatives of Conservative Temperature with Absolute Salinity, in-situ temperature and pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and at least 0.
- `t`: In-situ temperature in degrees C, finite.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** K per (g/kg), K per K and K per Pa. Allocate 3 consecutive COMP-2 result items.

```cobol
CALL "rm_teos10_ct_first_derivatives_wrt_t" USING BY VALUE SA T P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Uncertain call:** `RM-CT-FIRST-DERIVATIVES-WRT-T-U` (the entry in `RMTEOS10U`).
There are 3 inputs and 3 results; allocate 9 gradient items.

```cobol
CALL "rm_teos10_ct_first_derivatives_wrt_t_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
```

**Errors:** Check `RC` and `RM-ERROR-DETAIL` before using results.
Invalid inputs give status 1; invalid standard deviations give status 7.
An unavailable full gradient gives status 8. Other failures use the status
codes in the copybooks. The uncertain note and correlation rules are those
of Uncertain numbers above.

### ct_freezing_first_derivatives

**In plain words:** The derivatives of the Conservative freezing temperature with respect to salinity and pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and at least 0.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** K per (g/kg) and K per Pa, in that order Allocate 2 consecutive COMP-2 result items.

```cobol
CALL "rm_teos10_ct_freezing_first_derivatives" USING BY VALUE SA P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Uncertain call:** `RM-CT-FREEZING-FIRST-DERIVATIVES-U` (the entry in `RMTEOS10U`).
There are 2 inputs and 2 results; allocate 4 gradient items.

```cobol
CALL "rm_teos10_ct_freezing_first_derivatives_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
```

**Errors:** Check `RC` and `RM-ERROR-DETAIL` before using results.
Invalid inputs give status 1; invalid standard deviations give status 7.
An unavailable full gradient gives status 8. Other failures use the status
codes in the copybooks. The uncertain note and correlation rules are those
of Uncertain numbers above.

### ct_from_enthalpy

**In plain words:** The Conservative Temperature from specific enthalpy.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and at least 0.
- `h`: Specific enthalpy in J/kg, finite.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** degrees C. Allocate 1 consecutive COMP-2 result item.

```cobol
CALL "rm_teos10_ct_from_enthalpy" USING BY VALUE SA H P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Uncertain call:** `RM-CT-FROM-ENTHALPY-U` (the entry in `RMTEOS10U`).
There are 3 inputs and 1 results; allocate 3 gradient items.

```cobol
CALL "rm_teos10_ct_from_enthalpy_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
```

**Errors:** Check `RC` and `RM-ERROR-DETAIL` before using results.
Invalid inputs give status 1; invalid standard deviations give status 7.
An unavailable full gradient gives status 8. Other failures use the status
codes in the copybooks. The uncertain note and correlation rules are those
of Uncertain numbers above.

### ct_from_entropy

**In plain words:** The Conservative Temperature from specific entropy.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and at least 0.
- `entropy`: Specific entropy in J/(kg K), finite.

**Result:** degrees C. Allocate 1 consecutive COMP-2 result item.

```cobol
CALL "rm_teos10_ct_from_entropy" USING BY VALUE SA ENTROPY
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Uncertain call:** `RM-CT-FROM-ENTROPY-U` (the entry in `RMTEOS10U`).
There are 2 inputs and 1 results; allocate 2 gradient items.

```cobol
CALL "rm_teos10_ct_from_entropy_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
```

**Errors:** Check `RC` and `RM-ERROR-DETAIL` before using results.
Invalid inputs give status 1; invalid standard deviations give status 7.
An unavailable full gradient gives status 8. Other failures use the status
codes in the copybooks. The uncertain note and correlation rules are those
of Uncertain numbers above.

### ct_maxdensity

**In plain words:** The Conservative Temperature at maximum density.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and at least 0.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** degrees C Allocate 1 consecutive COMP-2 result item.

```cobol
CALL "rm_teos10_ct_maxdensity" USING BY VALUE SA P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Uncertain call:** `RM-CT-MAXDENSITY-U` (the entry in `RMTEOS10U`).
There are 2 inputs and 1 results; allocate 2 gradient items.

```cobol
CALL "rm_teos10_ct_maxdensity_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
```

**Errors:** Check `RC` and `RM-ERROR-DETAIL` before using results.
Invalid inputs give status 1; invalid standard deviations give status 7.
An unavailable full gradient gives status 8. Other failures use the status
codes in the copybooks. The uncertain note and correlation rules are those
of Uncertain numbers above.

### dynamic_enthalpy

**In plain words:** The specific enthalpy minus the potential enthalpy.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and at least 0.
- `ct`: Conservative Temperature in degrees C, finite.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** J/kg Allocate 1 consecutive COMP-2 result item.

```cobol
CALL "rm_teos10_dynamic_enthalpy" USING BY VALUE SA CT P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Uncertain call:** `RM-DYNAMIC-ENTHALPY-U` (the entry in `RMTEOS10U`).
There are 3 inputs and 1 results; allocate 3 gradient items.

```cobol
CALL "rm_teos10_dynamic_enthalpy_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
```

**Errors:** Check `RC` and `RM-ERROR-DETAIL` before using results.
Invalid inputs give status 1; invalid standard deviations give status 7.
An unavailable full gradient gives status 8. Other failures use the status
codes in the copybooks. The uncertain note and correlation rules are those
of Uncertain numbers above.

### enthalpy_ice

**In plain words:** The specific enthalpy of ice.

**Inputs:**

- `t`: In-situ temperature in degrees C, finite.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** J/kg. Allocate 1 consecutive COMP-2 result item.

```cobol
CALL "rm_teos10_enthalpy_ice" USING BY VALUE T P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Uncertain call:** `RM-ENTHALPY-ICE-U` (the entry in `RMTEOS10U`).
There are 2 inputs and 1 results; allocate 2 gradient items.

```cobol
CALL "rm_teos10_enthalpy_ice_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
```

**Errors:** Check `RC` and `RM-ERROR-DETAIL` before using results.
Invalid inputs give status 1; invalid standard deviations give status 7.
An unavailable full gradient gives status 8. Other failures use the status
codes in the copybooks. The uncertain note and correlation rules are those
of Uncertain numbers above.

### entropy_from_ct

**In plain words:** The specific entropy from Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and at least 0.
- `ct`: Conservative Temperature in degrees C, finite.

**Result:** J/(kg K). Allocate 1 consecutive COMP-2 result item.

```cobol
CALL "rm_teos10_entropy_from_ct" USING BY VALUE SA CT
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Uncertain call:** `RM-ENTROPY-FROM-CT-U` (the entry in `RMTEOS10U`).
There are 2 inputs and 1 results; allocate 2 gradient items.

```cobol
CALL "rm_teos10_entropy_from_ct_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
```

**Errors:** Check `RC` and `RM-ERROR-DETAIL` before using results.
Invalid inputs give status 1; invalid standard deviations give status 7.
An unavailable full gradient gives status 8. Other failures use the status
codes in the copybooks. The uncertain note and correlation rules are those
of Uncertain numbers above.

### entropy_from_pt

**In plain words:** The specific entropy from potential temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and at least 0.
- `pt`: Potential temperature in degrees C, finite.

**Result:** J/(kg K). Allocate 1 consecutive COMP-2 result item.

```cobol
CALL "rm_teos10_entropy_from_pt" USING BY VALUE SA PT
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Uncertain call:** `RM-ENTROPY-FROM-PT-U` (the entry in `RMTEOS10U`).
There are 2 inputs and 1 results; allocate 2 gradient items.

```cobol
CALL "rm_teos10_entropy_from_pt_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
```

**Errors:** Check `RC` and `RM-ERROR-DETAIL` before using results.
Invalid inputs give status 1; invalid standard deviations give status 7.
An unavailable full gradient gives status 8. Other failures use the status
codes in the copybooks. The uncertain note and correlation rules are those
of Uncertain numbers above.

### entropy_ice

**In plain words:** The specific entropy of ice.

**Inputs:**

- `t`: In-situ temperature in degrees C, finite.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** J/(kg K). Allocate 1 consecutive COMP-2 result item.

```cobol
CALL "rm_teos10_entropy_ice" USING BY VALUE T P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

**Uncertain call:** `RM-ENTROPY-ICE-U` (the entry in `RMTEOS10U`).
There are 2 inputs and 1 results; allocate 2 gradient items.

```cobol
CALL "rm_teos10_entropy_ice_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
```

**Errors:** Check `RC` and `RM-ERROR-DETAIL` before using results.
Invalid inputs give status 1; invalid standard deviations give status 7.
An unavailable full gradient gives status 8. Other failures use the status
codes in the copybooks. The uncertain note and correlation rules are those
of Uncertain numbers above.

## Additional numeric calls

All real inputs and result elements below use COMP-2. Pass scalar inputs BY VALUE and result arrays BY REFERENCE. OUT has one element unless a result count is stated. RC is BINARY-LONG; RM-ERROR-DETAIL is from RMTEOS10. The units and input checks are those of the C interface.

### frazil_properties

```cobol
CALL "rm_teos10_frazil_properties" USING BY VALUE SA-BULK H-BULK P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

OUT has three elements: final salinity, Conservative Temperature and ice mass fraction.

Uncertain form: `RM-FRAZIL-PROPERTIES-U` in RMTEOS10U calls `rm_teos10_frazil_properties_propagate`. Set RM-U-VALUE and RM-U-STD-DEV in the input order above. The result arrays have the same element order as OUT; OUT-GRAD is output-major. Use the following CALL after filling the input arrays:

```cobol
CALL "rm_teos10_frazil_properties_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### frazil_properties_potential

```cobol
CALL "rm_teos10_frazil_properties_potential" USING BY VALUE SA-BULK H-POT-BULK P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

OUT has three elements: final salinity, Conservative Temperature and ice mass fraction.

Uncertain form: `RM-FRAZIL-PROPERTIES-POTENTIAL-U` in RMTEOS10U calls `rm_teos10_frazil_properties_potential_propagate`. Set RM-U-VALUE and RM-U-STD-DEV in the input order above. The result arrays have the same element order as OUT; OUT-GRAD is output-major. Use the following CALL after filling the input arrays:

```cobol
CALL "rm_teos10_frazil_properties_potential_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### frazil_ratios_adiabatic

```cobol
CALL "rm_teos10_frazil_ratios_adiabatic" USING BY VALUE SA P W-IH
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

OUT has three elements: dSA/dCT, dSA/dP and dCT/dP (pressure rates per Pa).

Uncertain form: `RM-FRAZIL-RATIOS-ADIABATIC-U` in RMTEOS10U calls `rm_teos10_frazil_ratios_adiabatic_propagate`. Set RM-U-VALUE and RM-U-STD-DEV in the input order above. The result arrays have the same element order as OUT; OUT-GRAD is output-major. Use the following CALL after filling the input arrays:

```cobol
CALL "rm_teos10_frazil_ratios_adiabatic_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### geostrophic_velocity

```cobol
CALL "rm_teos10_geostrophic_velocity" USING BY VALUE STRF-A STRF-B DISTANCE LAT
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Uncertain form: `RM-GEOSTROPHIC-VELOCITY-U` in RMTEOS10U calls `rm_teos10_geostrophic_velocity_propagate`. Set RM-U-VALUE and RM-U-STD-DEV in the input order above. The result arrays have the same element order as OUT; OUT-GRAD is output-major. Use the following CALL after filling the input arrays:

```cobol
CALL "rm_teos10_geostrophic_velocity_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### helmholtz_energy_ice

**In plain words:** The Helmholtz energy of ice.

```cobol
CALL "rm_teos10_helmholtz_energy_ice" USING BY VALUE T P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Uncertain form: `RM-HELMHOLTZ-ENERGY-ICE-U` in RMTEOS10U calls `rm_teos10_helmholtz_energy_ice_propagate`. Set RM-U-VALUE and RM-U-STD-DEV in the input order above. The result arrays have the same element order as OUT; OUT-GRAD is output-major. Use the following CALL after filling the input arrays:

```cobol
CALL "rm_teos10_helmholtz_energy_ice_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### internal_energy

```cobol
CALL "rm_teos10_internal_energy" USING BY VALUE SA CT P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Uncertain form: `RM-INTERNAL-ENERGY-U` in RMTEOS10U calls `rm_teos10_internal_energy_propagate`. Set RM-U-VALUE and RM-U-STD-DEV in the input order above. The result arrays have the same element order as OUT; OUT-GRAD is output-major. Use the following CALL after filling the input arrays:

```cobol
CALL "rm_teos10_internal_energy_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### internal_energy_ice

**In plain words:** The specific internal energy of ice.

```cobol
CALL "rm_teos10_internal_energy_ice" USING BY VALUE T P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Uncertain form: `RM-INTERNAL-ENERGY-ICE-U` in RMTEOS10U calls `rm_teos10_internal_energy_ice_propagate`. Set RM-U-VALUE and RM-U-STD-DEV in the input order above. The result arrays have the same element order as OUT; OUT-GRAD is output-major. Use the following CALL after filling the input arrays:

```cobol
CALL "rm_teos10_internal_energy_ice_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### kappa_ice

**In plain words:** The isentropic compressibility of ice.

```cobol
CALL "rm_teos10_kappa_ice" USING BY VALUE T P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Uncertain form: `RM-KAPPA-ICE-U` in RMTEOS10U calls `rm_teos10_kappa_ice_propagate`. Set RM-U-VALUE and RM-U-STD-DEV in the input order above. The result arrays have the same element order as OUT; OUT-GRAD is output-major. Use the following CALL after filling the input arrays:

```cobol
CALL "rm_teos10_kappa_ice_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### kappa_t_ice

**In plain words:** The isothermal compressibility of ice.

```cobol
CALL "rm_teos10_kappa_t_ice" USING BY VALUE T P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Uncertain form: `RM-KAPPA-T-ICE-U` in RMTEOS10U calls `rm_teos10_kappa_t_ice_propagate`. Set RM-U-VALUE and RM-U-STD-DEV in the input order above. The result arrays have the same element order as OUT; OUT-GRAD is output-major. Use the following CALL after filling the input arrays:

```cobol
CALL "rm_teos10_kappa_t_ice_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### latentheat_melting

```cobol
CALL "rm_teos10_latentheat_melting" USING BY VALUE SA P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Uncertain form: `RM-LATENTHEAT-MELTING-U` in RMTEOS10U calls `rm_teos10_latentheat_melting_propagate`. Set RM-U-VALUE and RM-U-STD-DEV in the input order above. The result arrays have the same element order as OUT; OUT-GRAD is output-major. Use the following CALL after filling the input arrays:

```cobol
CALL "rm_teos10_latentheat_melting_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### melting_ice_into_seawater

```cobol
CALL "rm_teos10_melting_ice_into_seawater" USING BY VALUE SA CT P W-IH T-IH
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

OUT has two elements: final salinity and Conservative Temperature.

Uncertain form: `RM-MELTING-ICE-INTO-SEAWATER-U` in RMTEOS10U calls `rm_teos10_melting_ice_into_seawater_propagate`. Set RM-U-VALUE and RM-U-STD-DEV in the input order above. The result arrays have the same element order as OUT; OUT-GRAD is output-major. Use the following CALL after filling the input arrays:

```cobol
CALL "rm_teos10_melting_ice_into_seawater_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### pot_enthalpy_ice_freezing

```cobol
CALL "rm_teos10_pot_enthalpy_ice_freezing" USING BY VALUE SA P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Uncertain form: `RM-POT-ENTHALPY-ICE-FREEZING-U` in RMTEOS10U calls `rm_teos10_pot_enthalpy_ice_freezing_propagate`. Set RM-U-VALUE and RM-U-STD-DEV in the input order above. The result arrays have the same element order as OUT; OUT-GRAD is output-major. Use the following CALL after filling the input arrays:

```cobol
CALL "rm_teos10_pot_enthalpy_ice_freezing_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### pressure_coefficient_ice

**In plain words:** The pressure coefficient of ice.

```cobol
CALL "rm_teos10_pressure_coefficient_ice" USING BY VALUE T P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Uncertain form: `RM-PRESSURE-COEFFICIENT-ICE-U` in RMTEOS10U calls `rm_teos10_pressure_coefficient_ice_propagate`. Set RM-U-VALUE and RM-U-STD-DEV in the input order above. The result arrays have the same element order as OUT; OUT-GRAD is output-major. Use the following CALL after filling the input arrays:

```cobol
CALL "rm_teos10_pressure_coefficient_ice_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### pressure_freezing_ct

```cobol
CALL "rm_teos10_pressure_freezing_ct" USING BY VALUE SA CT
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Uncertain form: `RM-PRESSURE-FREEZING-CT-U` in RMTEOS10U calls `rm_teos10_pressure_freezing_ct_propagate`. Set RM-U-VALUE and RM-U-STD-DEV in the input order above. The result arrays have the same element order as OUT; OUT-GRAD is output-major. Use the following CALL after filling the input arrays:

```cobol
CALL "rm_teos10_pressure_freezing_ct_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

Replay: `tests/replay.cob` checks these calls and their exact-input uncertain forms against the tables in `tests/data/`. `tests/uncertain.cob` also checks nonzero spreads and gradients for the ice properties.

## Ice temperatures, inverse salinity and derivatives

### pt0_from_t_ice

**In plain words:** The potential temperature of ice at zero sea pressure.

```cobol
CALL "rm_teos10_pt0_from_t_ice" USING BY VALUE T P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Inputs are COMP-2 in the order shown. OUT holds one COMP-2 value.

Uncertain form: `RM-PT0-FROM-T-ICE-U` in RMTEOS10U calls `rm_teos10_pt0_from_t_ice_propagate`. Fill RM-U-VALUE and RM-U-STD-DEV in the same input order. OUT-GRAD is output-major, with one derivative per input for each output.

```cobol
CALL "rm_teos10_pt0_from_t_ice_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### pt_first_derivatives

**In plain words:** The two first derivatives of potential temperature with Absolute Salinity and Conservative Temperature.

```cobol
CALL "rm_teos10_pt_first_derivatives" USING BY VALUE SA CT
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Inputs are COMP-2 in the order shown. OUT holds two COMP-2 values, the derivatives with respect to SA and CT.

Uncertain form: `RM-PT-FIRST-DERIVATIVES-U` in RMTEOS10U calls `rm_teos10_pt_first_derivatives_propagate`. Fill RM-U-VALUE and RM-U-STD-DEV in the same input order. OUT-GRAD is output-major, with one derivative per input for each output.

```cobol
CALL "rm_teos10_pt_first_derivatives_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### pt_from_entropy

**In plain words:** The potential temperature from specific entropy.

```cobol
CALL "rm_teos10_pt_from_entropy" USING BY VALUE SA ENTROPY
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Inputs are COMP-2 in the order shown. OUT holds one COMP-2 value.

Uncertain form: `RM-PT-FROM-ENTROPY-U` in RMTEOS10U calls `rm_teos10_pt_from_entropy_propagate`. Fill RM-U-VALUE and RM-U-STD-DEV in the same input order. OUT-GRAD is output-major, with one derivative per input for each output.

```cobol
CALL "rm_teos10_pt_from_entropy_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### pt_from_t_ice

**In plain words:** The potential temperature of ice at a reference pressure.

```cobol
CALL "rm_teos10_pt_from_t_ice" USING BY VALUE T P P-REF
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Inputs are COMP-2 in the order shown. OUT holds one COMP-2 value.

Uncertain form: `RM-PT-FROM-T-ICE-U` in RMTEOS10U calls `rm_teos10_pt_from_t_ice_propagate`. Fill RM-U-VALUE and RM-U-STD-DEV in the same input order. OUT-GRAD is output-major, with one derivative per input for each output.

```cobol
CALL "rm_teos10_pt_from_t_ice_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### sa_freezing_from_ct

```cobol
CALL "rm_teos10_sa_freezing_from_ct" USING BY VALUE CT P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Inputs are COMP-2 in the order shown. OUT holds one COMP-2 value.

Uncertain form: `RM-SA-FREEZING-FROM-CT-U` in RMTEOS10U calls `rm_teos10_sa_freezing_from_ct_propagate`. Fill RM-U-VALUE and RM-U-STD-DEV in the same input order. OUT-GRAD is output-major, with one derivative per input for each output.

```cobol
CALL "rm_teos10_sa_freezing_from_ct_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### sa_freezing_from_t

```cobol
CALL "rm_teos10_sa_freezing_from_t" USING BY VALUE T P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Inputs are COMP-2 in the order shown. OUT holds one COMP-2 value.

Uncertain form: `RM-SA-FREEZING-FROM-T-U` in RMTEOS10U calls `rm_teos10_sa_freezing_from_t_propagate`. Fill RM-U-VALUE and RM-U-STD-DEV in the same input order. OUT-GRAD is output-major, with one derivative per input for each output.

```cobol
CALL "rm_teos10_sa_freezing_from_t_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### sa_from_rho

```cobol
CALL "rm_teos10_sa_from_rho" USING BY VALUE RHO CT P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Inputs are COMP-2 in the order shown. OUT holds one COMP-2 value.

Uncertain form: `RM-SA-FROM-RHO-U` in RMTEOS10U calls `rm_teos10_sa_from_rho_propagate`. Fill RM-U-VALUE and RM-U-STD-DEV in the same input order. OUT-GRAD is output-major, with one derivative per input for each output.

```cobol
CALL "rm_teos10_sa_from_rho_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### sound_speed_ice

**In plain words:** The speed of sound in ice.

```cobol
CALL "rm_teos10_sound_speed_ice" USING BY VALUE T P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Inputs are COMP-2 in the order shown. OUT holds one COMP-2 value.

Uncertain form: `RM-SOUND-SPEED-ICE-U` in RMTEOS10U calls `rm_teos10_sound_speed_ice_propagate`. Fill RM-U-VALUE and RM-U-STD-DEV in the same input order. OUT-GRAD is output-major, with one derivative per input for each output.

```cobol
CALL "rm_teos10_sound_speed_ice_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### specvol_anom_standard

```cobol
CALL "rm_teos10_specvol_anom_standard" USING BY VALUE SA CT P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Inputs are COMP-2 in the order shown. OUT holds one COMP-2 value.

Uncertain form: `RM-SPECVOL-ANOM-STANDARD-U` in RMTEOS10U calls `rm_teos10_specvol_anom_standard_propagate`. Fill RM-U-VALUE and RM-U-STD-DEV in the same input order. OUT-GRAD is output-major, with one derivative per input for each output.

```cobol
CALL "rm_teos10_specvol_anom_standard_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### specvol_ice

**In plain words:** The specific volume of ice.

```cobol
CALL "rm_teos10_specvol_ice" USING BY VALUE T P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Inputs are COMP-2 in the order shown. OUT holds one COMP-2 value.

Uncertain form: `RM-SPECVOL-ICE-U` in RMTEOS10U calls `rm_teos10_specvol_ice_propagate`. Fill RM-U-VALUE and RM-U-STD-DEV in the same input order. OUT-GRAD is output-major, with one derivative per input for each output.

```cobol
CALL "rm_teos10_specvol_ice_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### t_freezing_dp

```cobol
CALL "rm_teos10_t_freezing_dp" USING BY VALUE SA P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Inputs are COMP-2 in the order shown. OUT holds one COMP-2 value.

Uncertain form: `RM-T-FREEZING-DP-U` in RMTEOS10U calls `rm_teos10_t_freezing_dp_propagate`. Fill RM-U-VALUE and RM-U-STD-DEV in the same input order. OUT-GRAD is output-major, with one derivative per input for each output.

```cobol
CALL "rm_teos10_t_freezing_dp_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### t_freezing_dsa

```cobol
CALL "rm_teos10_t_freezing_dsa" USING BY VALUE SA P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Inputs are COMP-2 in the order shown. OUT holds one COMP-2 value.

Uncertain form: `RM-T-FREEZING-DSA-U` in RMTEOS10U calls `rm_teos10_t_freezing_dsa_propagate`. Fill RM-U-VALUE and RM-U-STD-DEV in the same input order. OUT-GRAD is output-major, with one derivative per input for each output.

```cobol
CALL "rm_teos10_t_freezing_dsa_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

### t_from_pt0_ice

**In plain words:** The in-situ temperature of ice from its potential temperature at zero sea pressure.

```cobol
CALL "rm_teos10_t_from_pt0_ice" USING BY VALUE PT0 P
    BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC
```

Inputs are COMP-2 in the order shown. OUT holds one COMP-2 value.

Uncertain form: `RM-T-FROM-PT0-ICE-U` in RMTEOS10U calls `rm_teos10_t_from_pt0_ice_propagate`. Fill RM-U-VALUE and RM-U-STD-DEV in the same input order. OUT-GRAD is output-major, with one derivative per input for each output.

```cobol
CALL "rm_teos10_t_from_pt0_ice_propagate" USING
    BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
    BY VALUE RM-U-NO-CORR
    BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
    RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
    RM-ERROR-DETAIL RETURNING RC
```

Replay: `tests/replay.cob` checks these plain and exact-input uncertain calls against `tests/data/ice_props.tsv`, `ice_props2.tsv`, `ct_derivs.tsv`, `entropy_conv.tsv`, `freezing2.tsv`, `freezing3.tsv`, `ct_props2.tsv` and `ct_props3.tsv`. It checks every output component and the error rows. Decimal fixture inputs use the C runtime parser so their double bits match the Rust parser, including the pure-water density boundary. `tests/uncertain.cob` also checks nonzero spreads and gradients for the ice calls.

### stats_size

`stats_size` is `rm_teos10_bulk_stats_size`: it returns the byte size of the C bulk statistics record. WS-STATS-SIZE is BINARY-DOUBLE UNSIGNED (size_t on the supported 64-bit ABI). This call takes no arguments and no error detail.

```cobol
CALL "rm_teos10_bulk_stats_size" RETURNING WS-STATS-SIZE
```

### version

The version is a pointer to a null-terminated C string. WS-VERSION-PTR is a POINTER; WS-VERSION is PIC X(32) BASED. This call takes no arguments and no error detail. Copy the bytes up to LOW-VALUE to a COBOL text field.

```cobol
CALL "rm_teos10_version" RETURNING WS-VERSION-PTR
SET ADDRESS OF WS-VERSION TO WS-VERSION-PTR
MOVE SPACES TO WS-VERSION-TEXT
STRING WS-VERSION DELIMITED BY LOW-VALUE INTO WS-VERSION-TEXT
END-STRING
```

`tests/replay.cob` checks that the size is positive and stable and the version pointer gives nonempty text.

## Bulk function metadata

These calls return an integer directly and take no error detail. WS-BULK-ID is a signed BINARY-DOUBLE (int64_t); WS-BULK-ARG is BINARY-LONG UNSIGNED (uint32_t), and RC is signed BINARY-LONG. A valid id fits WS-BULK-ARG. Names are null-terminated C strings.

```cobol
CALL "rm_teos10_bulk_function_id" USING
    BY REFERENCE Z"rho_t" RETURNING WS-BULK-ID
MOVE WS-BULK-ID TO WS-BULK-ARG
CALL "rm_teos10_bulk_input_count" USING
    BY VALUE WS-BULK-ARG RETURNING RC
CALL "rm_teos10_bulk_output_count" USING
    BY VALUE WS-BULK-ARG RETURNING RC
```

`function_id` gives -1 for an unknown name. `input_count` and `output_count` give -1 for an invalid id. For `rho_t`, the counts are three inputs and one output. `tests/replay.cob` checks these results and invalid inputs.

## Release notes

This page lists every function that the COBOL page can call. A function that the C library does not give to COBOL is on the line "Not in this language".

## Technical notes

### Replay of the Rust results

`tests/replay.cob` calls every scalar function (double precision) with the arguments of the reference rows and checks the bits of the result, or the status and the field name for an error row. The rows in single precision are not run: cobc widens a COMP-1 passed BY VALUE, so the C library would read other bits. `tools/gate.sh` builds and runs every program of `tests/` and stops with an error when `cobc` is missing.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
