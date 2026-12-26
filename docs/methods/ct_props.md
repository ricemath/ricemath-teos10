# Methods of ct_props.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the definition or derivation. No source was read for these functions (`read: none` in the register); a Definition or Derivation line gives the full argument from the starting equations. The functions of the forms `_u`, `_propagate` and `_batch` have the method of the plain function.

## alpha

What it calculates: Thermal expansion coefficient with respect to CT, 1/K.

Equation:

```text
alpha = -g_tp CP0 / (g_p (T0 + pt) g_tt)
```

Steps: Gets pt and t, evaluates g_p, g_tp, g_tt at (sa, t, p), forms the quotient.

Range and errors: `check_inputs` (sa finite and >= 0, ct finite, p finite and >= 0); the errors of `t_from_ct` (including `Error::NoConvergence`); `Error::NoValue` when the result is not finite.

Derivation: alpha = (1/v)(dv/dCT) at constant SA and p; dv = g_tp dt. At constant p, d eta = -g_tt dt. At fixed SA, CP0 dCT = (T0 + pt) d eta (potential enthalpy at p = 0, dh = T d eta), so dt/dCT = -CP0 / ((T0 + pt) g_tt). Multiplying gives the formula. Here t = t_from_ct(sa, ct, p) (potential temperature pt = pt_from_ct(sa, ct), then moved to p), see those entries. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## alpha_on_beta

What it calculates: Ratio alpha / beta, (g/kg)/K.

Equation:

```text
alpha_on_beta = alpha(sa, ct, p) / beta(sa, ct, p)
```

Steps: Checks the inputs, `check_positive(sa)`, divides the two coefficients, applies `value`.

Range and errors: `check_inputs` (sa finite and >= 0, ct finite, p finite and >= 0); the errors of `t_from_ct` (including `Error::NoConvergence`); `Error::NoValue` when the result is not finite. Also `Error::InvalidInput` naming `sa` when sa = 0.

Definition: The quotient of the two coefficients of this module.

## beta

What it calculates: Haline contraction coefficient at constant CT, kg/g.

Equation:

```text
beta = -(g_sp + g_tp dt) / g_p, dt = (g_s0 / (T0 + pt) - g_st) / g_tt, g_s0 = g_s(sa, pt, 0)
```

Steps: Needs sa > 0: `check_positive`. Evaluates g_p, g_sp, g_tp, g_tt, g_st at (sa, t, p) and g_s0 at (sa, pt, 0); forms dt, then beta.

Range and errors: `check_inputs` (sa finite and >= 0, ct finite, p finite and >= 0); the errors of `t_from_ct` (including `Error::NoConvergence`); `Error::NoValue` when the result is not finite. Also `Error::InvalidInput` naming `sa` when sa = 0.

Derivation: beta = -(1/v)(dv/dSA) at constant CT and p; dv/dSA = g_sp + g_tp (dt/dSA). At constant CT: 0 = (T0 + pt) d eta + g_s0 dSA, so d eta/dSA = -g_s0/(T0 + pt). Also d eta = -g_st dSA - g_tt dt at constant p, so dt/dSA = (g_s0/(T0 + pt) - g_st)/g_tt. Here t = t_from_ct(sa, ct, p) (potential temperature pt = pt_from_ct(sa, ct), then moved to p), see those entries. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## ct_maxdensity

What it calculates: Conservative Temperature of maximum density in [-5, 10], degrees C.

Equation:

```text
zero of alpha(sa, ct, p) in ct
```

Steps: Checks sa, p; evaluates alpha at the ends -5 and 10; an exact zero returns that end; no sign change gives `NoValue`; bisection for at most 64 steps in f64 until the midpoint stops moving.

Range and errors: `Error::InvalidInput` for sa then p; `Error::NoValue` if not bracketed; `Error::NoConvergence`.

Source: none read; the method is an iteration or a composition, so the function is on the gap list until a source is read.

## dynamic_enthalpy

What it calculates: Dynamic enthalpy, J/kg.

Equation:

```text
dynamic_enthalpy = enthalpy(sa, ct, p) - CP0 ct
```

Steps: Calls `enthalpy`, subtracts CP0 times ct, applies `value`.

Range and errors: `check_inputs` (sa finite and >= 0, ct finite, p finite and >= 0); the errors of `t_from_ct` (including `Error::NoConvergence`); `Error::NoValue` when the result is not finite.

Definition: The dynamic enthalpy is the enthalpy minus the potential enthalpy CP0 CT (reference pressure 0 dbar).

## enthalpy

What it calculates: Specific enthalpy from the Conservative Temperature, J/kg.

Equation:

```text
enthalpy = enthalpy_t(sa, t_from_ct(sa, ct, p), p)
```

Steps: Checks the inputs, converts CT to t, calls `enthalpy_t`.

Range and errors: `check_inputs` (sa finite and >= 0, ct finite, p finite and >= 0); the errors of `t_from_ct` (including `Error::NoConvergence`); `Error::NoValue` when the result is not finite.

Definition: The enthalpy of the state (sa, t, p); see `enthalpy_t` (energy.md).

## internal_energy

What it calculates: Specific internal energy from the Conservative Temperature, J/kg.

Equation:

```text
internal_energy = internal_energy_t(sa, t_from_ct(sa, ct, p), p)
```

Steps: Checks the inputs, converts CT to t, calls `internal_energy_t`.

Range and errors: `check_inputs` (sa finite and >= 0, ct finite, p finite and >= 0); the errors of `t_from_ct` (including `Error::NoConvergence`); `Error::NoValue` when the result is not finite.

Definition: The internal energy of the state (sa, t, p); see `internal_energy_t` (energy.md).

## kappa

What it calculates: Isentropic compressibility from the Conservative Temperature, 1/Pa.

Equation:

```text
kappa = kappa_t(sa, t_from_ct(sa, ct, p), p)
```

Steps: Checks the inputs, converts CT to t, calls `kappa_t`.

Range and errors: `check_inputs` (sa finite and >= 0, ct finite, p finite and >= 0); the errors of `t_from_ct` (including `Error::NoConvergence`); `Error::NoValue` when the result is not finite.

Definition: The compressibility of the state (sa, t, p); see `kappa_t` (density.md).

## rho

What it calculates: Density from the Conservative Temperature, kg/m^3.

Equation:

```text
rho = 1 / g_p(sa, t, p)
```

Steps: Checks the inputs, gets pt and t, evaluates g_p, inverts, applies `value`.

Range and errors: `check_inputs` (sa finite and >= 0, ct finite, p finite and >= 0); the errors of `t_from_ct` (including `Error::NoConvergence`); `Error::NoValue` when the result is not finite.

Definition: The density is the inverse of the specific volume v = g_p. Here t = t_from_ct(sa, ct, p) (potential temperature pt = pt_from_ct(sa, ct), then moved to p), see those entries. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## sa_from_rho

What it calculates: Absolute Salinity from density, CT and pressure, g/kg.

Equation:

```text
solve rho(sa, ct, p) = rho for sa
```

Steps: Checks rho > 0 finite, ct finite, p >= 0; computes the pure-water density; returns 0 on an exact bit match; errors with `NoValue` when rho is below the pure-water density; `solve::newton` from SSO with residual rho(sa,ct,p) - rho and slope rho(sa)*beta(sa); a restart from a secant estimate when the first trial goes negative.

Range and errors: `Error::InvalidInput` for rho, ct, p in that order; `Error::NoValue` for a negative root; `Error::NoConvergence`.

Source: none read; the method is an iteration or a composition, so the function is on the gap list until a source is read.

## sigma0

What it calculates: Potential density anomaly referenced to 0 dbar, kg/m^3.

Equation:

```text
sigma0 = rho(sa, ct, 0) - 1000
```

Steps: Checks sa and ct (no p argument), calls `rho` at p = 0, subtracts 1000, applies `value`.

Range and errors: sa finite and >= 0, ct finite; errors of `rho`; `Error::NoValue` for a result that is not finite.

Definition: The potential density anomaly is the density at the reference pressure 0 dbar minus 1000 kg/m^3.

## sigma1

What it calculates: Potential density anomaly referenced to 1000 dbar, kg/m^3.

Equation:

```text
sigma1 = rho(sa, ct, 1000) - 1000
```

Steps: Checks sa and ct (no p argument), calls `rho` at p = 1000, subtracts 1000, applies `value`.

Range and errors: sa finite and >= 0, ct finite; errors of `rho`; `Error::NoValue` for a result that is not finite.

Definition: The potential density anomaly is the density at the reference pressure 1000 dbar minus 1000 kg/m^3.

## sigma2

What it calculates: Potential density anomaly referenced to 2000 dbar, kg/m^3.

Equation:

```text
sigma2 = rho(sa, ct, 2000) - 1000
```

Steps: Checks sa and ct (no p argument), calls `rho` at p = 2000, subtracts 1000, applies `value`.

Range and errors: sa finite and >= 0, ct finite; errors of `rho`; `Error::NoValue` for a result that is not finite.

Definition: The potential density anomaly is the density at the reference pressure 2000 dbar minus 1000 kg/m^3.

## sigma3

What it calculates: Potential density anomaly referenced to 3000 dbar, kg/m^3.

Equation:

```text
sigma3 = rho(sa, ct, 3000) - 1000
```

Steps: Checks sa and ct (no p argument), calls `rho` at p = 3000, subtracts 1000, applies `value`.

Range and errors: sa finite and >= 0, ct finite; errors of `rho`; `Error::NoValue` for a result that is not finite.

Definition: The potential density anomaly is the density at the reference pressure 3000 dbar minus 1000 kg/m^3.

## sigma4

What it calculates: Potential density anomaly referenced to 4000 dbar, kg/m^3.

Equation:

```text
sigma4 = rho(sa, ct, 4000) - 1000
```

Steps: Checks sa and ct (no p argument), calls `rho` at p = 4000, subtracts 1000, applies `value`.

Range and errors: sa finite and >= 0, ct finite; errors of `rho`; `Error::NoValue` for a result that is not finite.

Definition: The potential density anomaly is the density at the reference pressure 4000 dbar minus 1000 kg/m^3.

## sound_speed

What it calculates: Sound speed from the Conservative Temperature, m/s.

Equation:

```text
sound_speed = g_p sqrt(g_tt / (g_tp^2 - g_tt g_pp))
```

Steps: As `sound_speed_t` at t = t_from_ct.

Range and errors: `check_inputs` (sa finite and >= 0, ct finite, p finite and >= 0); the errors of `t_from_ct` (including `Error::NoConvergence`); `Error::NoValue` when the result is not finite.

Derivation: Same as `sound_speed_t` (section in density.md), with t = t_from_ct. Here t = t_from_ct(sa, ct, p) (potential temperature pt = pt_from_ct(sa, ct), then moved to p), see those entries. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## specvol

What it calculates: Specific volume from the Conservative Temperature, m^3/kg.

Equation:

```text
specvol = g_p(sa, t, p)
```

Steps: As `rho` without the inversion.

Range and errors: `check_inputs` (sa finite and >= 0, ct finite, p finite and >= 0); the errors of `t_from_ct` (including `Error::NoConvergence`); `Error::NoValue` when the result is not finite.

Definition: The specific volume is g_p. Here t = t_from_ct(sa, ct, p) (potential temperature pt = pt_from_ct(sa, ct), then moved to p), see those entries. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## specvol_anom_standard

What it calculates: Specific volume anomaly relative to SA = SSO and CT = 0, m^3/kg.

Equation:

```text
specvol_anom_standard = specvol(sa, ct, p) - specvol(SSO, 0, p)
```

Steps: Evaluates `specvol` twice at the same p, subtracts, applies `value`.

Range and errors: `check_inputs` (sa finite and >= 0, ct finite, p finite and >= 0); the errors of `t_from_ct` (including `Error::NoConvergence`); `Error::NoValue` when the result is not finite.

Definition: SSO = 35.16504 g/kg is the Standard Ocean salinity of `constants`.
