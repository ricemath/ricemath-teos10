# Methods of geostrophy.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the definition or derivation. No source was read for these functions unless the section says so (`read: none` in the register). The functions of the forms `_u` and `_propagate` have the method of the plain function.

## coriolis

What it calculates: Coriolis parameter, 1/s.

Equation:

```text
f = 2 Omega sin(lat), Omega = 7.292115e-5 rad/s
```

Steps: Checks lat in [-90, 90]; converts to radians; returns 2 Omega sin(lat) through `value`.

Range and errors: lat finite in [-90, 90] (`Error::InvalidInput` naming `lat`); `Error::NoValue`.

Definition: the Coriolis parameter is f = 2 Omega sin(latitude). The value of Omega is a constant of the code; its source was not read.

## geo_strf_dyn_height_trapz

What it calculates: Dynamic height anomaly of each level relative to p_ref, m^2/s^2, trapezoidal rule.

Equation:

```text
D(p) = -integral from p_ref to p of delta dP
```

Steps: Checks the arrays (same length at least 2, p strictly increasing, p_ref in range); integrates delta (linear in p between levels, also at p_ref) by the trapezoidal rule; subtracts the value at p_ref; `value` checks each result.

Range and errors: sa, ct, p of equal length at least 2; sa >= 0; p >= 0 and strictly increasing; p_ref inside the range of p (`Error::InvalidInput`); the content of `out` is not specified after an error.

Definition: D(p) = -integral over P (in Pa) from p_ref to p of delta, with delta the specific volume anomaly at SA = SSO, CT = 0; the integral is the trapezoidal rule on the levels. Starting equations: sea pressure p in dbar, 1 dbar = 1e4 Pa; the specific volume anomaly `specvol_anom_standard` (its own section).

## geo_strf_montgomery_trapz

What it calculates: Montgomery streamfunction of each level, m^2/s^2, trapezoidal rule.

Equation:

```text
psi = P delta + D
```

Steps: Calls `geo_strf_dyn_height_trapz`, then adds P delta at each level (P in Pa).

Range and errors: As `geo_strf_dyn_height_trapz`.

Definition: psi_i = P_i delta_i + D_i, with D the dynamic height of `geo_strf_dyn_height_trapz`. Starting equations: sea pressure p in dbar, 1 dbar = 1e4 Pa; the specific volume anomaly `specvol_anom_standard` (its own section).

## geostrophic_velocity

What it calculates: Geostrophic velocity between two stations, m/s.

Equation:

```text
v = (psi_b - psi_a) / (f L)
```

Steps: Checks strf_a, strf_b finite and distance > 0; takes f = `coriolis(lat)` (`InvalidInput` for f = 0); returns the quotient through `value`.

Range and errors: strf_a and strf_b finite, distance finite and > 0, lat in [-90, 90] and not 0 (`Error::InvalidInput` naming the argument); `Error::NoValue`.

Definition: the velocity is the streamfunction difference over the station distance L, divided by the Coriolis parameter f. Starting equations: `coriolis` (its own section).
