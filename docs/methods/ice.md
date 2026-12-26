# Methods of ice.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the definition or derivation. No source was read for these functions unless the section says so (`read: none` in the register). The functions of the forms `_u` and `_propagate` have the method of the plain function.

## adiabatic_lapse_rate_ice

What it calculates: Adiabatic lapse rate of ice Ih, K/Pa.

Equation:

```text
Gamma = -g_tp / g_tt
```

Steps: Checks t and p, returns -g_tp / g_tt through `value`.

Range and errors: t finite and p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue` when the result is not finite.

Derivation: At constant eta, 0 = -g_tt dT - g_tp dP, so dT/dP = -g_tp / g_tt. Starting equations: the Gibbs function of ice Ih g(t, p) (`gibbs_ice_unchecked`) with dg = -eta dT + v dP, so g_t = -eta and g_p = v; T = T0 + t with T0 = 273.15 K; P = P0 + 1e4 p in Pa with P0 = 101325 Pa.

## alpha_wrt_t_ice

What it calculates: Thermal expansion coefficient of ice Ih with respect to in-situ temperature, 1/K.

Equation:

```text
alpha = g_tp / g_p
```

Steps: Checks t and p, forms g_tp / g_p through `value`.

Range and errors: t finite and p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue` when the result is not finite.

Derivation: alpha = (1/v) (dv/dT) at constant P, v = g_p, so dv/dT = g_tp. Starting equations: the Gibbs function of ice Ih g(t, p) (`gibbs_ice_unchecked`) with dg = -eta dT + v dP, so g_t = -eta and g_p = v; T = T0 + t with T0 = 273.15 K; P = P0 + 1e4 p in Pa with P0 = 101325 Pa.

## chem_potential_water_ice

What it calculates: Chemical potential of water in ice Ih, J/kg.

Equation:

```text
mu_ice = g
```

Steps: Checks t and p, returns g (`gibbs_ice_unchecked(0, 0, ...)`) through `value`.

Range and errors: t finite and p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue` when the result is not finite.

Definition: the chemical potential of water in pure ice Ih is its specific Gibbs energy g(t, p). Starting equations: the Gibbs function of ice Ih g(t, p) (`gibbs_ice_unchecked`) with dg = -eta dT + v dP, so g_t = -eta and g_p = v; T = T0 + t with T0 = 273.15 K; P = P0 + 1e4 p in Pa with P0 = 101325 Pa.

## cp_ice

What it calculates: Isobaric heat capacity of ice Ih, J/(kg K).

Equation:

```text
cp = -(T0 + t) g_tt
```

Steps: Checks t and p, returns -(T0 + t) g_tt through `value`.

Range and errors: t finite and p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue` when the result is not finite.

Derivation: cp = T (d eta / dT) at constant P and eta = -g_t, so d eta / dT = -g_tt. Starting equations: the Gibbs function of ice Ih g(t, p) (`gibbs_ice_unchecked`) with dg = -eta dT + v dP, so g_t = -eta and g_p = v; T = T0 + t with T0 = 273.15 K; P = P0 + 1e4 p in Pa with P0 = 101325 Pa.

## enthalpy_ice

What it calculates: Specific enthalpy of ice Ih, J/kg.

Equation:

```text
h = g - (T0 + t) g_t
```

Steps: Checks t and p, returns `enthalpy_unchecked` (g - (T0 + t) g_t) through `value`.

Range and errors: t finite and p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue` when the result is not finite.

Derivation: h = g + T eta and eta = -g_t. Starting equations: the Gibbs function of ice Ih g(t, p) (`gibbs_ice_unchecked`) with dg = -eta dT + v dP, so g_t = -eta and g_p = v; T = T0 + t with T0 = 273.15 K; P = P0 + 1e4 p in Pa with P0 = 101325 Pa.

## entropy_ice

What it calculates: Specific entropy of ice Ih, J/(kg K).

Equation:

```text
eta = -g_t
```

Steps: Checks t and p, returns -g_t through `value`.

Range and errors: t finite and p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue` when the result is not finite.

Derivation: From dg = -eta dT + v dP, eta = -g_t. Starting equations: the Gibbs function of ice Ih g(t, p) (`gibbs_ice_unchecked`) with dg = -eta dT + v dP, so g_t = -eta and g_p = v; T = T0 + t with T0 = 273.15 K; P = P0 + 1e4 p in Pa with P0 = 101325 Pa.

## gibbs_ice

What it calculates: Specific Gibbs energy of ice Ih or one of its derivatives (nt, np), J/kg per K^nt Pa^np.

Equation:

```text
g(t, p) as a polynomial fit; derivative (nt, np) of the same expression
```

Steps: Checks that nt, np <= 2 and nt + np <= 2 (else `InvalidInput` order), t finite and p finite and >= 0; evaluates `gibbs_ice_unchecked(nt, np, t, p)` and passes it through `value`.

Range and errors: order (nt, np) with nt <= 2, np <= 2, nt + np <= 2; t finite, p finite and >= 0 (`Error::InvalidInput` naming `order`, `t`, `p`); `Error::NoValue` when the result is not finite.

Source: none read. The coefficients are fitted values written in the seed session and checked against gsw values only (`PROVENANCE.md`); a fit cannot be derived, so the function stays on the gap list until the IAPWS release is read.

## helmholtz_energy_ice

What it calculates: Specific Helmholtz energy of ice Ih, J/kg.

Equation:

```text
f = g - (P0 + 1e4 p) g_p
```

Steps: Checks t and p, forms the absolute pressure P0 + 1e4 p in Pa, returns g - P g_p through `value`.

Range and errors: t finite and p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue` when the result is not finite.

Derivation: f = g - P v with v = g_p. Starting equations: the Gibbs function of ice Ih g(t, p) (`gibbs_ice_unchecked`) with dg = -eta dT + v dP, so g_t = -eta and g_p = v; T = T0 + t with T0 = 273.15 K; P = P0 + 1e4 p in Pa with P0 = 101325 Pa.

## internal_energy_ice

What it calculates: Specific internal energy of ice Ih, J/kg.

Equation:

```text
u = h - (P0 + 1e4 p) g_p
```

Steps: Checks t and p, forms the absolute pressure P0 + 1e4 p in Pa, returns h - P g_p through `value`.

Range and errors: t finite and p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue` when the result is not finite.

Derivation: u = h - P v with h = g - T g_t and v = g_p. Starting equations: the Gibbs function of ice Ih g(t, p) (`gibbs_ice_unchecked`) with dg = -eta dT + v dP, so g_t = -eta and g_p = v; T = T0 + t with T0 = 273.15 K; P = P0 + 1e4 p in Pa with P0 = 101325 Pa.

## kappa_ice

What it calculates: Isentropic compressibility of ice Ih, 1/Pa.

Equation:

```text
kappa = (g_tp^2 - g_tt g_pp) / (g_p g_tt)
```

Steps: Checks t and p, evaluates g_p, g_tt, g_tp, g_pp and forms the quotient through `value`.

Range and errors: t finite and p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue` when the result is not finite.

Derivation: At constant eta, 0 = d eta = -g_tt dT - g_tp dP, so dT = -(g_tp / g_tt) dP; then dv = g_tp dT + g_pp dP = (g_pp - g_tp^2 / g_tt) dP and kappa = -(1/g_p) dv/dP. Starting equations: the Gibbs function of ice Ih g(t, p) (`gibbs_ice_unchecked`) with dg = -eta dT + v dP, so g_t = -eta and g_p = v; T = T0 + t with T0 = 273.15 K; P = P0 + 1e4 p in Pa with P0 = 101325 Pa.

## kappa_t_ice

What it calculates: Isothermal compressibility of ice Ih, 1/Pa.

Equation:

```text
kappa_t = -g_pp / g_p
```

Steps: Checks t and p, forms -g_pp / g_p through `value`.

Range and errors: t finite and p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue` when the result is not finite.

Derivation: kappa_t = -(1/v) (dv/dP) at constant T, v = g_p, so dv/dP = g_pp. Starting equations: the Gibbs function of ice Ih g(t, p) (`gibbs_ice_unchecked`) with dg = -eta dT + v dP, so g_t = -eta and g_p = v; T = T0 + t with T0 = 273.15 K; P = P0 + 1e4 p in Pa with P0 = 101325 Pa.

## pressure_coefficient_ice

What it calculates: Pressure coefficient of ice Ih, Pa/K.

Equation:

```text
dP/dT at constant v = -g_tp / g_pp
```

Steps: Checks t and p, returns -g_tp / g_pp through `value`.

Range and errors: t finite and p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue` when the result is not finite.

Derivation: At constant v, 0 = dv = g_tp dT + g_pp dP, so dP/dT = -g_tp / g_pp. Starting equations: the Gibbs function of ice Ih g(t, p) (`gibbs_ice_unchecked`) with dg = -eta dT + v dP, so g_t = -eta and g_p = v; T = T0 + t with T0 = 273.15 K; P = P0 + 1e4 p in Pa with P0 = 101325 Pa.

## pt0_from_t_ice

What it calculates: Potential temperature of ice Ih at sea pressure 0, degrees C.

Equation:

```text
g_t(x, 0) = g_t(t, p)
```

Steps: As `pt_from_t_ice` with the reference pressure 0.

Range and errors: t finite and p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue` when the result is not finite. `Error::NoConvergence` when the Newton iteration does not stop.

Derivation: Constant eta = -g_t (see pt_from_t_ice) with p_ref = 0. Starting equations: the Gibbs function of ice Ih g(t, p) (`gibbs_ice_unchecked`) with dg = -eta dT + v dP, so g_t = -eta and g_p = v; T = T0 + t with T0 = 273.15 K; P = P0 + 1e4 p in Pa with P0 = 101325 Pa.

## pt_from_t_ice

What it calculates: Potential temperature of ice Ih at the reference pressure p_ref, degrees C.

Equation:

```text
g_t(x, p_ref) = g_t(t, p)
```

Steps: Checks t, p and p_ref, then `newton` on x from t with slope g_tt(x, p_ref); `value` checks the root.

Range and errors: t finite and p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue` when the result is not finite. `Error::NoConvergence` when the Newton iteration does not stop.

Derivation: Moving the ice without heat exchange keeps eta = -g_t constant, so the potential temperature x at p_ref is the root of g_t(x, p_ref) = g_t(t, p). Starting equations: the Gibbs function of ice Ih g(t, p) (`gibbs_ice_unchecked`) with dg = -eta dT + v dP, so g_t = -eta and g_p = v; T = T0 + t with T0 = 273.15 K; P = P0 + 1e4 p in Pa with P0 = 101325 Pa.

## rho_ice

What it calculates: Density of ice Ih, kg/m^3.

Equation:

```text
rho = 1 / g_p
```

Steps: Checks t and p, evaluates g_p with `gibbs_ice_unchecked`, returns 1 / g_p through `value`.

Range and errors: t finite and p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue` when the result is not finite.

Derivation: The specific volume is v = g_p, so the density is 1 / v. Starting equations: the Gibbs function of ice Ih g(t, p) (`gibbs_ice_unchecked`) with dg = -eta dT + v dP, so g_t = -eta and g_p = v; T = T0 + t with T0 = 273.15 K; P = P0 + 1e4 p in Pa with P0 = 101325 Pa.

## sound_speed_ice

What it calculates: Sound speed in ice Ih, m/s.

Equation:

```text
c = g_p sqrt(g_tt / (g_tp^2 - g_tt g_pp))
```

Steps: Checks t and p, evaluates g_p, g_tt, g_tp, g_pp, returns g_p times the square root of the quotient through `value`.

Range and errors: t finite and p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue` when the result is not finite.

Derivation: c^2 = -v^2 / (dv/dP)_eta; at constant eta (dv/dP)_eta = g_pp - g_tp^2 / g_tt (see kappa_ice), so c^2 = g_p^2 g_tt / (g_tp^2 - g_tt g_pp). Starting equations: the Gibbs function of ice Ih g(t, p) (`gibbs_ice_unchecked`) with dg = -eta dT + v dP, so g_t = -eta and g_p = v; T = T0 + t with T0 = 273.15 K; P = P0 + 1e4 p in Pa with P0 = 101325 Pa.

## specvol_ice

What it calculates: Specific volume of ice Ih, m^3/kg.

Equation:

```text
v = g_p
```

Steps: Checks t and p, returns g_p through `value`.

Range and errors: t finite and p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue` when the result is not finite.

Derivation: From dg = -eta dT + v dP, v = g_p. Starting equations: the Gibbs function of ice Ih g(t, p) (`gibbs_ice_unchecked`) with dg = -eta dT + v dP, so g_t = -eta and g_p = v; T = T0 + t with T0 = 273.15 K; P = P0 + 1e4 p in Pa with P0 = 101325 Pa.

## t_from_pt0_ice

What it calculates: In-situ temperature of ice Ih from its potential temperature pt0 at pressure 0, degrees C.

Equation:

```text
g_t(x, p) = g_t(pt0, 0)
```

Steps: Checks pt0 and p, then `newton` on x from pt0 with slope g_tt(x, p); `value` checks the root.

Range and errors: t finite and p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue` when the result is not finite. `Error::NoConvergence` when the Newton iteration does not stop.

Derivation: Constant eta = -g_t between (pt0, 0) and (x, p). Starting equations: the Gibbs function of ice Ih g(t, p) (`gibbs_ice_unchecked`) with dg = -eta dT + v dP, so g_t = -eta and g_p = v; T = T0 + t with T0 = 273.15 K; P = P0 + 1e4 p in Pa with P0 = 101325 Pa.
