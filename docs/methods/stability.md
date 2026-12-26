# Methods of stability.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the definition or derivation. No source was read for these functions unless the section says so (`read: none` in the register). The functions of the forms `_u` and `_propagate` have the method of the plain function.

## grav

What it calculates: Gravity from latitude and height, m/s^2.

Equation:

```text
g = 9.780327 (1 + (5.2792e-3 + 2.32e-5 s) s) (1 - 2.26e-7 z), s = sin^2(lat)
```

Steps: Checks that lat is finite with |lat| <= 90 and z finite and <= 0; forms s = sin^2 of the latitude in radians; evaluates the formula through `value`.

Range and errors: lat finite, |lat| <= 90; z finite and <= 0 (`Error::InvalidInput` naming `lat` then `z`); `Error::NoValue`.

Source: none read; the five constants are fitted values that cannot be derived, so the function stays on the gap list.

## n_squared

What it calculates: Squared buoyancy frequency N^2 between two bottles, 1/s^2.

Equation:

```text
N^2 = g^2 rho (beta (SA2 - SA1) - alpha (CT2 - CT1)) / (1e4 (p2 - p1))
```

Steps: Checks the arguments and grav > 0; forms the mean SA, CT and p of the two bottles; evaluates rho, alpha, beta there; returns the formula through `value`.

Range and errors: sa1 and sa2 finite and > 0, ct1 and ct2 finite, p1 and p2 finite and >= 0 with p2 > p1 (`Error::InvalidInput` naming the argument); `Error::NoValue` when the result is not finite. grav finite and > 0.

Derivation: N^2 = -(g / rho) (d rho/dz - d rho/dz along the adiabat). Without the adiabatic part, d rho = rho (beta dSA - alpha dCT); hydrostatic balance dP = -rho g dz gives dz = -dP / (rho g); so N^2 = g^2 rho (beta dSA - alpha dCT) / dP with dP in Pa. Starting equations: the density rho, thermal expansion alpha and haline contraction beta of seawater (`rho`, `alpha`, `beta`, each with its own section), g in m/s^2, 1 dbar = 1e4 Pa.

## n_squared_profile

What it calculates: N^2 for each pair of neighbouring points of a profile and the mid pressure of each pair.

Equation:

```text
out[i] = n_squared(point i, point i+1); p_mid[i] = (p[i] + p[i+1]) / 2
```

Steps: Checks that the arrays have at least 2 points and the output lengths are n - 1; calls `n_squared` on each window of two points; sets the mid pressure.

Range and errors: Lengths of sa, ct, p equal and at least 2, outputs of length n - 1 (`Error::InvalidInput` naming the array); errors of `n_squared`; the content of the outputs is not specified after an error.

Definition: the result for pair i is `n_squared` of points i and i + 1, and p_mid is the mean of their pressures. Starting equations: the density rho, thermal expansion alpha and haline contraction beta of seawater (`rho`, `alpha`, `beta`, each with its own section), g in m/s^2, 1 dbar = 1e4 Pa.

## stability_ratio

What it calculates: Stability ratio R_rho of two bottles, no unit.

Equation:

```text
R_rho = alpha dCT / (beta dSA)
```

Steps: Checks the arguments; forms the mean SA, CT, p; evaluates alpha and beta; `NoValue` when dSA = 0; returns alpha dCT / (beta dSA) through `value`.

Range and errors: sa1 and sa2 finite and > 0, ct1 and ct2 finite, p1 and p2 finite and >= 0 with p2 > p1 (`Error::InvalidInput` naming the argument); `Error::NoValue` when the result is not finite. `Error::NoValue` when the salinity difference is zero.

Definition: R_rho is the ratio of the temperature part to the salinity part of the density difference of the two bottles. Starting equations: the density rho, thermal expansion alpha and haline contraction beta of seawater (`rho`, `alpha`, `beta`, each with its own section), g in m/s^2, 1 dbar = 1e4 Pa.

## turner_angle

What it calculates: Turner angle of two bottles, degrees.

Equation:

```text
Tu = atan2(alpha dCT + beta dSA, alpha dCT - beta dSA) in degrees, dCT = CT1 - CT2, dSA = SA1 - SA2
```

Steps: Checks the arguments; forms the mean SA, CT, p; evaluates alpha and beta; takes `atan2` in radians and multiplies by 180 / pi through `value`.

Range and errors: sa1 and sa2 finite and > 0, ct1 and ct2 finite, p1 and p2 finite and >= 0 with p2 > p1 (`Error::InvalidInput` naming the argument); `Error::NoValue` when the result is not finite.

Definition: the Turner angle is the angle of the vector (alpha dCT - beta dSA, alpha dCT + beta dSA) in the plane of density ratio, in degrees, with the differences taken as the code does (bottle 1 minus bottle 2). Starting equations: the density rho, thermal expansion alpha and haline contraction beta of seawater (`rho`, `alpha`, `beta`, each with its own section), g in m/s^2, 1 dbar = 1e4 Pa.

## turner_profile

What it calculates: Turner angle (degrees) and stability ratio for each neighbour pair of a profile, and the mid pressure.

Equation:

```text
tu[i] = turner_angle(point i, point i+1); rsubrho[i] = stability_ratio(point i, point i+1)
```

Steps: Checks the lengths; calls `turner_angle` and `stability_ratio` on each window of two points; sets the mid pressure.

Range and errors: Lengths as `n_squared_profile` (`Error::InvalidInput` naming the array); errors of the two functions (`NoValue` when dSA = 0).

Definition: each output is the plain function of the two neighbouring points. Starting equations: the density rho, thermal expansion alpha and haline contraction beta of seawater (`rho`, `alpha`, `beta`, each with its own section), g in m/s^2, 1 dbar = 1e4 Pa.
