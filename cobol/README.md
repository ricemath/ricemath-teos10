# COBOL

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
