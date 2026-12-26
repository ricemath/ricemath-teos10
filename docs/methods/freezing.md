# Methods of freezing.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the definition or derivation. No source was read for these functions unless the section says so (`read: none` in the register). The functions of the forms `_u` and `_propagate` have the method of the plain function.

## ct_freezing

What it calculates: Conservative Temperature at the freezing point of air-free seawater, degrees C.

Equation:

```text
CT_f = ct_from_t(SA, t_freezing(SA, p), p)
```

Steps: Checks sa and p, takes `t_freezing(sa, p)`, converts with `ct_from_t`; `value` checks the result.

Range and errors: sa and p finite and >= 0 (`Error::InvalidInput` naming `sa` then `p`); `Error::NoConvergence` when a Newton step has zero slope, is not finite or the iteration does not stop within 50 steps; `Error::NoValue` when the result is not finite. Errors of `ct_from_t` pass on.

Derivation: The freezing point in Conservative Temperature is the Conservative Temperature of the freezing state (SA, t_freezing, p); the two functions `t_freezing` and `ct_from_t` carry their own sections. Starting equations: the Gibbs function g(SA, t, p) of seawater (`gibbs_unchecked`) and its partial derivatives, p in Pa inside the derivative, T0 = 273.15 K; the Gibbs function of ice Ih (`gibbs_ice_unchecked`).

## ct_freezing_first_derivatives

What it calculates: Sensitivities [dCT_f/dSA, dCT_f/dp] of the air-free freezing Conservative Temperature, K per (g/kg) and K per Pa.

Equation:

```text
chain rule of CT = CT(SA, t_f(SA, p)) with entropy conservation and potential enthalpy at 0 dbar
```

Steps: Checks sa and p >= 0; takes the freezing state and the derivatives `t_freezing_dsa` and `t_freezing_dp`; combines them with the Conservative Temperature derivatives; at sa = 0 the logarithmic salinity terms cancel analytically.

Range and errors: sa and p finite and >= 0 (`Error::InvalidInput` naming `sa` then `p`); freezing and conversion errors pass on; `Error::NoConvergence`; `Error::NoValue`.

Source: none read; the chain rule was not written out step by step here, so the function stays on the gap list.

## latentheat_melting

What it calculates: Latent heat of melting of ice into seawater at the freezing state, J/kg.

Equation:

```text
L = (T0 + t_f) (SA g_st - g_t + gi_t)
```

Steps: Checks sa >= 0 then p >= 0, takes `t_freezing(sa, p)`, forms (T0 + t_f)(SA g_st - g_t + gi_t) through `value`.

Range and errors: sa and p finite and >= 0 (`Error::InvalidInput` naming `sa` then `p`); errors of `t_freezing`; `Error::NoValue` when the result is not finite.

Derivation: At equilibrium the heat of transfer of one kg of water from ice to seawater is T times the entropy difference. The partial entropy of water in seawater is -(g_t - SA g_st) and that of ice is -gi_t, so L = T (eta_w - eta_ice) = T (-g_t + SA g_st + gi_t) at T = T0 + t_f. Starting equations: the Gibbs function g(SA, t, p) of seawater (`gibbs_unchecked`) and its partial derivatives, p in Pa inside the derivative, T0 = 273.15 K; the Gibbs function of ice Ih (`gibbs_ice_unchecked`).

## melting_ice_equilibrium_sa_ct_ratio

What it calculates: Ratio dSA/dCT of melting ice at the freezing state of (sa, p), g/kg per degree C.

Equation:

```text
melting_ice_sa_ct_ratio(SA, ct_freezing(SA, p), p, t_freezing(SA, p))
```

Steps: Checks sa > 0 and p >= 0, takes `ct_freezing` and `t_freezing`, calls `melting_ice_sa_ct_ratio`.

Range and errors: sa finite and > 0, p finite and >= 0 (`Error::InvalidInput` naming `sa` then `p`); errors of the called functions.

Source: none read; it calls `melting_ice_sa_ct_ratio`, which is on the gap list.

## melting_ice_into_seawater

What it calculates: Final (SA, CT) after ice of mass fraction w_ih melts into seawater (sa, ct) at p.

Equation:

```text
SA_f = (1 - w) SA; h(SA_f, CT_f, p) = (1 - w) h(SA, CT, p) + w h_ice(t_ih, p)
```

Steps: Checks sa, ct, p, w_ih, t_ih; forms sa_f and h_f; `newton` on CT_f from ct with residual enthalpy(sa_f, x, p) - h_f and slope h_ct; `value` checks both results.

Range and errors: sa finite and > 0, ct finite, p finite and >= 0, w_ih in [0, 1), t_ih finite (`Error::InvalidInput` naming the argument); `Error::NoConvergence`; `Error::NoValue`.

Derivation: Mass of salt is conserved, so SA_f (1) = SA (1 - w) per kg of mixture; enthalpy is conserved at constant pressure, so h_f = (1 - w) h + w h_ice. CT_f is the root of enthalpy(SA_f, x, p) = h_f. Starting equations: the seawater enthalpy `enthalpy(sa, ct, p)` and the ice enthalpy `enthalpy_ice`, each with its own section.

## melting_ice_sa_ct_ratio

What it calculates: Ratio dSA/dCT of seawater that takes in melting ice, g/kg per degree C.

Equation:

```text
ratio = SA h_CT / (h - h_ice - SA h_SA)
```

Steps: Checks sa > 0, ct, p >= 0, t_ih finite; gets h = enthalpy(sa, ct, p), h_ice = enthalpy_ice(t_ih, p), pt and t of the state, h_ct = CP0 (T0 + t) / (T0 + pt) and h_sa = g_s(sa, t, p) - (T0 + t) g_s(sa, pt, 0) / (T0 + pt); forms the quotient through `value`.

Range and errors: sa finite and > 0, ct finite, p finite and >= 0, t_ih finite (`Error::InvalidInput` naming the argument in the order sa, ct, p, t_ih); `Error::NoConvergence` from the temperature inversions; `Error::NoValue`.

Source: none read; the code docs name McDougall et al. (2014) and the formula is not derived here, so the function stays on the gap list.

## pot_enthalpy_ice_freezing

What it calculates: Potential enthalpy of ice at the air-free freezing state of seawater, J/kg.

Equation:

```text
h_pot = enthalpy_ice(pt0_from_t_ice(t_f, p), 0), t_f = t_freezing(SA, p)
```

Steps: Checks sa and p >= 0; takes `t_freezing(sa, p)`, converts it with `pt0_from_t_ice`, returns `enthalpy_ice(pt0, 0)`.

Range and errors: sa and p finite and >= 0 (`Error::InvalidInput` naming `sa` then `p`); errors of `t_freezing`, `pt0_from_t_ice` and `enthalpy_ice`.

Derivation: The potential enthalpy of ice is its enthalpy after an isentropic move to p = 0, which has temperature pt0; the ice at the freezing state has temperature t_f. Starting equations: the sections of `t_freezing`, `pt0_from_t_ice` and `enthalpy_ice`.

## pressure_freezing_ct

What it calculates: Sea pressure at the air-free freezing Conservative Temperature ct for salinity sa, dbar.

Equation:

```text
ct_freezing(SA, p) = ct, solved for p
```

Steps: Checks sa >= 0 and ct finite; compares ct with the surface freezing value within 64 EPSILON (T0 + |limit|) (above: `NoValue`, within: returns 0); otherwise `newton` on p from 0 dbar with the slope dCT_f/dp from `ct_freezing_first_derivatives`; negative root: `NoValue`.

Range and errors: sa finite and >= 0, ct finite (`Error::InvalidInput` naming `sa` then `ct`); `Error::NoValue` when ct is above surface freezing or the root is negative; `Error::NoConvergence`.

Derivation: `ct_freezing` is a function of p at fixed SA; the inverse is the root of ct_freezing(SA, p) - ct = 0, found by Newton steps. Starting equations: `ct_freezing` and `ct_freezing_first_derivatives`, each with its own section.

## sa_freezing_from_ct

What it calculates: Absolute Salinity at the air-free freezing Conservative Temperature ct and pressure p, g/kg.

Equation:

```text
ct_freezing(SA, p) = ct, solved for SA
```

Steps: Checks ct finite and p >= 0; compares ct with the pure-water value within 64 EPSILON (T0 + |limit|) (above: `NoValue`, within: returns 0); otherwise `newton` on SA from 35.16504 g/kg with slope `ct_freezing_first_derivatives`[0]; negative root: `NoValue`.

Range and errors: ct finite, p finite and >= 0 (`Error::InvalidInput` naming `ct` then `p`); `Error::NoValue` when ct is above pure-water freezing or the root is negative; `Error::NoConvergence`.

Derivation: `ct_freezing` is a function of SA at fixed p with slope dCT_f/dSA from `ct_freezing_first_derivatives`; the inverse is the root of ct_freezing(SA, p) - ct = 0, found by Newton steps. Starting equations: `ct_freezing` and `ct_freezing_first_derivatives`, each with its own section.

## sa_freezing_from_t

What it calculates: Absolute Salinity of seawater at its freezing temperature t and pressure p, g/kg.

Equation:

```text
F(x) = g(SA, x, p) - SA g_s(SA, x, p) - gi(x, p) = 0, solved for SA
```

Steps: Checks t finite and p >= 0, then `newton` on SA from 35.16504 g/kg with slope -SA g_ss; `value` checks the root; `NoValue` above the pure-water freezing point or for a negative root.

Range and errors: t finite, p finite and >= 0 (`Error::InvalidInput` naming `t` then `p`); `Error::NoValue`; `Error::NoConvergence`.

Derivation: Start: seawater and ice are in equilibrium when the chemical potential of water in seawater, g - SA g_s, equals the Gibbs energy of ice, gi. F(SA) = 0 at given t and p; dF/dSA = g_s - g_s - SA g_ss = -SA g_ss. Starting equations: the Gibbs function g(SA, t, p) of seawater (`gibbs_unchecked`) and its partial derivatives, p in Pa inside the derivative, T0 = 273.15 K; the Gibbs function of ice Ih (`gibbs_ice_unchecked`).

## t_freezing

What it calculates: In-situ freezing temperature of air-free seawater, degrees C (ITS-90).

Equation:

```text
F(x) = g(SA, x, p) - SA g_s(SA, x, p) - gi(x, p) = 0, solved for x = t
```

Steps: Steps: Checks sa and p, then `newton` on F(x) = g - sa g_s - gi at x, slope F_t = g_t - sa g_st - gi_t (the salinity terms are skipped at sa = 0), starting at 0 degrees C; `value` checks the root.

Range and errors: sa and p finite and >= 0 (`Error::InvalidInput` naming `sa` then `p`); `Error::NoConvergence` when a Newton step has zero slope, is not finite or the iteration does not stop within 50 steps; `Error::NoValue` when the result is not finite.

Derivation: Start: seawater and ice are in equilibrium when the chemical potential of water in seawater, g - SA g_s, equals the Gibbs energy of ice, gi. The freezing temperature is the root of F(x) = 0, found by Newton steps with F_t = g_t - SA g_st - gi_t. Starting equations: the Gibbs function g(SA, t, p) of seawater (`gibbs_unchecked`) and its partial derivatives, p in Pa inside the derivative, T0 = 273.15 K; the Gibbs function of ice Ih (`gibbs_ice_unchecked`).

## t_freezing_dp

What it calculates: Derivative of the freezing temperature with respect to sea pressure, K per Pa.

Equation:

```text
dt_f/dP = -(g_p - SA g_sp - gi_p) / D
```

Steps: Checks sa >= 0 then p >= 0, takes `t_freezing(sa, p)`, evaluates the derivatives at the freezing state, forms the quotient through `value`.

Range and errors: sa and p finite and >= 0 (`Error::InvalidInput` naming `sa` then `p`); errors of `t_freezing`; `Error::NoValue` when the result is not finite.

Derivation: Start: seawater and ice are in equilibrium when the chemical potential of water in seawater, g - SA g_s, equals the Gibbs energy of ice, gi. On F = 0, dt/dP = -F_P / F_t with F_P = g_p - SA g_sp - gi_p and F_t = D. Starting equations: the Gibbs function g(SA, t, p) of seawater (`gibbs_unchecked`) and its partial derivatives, p in Pa inside the derivative, T0 = 273.15 K; the Gibbs function of ice Ih (`gibbs_ice_unchecked`).

## t_freezing_dsa

What it calculates: Derivative of the freezing temperature with respect to Absolute Salinity, K per (g/kg).

Equation:

```text
dt_f/dSA = SA g_ss / D, D = g_t - SA g_st - gi_t
```

Steps: Checks sa > 0 then p >= 0, takes `t_freezing(sa, p)`, evaluates the derivatives at the freezing state, forms SA g_ss / D through `value`.

Range and errors: sa finite and > 0, p finite and >= 0 (`Error::InvalidInput` naming `sa` then `p`); errors of `t_freezing`; `Error::NoValue` when the result is not finite.

Derivation: Start: seawater and ice are in equilibrium when the chemical potential of water in seawater, g - SA g_s, equals the Gibbs energy of ice, gi. On F(SA, t, p) = 0, dt/dSA = -F_SA / F_t with F_SA = -SA g_ss and F_t = D. Starting equations: the Gibbs function g(SA, t, p) of seawater (`gibbs_unchecked`) and its partial derivatives, p in Pa inside the derivative, T0 = 273.15 K; the Gibbs function of ice Ih (`gibbs_ice_unchecked`).
