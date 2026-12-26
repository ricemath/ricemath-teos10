# Methods of energy.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the definition or derivation. No source was read for these functions (`read: none` in the register); a Definition or Derivation line gives the full argument from the starting equations. The functions of the forms `_u`, `_propagate` and `_batch` have the method of the plain function.

## cp_t

What it calculates: Specific isobaric heat capacity from the in-situ temperature, J/(kg K).

Equation:

```text
cp_t = -(T0 + t) g_tt
```

Steps: Checks the state, evaluates g_tt, multiplies by -(T0 + t), applies `value`.

Range and errors: check_state (sa finite and >= 0, t finite, p finite and >= 0); `Error::InvalidInput` naming `sa`, `t` or `p` for a bad argument, checked in that order; `Error::NoValue` when the result is not finite (`value`).

Derivation: cp = T (d eta / d T) at constant p and SA, and eta = -g_t gives d eta / dT = -g_tt, so cp = -T g_tt. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## enthalpy_t

What it calculates: Specific enthalpy from the in-situ temperature, J/kg.

Equation:

```text
enthalpy_t = g - (T0 + t) g_t
```

Steps: Checks the state, evaluates g and g_t, forms `g - big_t * g_t` with big_t = T0 + t, applies `value`.

Range and errors: check_state (sa finite and >= 0, t finite, p finite and >= 0); `Error::InvalidInput` naming `sa`, `t` or `p` for a bad argument, checked in that order; `Error::NoValue` when the result is not finite (`value`).

Definition: The enthalpy is h = g + T eta with eta = -g_t, so h = g - T g_t. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## entropy_t

What it calculates: Specific entropy of seawater from the in-situ temperature, J/(kg K).

Equation:

```text
entropy_t = -g_t(sa, t, p)
```

Steps: Checks the state, evaluates g_t with `gibbs_unchecked(0,1,0,..)`, negates it, applies `value`.

Range and errors: check_state (sa finite and >= 0, t finite, p finite and >= 0); `Error::InvalidInput` naming `sa`, `t` or `p` for a bad argument, checked in that order; `Error::NoValue` when the result is not finite (`value`).

Definition: The specific entropy is the negative temperature derivative of the Gibbs function at constant SA and p. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## internal_energy_t

What it calculates: Specific internal energy from the in-situ temperature, J/kg.

Equation:

```text
internal_energy_t = g - (T0 + t) g_t - pa g_p, pa = P0 + DBAR_TO_PA p (Pa)
```

Steps: Checks the state, evaluates g, g_t, g_p, forms the enthalpy, subtracts pa times g_p with the absolute pressure pa, applies `value`.

Range and errors: check_state (sa finite and >= 0, t finite, p finite and >= 0); `Error::InvalidInput` naming `sa`, `t` or `p` for a bad argument, checked in that order; `Error::NoValue` when the result is not finite (`value`).

Definition: The internal energy is u = h - pa v with the specific volume v = g_p and the absolute pressure pa. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.
