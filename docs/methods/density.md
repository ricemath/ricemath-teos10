# Methods of density.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the definition or derivation. No source was read for these functions (`read: none` in the register); a Definition or Derivation line gives the full argument from the starting equations. The functions of the forms `_u`, `_propagate` and `_batch` have the method of the plain function.

## alpha_wrt_t

What it calculates: Thermal expansion coefficient with respect to in-situ temperature, 1/K.

Equation:

```text
alpha_wrt_t = g_tp / g_p
```

Steps: Checks the state, evaluates the Gibbs derivatives with `gibbs_unchecked`, and forms g_tp / g_p. The result goes through `value`.

Range and errors: check_state (sa finite and >= 0, t finite, p finite and >= 0); `Error::InvalidInput` naming `sa`, `t` or `p` for a bad argument, checked in that order; `Error::NoValue` when the result is not finite (`value`).

Derivation: alpha = (1/v) (dv/dt) at constant SA and p, with v = g_p, so dv/dt = g_tp. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## beta_const_t

What it calculates: Haline contraction coefficient at constant in-situ temperature, kg/g.

Equation:

```text
beta_const_t = -g_sp / g_p
```

Steps: Checks the state and then `check_positive(sa)`, evaluates the Gibbs derivatives with `gibbs_unchecked`, and forms Needs sa > 0 (an SA derivative); -g_sp / g_p. The result goes through `value`.

Range and errors: check_state (sa finite and >= 0, t finite, p finite and >= 0) and sa > 0; `Error::InvalidInput` naming `sa`, `t` or `p` for a bad argument, checked in that order; `Error::NoValue` when the result is not finite (`value`).

Derivation: beta = -(1/v) (dv/dSA) at constant t and p, with v = g_p, so dv/dSA = g_sp. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## kappa_const_t

What it calculates: Isothermal compressibility, 1/Pa.

Equation:

```text
kappa_const_t = -g_pp / g_p
```

Steps: Checks the state, evaluates the Gibbs derivatives with `gibbs_unchecked`, and forms -g_pp / g_p. The result goes through `value`.

Range and errors: check_state (sa finite and >= 0, t finite, p finite and >= 0); `Error::InvalidInput` naming `sa`, `t` or `p` for a bad argument, checked in that order; `Error::NoValue` when the result is not finite (`value`).

Derivation: kappa_T = -(1/v)(dv/dp) at constant t and SA, with v = g_p. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## kappa_t

What it calculates: Isentropic compressibility, 1/Pa.

Equation:

```text
kappa_t = (g_tp^2 - g_tt g_pp) / (g_p g_tt)
```

Steps: Checks the state, evaluates the Gibbs derivatives with `gibbs_unchecked`, and forms The ratio of the three terms. The result goes through `value`.

Range and errors: check_state (sa finite and >= 0, t finite, p finite and >= 0); `Error::InvalidInput` naming `sa`, `t` or `p` for a bad argument, checked in that order; `Error::NoValue` when the result is not finite (`value`).

Derivation: With v = g_p: dv = g_tp dt + g_pp dp. With eta = -g_t constant: 0 = -g_tt dt - g_tp dp, so dt = -(g_tp/g_tt) dp. Then (dv/dp)_eta = g_pp - g_tp^2/g_tt and kappa = -(1/v)(dv/dp)_eta = (g_tp^2 - g_tt g_pp)/(g_p g_tt). Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## rho_t

What it calculates: Density from the in-situ temperature, kg/m^3.

Equation:

```text
rho_t = 1 / g_p
```

Steps: Checks the state, evaluates the Gibbs derivatives with `gibbs_unchecked`, and forms 1/g_p with g_p per Pa. The result goes through `value`.

Range and errors: check_state (sa finite and >= 0, t finite, p finite and >= 0); `Error::InvalidInput` naming `sa`, `t` or `p` for a bad argument, checked in that order; `Error::NoValue` when the result is not finite (`value`).

Definition: The specific volume is v = g_p, the density is its inverse. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## sound_speed_t

What it calculates: Sound speed from the in-situ temperature, m/s.

Equation:

```text
sound_speed_t = g_p sqrt(g_tt / (g_tp^2 - g_tt g_pp))
```

Steps: Checks the state, evaluates the Gibbs derivatives with `gibbs_unchecked`, and forms One square root of the ratio. The result goes through `value`.

Range and errors: check_state (sa finite and >= 0, t finite, p finite and >= 0); `Error::InvalidInput` naming `sa`, `t` or `p` for a bad argument, checked in that order; `Error::NoValue` when the result is not finite (`value`).

Derivation: c^2 = 1/(rho kappa_eta) = v/kappa_eta with kappa_eta from kappa_t above, so c^2 = g_p^2 g_tt / (g_tp^2 - g_tt g_pp). Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## specvol_t

What it calculates: Specific volume from the in-situ temperature, m^3/kg.

Equation:

```text
specvol_t = g_p
```

Steps: Checks the state, evaluates the Gibbs derivatives with `gibbs_unchecked`, and forms g_p per Pa. The result goes through `value`.

Range and errors: check_state (sa finite and >= 0, t finite, p finite and >= 0); `Error::InvalidInput` naming `sa`, `t` or `p` for a bad argument, checked in that order; `Error::NoValue` when the result is not finite (`value`).

Definition: The specific volume is the pressure derivative of the Gibbs function. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.
