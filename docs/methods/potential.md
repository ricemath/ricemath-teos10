# Methods of potential.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the definition or derivation. No source was read for these functions unless the section says so (`read: none` in the register). The functions of the forms `_u` and `_propagate` have the method of the plain function.

## pt0_from_t

What it calculates: Potential temperature of seawater at sea pressure 0, degrees C.

Equation:

```text
g_t(SA, x, 0) = g_t(SA, t, p)
```

Steps: Calls `pt_from_t(sa, t, p, 0)`.

Range and errors: As `pt_from_t`.

Derivation: `pt_from_t` with p_ref = 0; see that section. Starting equations: the Gibbs function g(SA, t, p) of seawater (`gibbs_unchecked`) and its partial derivatives, p in Pa inside the derivative, T0 = 273.15 K; the Gibbs function of ice Ih (`gibbs_ice_unchecked`).

## pt_from_t

What it calculates: Potential temperature of seawater at the reference pressure p_ref, degrees C.

Equation:

```text
g_t(SA, x, p_ref) = g_t(SA, t, p)
```

Steps: Checks sa, t, p (`check_state`) and p_ref >= 0, takes the target g_t(sa, t, p), then `newton` on x from t with residual g_t(sa, x, p_ref) - target and slope g_tt(sa, x, p_ref); `value` checks the root.

Range and errors: sa finite and >= 0, t finite, p and p_ref finite and >= 0 (`Error::InvalidInput` naming the argument); `Error::NoConvergence`; `Error::NoValue` when the result is not finite.

Derivation: A move without heat exchange and without change of SA keeps the entropy eta = -g_t constant, so the potential temperature x is the root of g_t(SA, x, p_ref) = g_t(SA, t, p). Starting equations: the Gibbs function g(SA, t, p) of seawater (`gibbs_unchecked`) and its partial derivatives, p in Pa inside the derivative, T0 = 273.15 K; the Gibbs function of ice Ih (`gibbs_ice_unchecked`).
