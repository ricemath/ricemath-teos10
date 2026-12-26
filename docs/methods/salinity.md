# Methods of salinity.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the definition or derivation. No source was read for these functions unless the section says so (`read: none` in the register). The functions of the forms `_u` and `_propagate` have the method of the plain function.

## sa_from_sp

What it calculates: Absolute Salinity from Practical Salinity and the anomaly delta_sa, g/kg.

Equation:

```text
SA = UPS sp + delta_sa
```

Steps: Checks sp >= 0 and delta_sa finite; forms UPS sp + delta_sa; `NoValue` below 0; `value`.

Range and errors: sp finite and >= 0 (`Error::InvalidInput` naming `sp`); `Error::NoValue` when the result is below 0.

Definition: SA = SR + delta_sa with SR = UPS sp with UPS = SSO / 35 (`UPS` in the module); the value of SSO and the Reference-Composition definition were not read.

## sp_from_sa

What it calculates: Practical Salinity from Absolute Salinity and delta_sa, dimensionless (PSS-78).

Equation:

```text
sp = (SA - delta_sa) / UPS
```

Steps: Checks sa >= 0 and delta_sa finite; forms (sa - delta_sa) / UPS; `NoValue` below 0; `value`.

Range and errors: sa finite and >= 0, delta_sa finite (`Error::InvalidInput`); `Error::NoValue` when the result is below 0.

Definition: sp = (SA - delta_sa) / UPS, the inverse of `sa_from_sp` with UPS = SSO / 35 (`UPS` in the module); the value of SSO and the Reference-Composition definition were not read.

## sp_from_sr

What it calculates: Practical Salinity from Reference Salinity, dimensionless (PSS-78).

Equation:

```text
sp = SR / UPS
```

Steps: Checks sr >= 0; returns sr / UPS through `value`.

Range and errors: sr finite and >= 0 (`Error::InvalidInput` naming `sr`).

Definition: sp = SR / UPS, the inverse of `sr_from_sp` with UPS = SSO / 35 (`UPS` in the module); the value of SSO and the Reference-Composition definition were not read.

## sr_from_sp

What it calculates: Reference Salinity from Practical Salinity, g/kg.

Equation:

```text
SR = UPS sp
```

Steps: Checks sp >= 0; returns UPS sp through `value`.

Range and errors: sp finite and >= 0 (`Error::InvalidInput` naming `sp`).

Definition: SR = UPS sp with UPS = SSO / 35 (`UPS` in the module); the value of SSO and the Reference-Composition definition were not read.
