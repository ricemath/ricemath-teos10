# Methods of chemical.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the definition or derivation. No source was read for these functions (`read: none` in the register); a Definition or Derivation line gives the full argument from the starting equations. The functions of the forms `_u`, `_propagate` and `_batch` have the method of the plain function.

## chem_potential_relative_t

What it calculates: Relative chemical potential of salt in water, J/g.

Equation:

```text
chem_potential_relative_t = g_s
```

Steps: Checks the state, then `check_positive(sa)`, evaluates g_s, applies `value`.

Range and errors: check_state (sa finite and >= 0, t finite, p finite and >= 0) and sa > 0; `Error::InvalidInput` naming `sa`, `t` or `p` for a bad argument, checked in that order; `Error::NoValue` when the result is not finite (`value`).

Definition: The relative chemical potential mu = mu_S - mu_W equals the SA derivative of g at constant t and p. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## chem_potential_water_t

What it calculates: Chemical potential of water in seawater, J/g.

Equation:

```text
chem_potential_water_t = (g - sa g_s) / 1000   (sa = 0: g / 1000)
```

Steps: Checks the state, evaluates g and, when sa > 0, g_s (per g/kg); forms (g - sa g_s) / 1000; applies `value`.

Range and errors: check_state (sa finite and >= 0, t finite, p finite and >= 0); `Error::InvalidInput` naming `sa`, `t` or `p` for a bad argument, checked in that order; `Error::NoValue` when the result is not finite (`value`).

Definition: The chemical potential of water is mu_W = g - SA g_S (TEOS-10 definition); g_s is per g/kg, so SA g_s is J/kg and the factor 1/1000 gives J/g. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## dilution_coefficient_t

What it calculates: Dilution coefficient, J/g.

Equation:

```text
dilution_coefficient_t = sa g_ss
```

Steps: Checks the state, then `check_positive(sa)`, evaluates g_ss, multiplies by sa, applies `value`.

Range and errors: check_state (sa finite and >= 0, t finite, p finite and >= 0) and sa > 0; `Error::InvalidInput` naming `sa`, `t` or `p` for a bad argument, checked in that order; `Error::NoValue` when the result is not finite (`value`).

Definition: The dilution coefficient is SA times the second SA derivative of g at constant t and p. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.
