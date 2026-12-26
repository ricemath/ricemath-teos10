# Methods of conservative.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the definition or derivation. No source was read for these functions (`read: none` in the register); a Definition or Derivation line gives the full argument from the starting equations. The functions of the forms `_u`, `_propagate` and `_batch` have the method of the plain function.

## ct_first_derivatives

What it calculates: First derivatives [CT_SA, CT_pt] at sea pressure 0.

Equation:

```text
[g_s(sa,pt,0) - A g_st(sa,pt,0), -A g_tt(sa,pt,0)] / CP0
```

Steps: Checks sa and pt and calls `ct_first_derivatives_wrt_t(sa, pt, 0)`; returns its first two entries.

Range and errors: sa finite and >= 0 (`check_non_negative`), pt, ct, t finite (`check_finite`), p finite and >= 0; `Error::InvalidInput` names the argument; `Error::NoValue` for a result that is not finite.

Derivation: This is `ct_first_derivatives_wrt_t` with t = pt and p = 0, where pt0_from_t(sa, pt, 0) = pt; see that section for the derivation.

## ct_first_derivatives_wrt_t

What it calculates: First derivatives [CT_SA, CT_t, CT_p] of the Conservative Temperature with respect to SA, in-situ t and p (p per Pa).

Equation:

```text
[g_s(sa,pt,0) - A g_st(sa,t,p), -A g_tt(sa,t,p), -A g_tp(sa,t,p)] / CP0, A = T0 + pt
```

Steps: Checks the state, gets pt = `pt0_from_t`; for sa = 0 uses the right limit: g_s and g_st evaluated at SA = 1e-40 in f64 (the omitted sqrt(SA) terms are below f64 rounding); otherwise the formula above in T; applies `value` to each of the three.

Range and errors: check_state (sa finite and >= 0, t finite, p finite and >= 0); errors of `pt0_from_t`; `Error::NoValue` for a result that is not finite.

Derivation: Start: CT = h0(SA, pt)/CP0, and dh = T d eta + g_s dSA at constant p. At p = 0: CP0 dCT = A d eta + g_s(sa,pt,0) dSA. The entropy at (pt, 0) equals the entropy at (t, p), eta = -g_t, so d eta = -g_st dSA - g_tt dt - g_tp dp. Substituting gives the three entries. At sa = 0 the logarithmic terms of g_s and g_st cancel in the difference, which the SA = 1e-40 evaluation uses. Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## ct_from_enthalpy

What it calculates: Conservative Temperature from specific enthalpy at pressure p, degrees C.

Equation:

```text
solve enthalpy(sa, ct, p) - h = 0 for ct
```

Steps: `solve::newton` from ct0 = h / CP0 with residual `ct_props::enthalpy(sa,ct,p) - h` and slope CP0 (T0 + t) / (T0 + pt), with pt = `pt_from_ct`, t = `t_from_ct`; applies `value`.

Range and errors: sa finite and >= 0, h finite, p finite and >= 0; errors of the conversions and of `solve::newton`.

Source: none read; the method is an iteration or a composition, so the function is on the gap list until a source is read.

## ct_from_entropy

What it calculates: Conservative Temperature from specific entropy, degrees C.

Equation:

```text
ct_from_entropy = ct_from_pt(sa, pt_from_entropy(sa, entropy))
```

Steps: Calls `pt_from_entropy`, then `ct_from_pt`.

Range and errors: sa finite and >= 0 (`check_non_negative`), pt, ct, t finite (`check_finite`), p finite and >= 0; `Error::InvalidInput` names the argument; `Error::NoValue` for a result that is not finite. The errors of `pt_from_entropy` pass through.

Source: none read; the method is an iteration or a composition, so the function is on the gap list until a source is read.

## ct_from_pt

What it calculates: Conservative Temperature from the potential temperature, degrees C.

Equation:

```text
ct_from_pt = h0(pt) / CP0
```

Steps: Checks sa and pt, forms h0 as above, divides by CP0, applies `value`.

Range and errors: sa finite and >= 0 (`check_non_negative`), pt, ct, t finite (`check_finite`), p finite and >= 0; `Error::InvalidInput` names the argument; `Error::NoValue` for a result that is not finite.

Definition: Conservative Temperature is defined as the potential enthalpy divided by the constant CP0. h0(x) = g(sa, x, 0) - (T0 + x) g_t(sa, x, 0), J/kg, at sea pressure 0, CP0 = 3991.86795711963 J/(kg K). Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## ct_from_t

What it calculates: Conservative Temperature from the in-situ temperature, degrees C.

Equation:

```text
ct_from_t = ct_from_pt(sa, pt0_from_t(sa, t, p))
```

Steps: Checks sa, t, p; calls `pt0_from_t` (potential temperature at 0 dbar, an iteration of the potential module) then `ct_from_pt`.

Range and errors: sa finite and >= 0 (`check_non_negative`), pt, ct, t finite (`check_finite`), p finite and >= 0; `Error::InvalidInput` names the argument; `Error::NoValue` for a result that is not finite.

Source: none read; the method is an iteration or a composition, so the function is on the gap list until a source is read.

## entropy_from_ct

What it calculates: Specific entropy from the Conservative Temperature, J/(kg K).

Equation:

```text
entropy_from_ct = entropy_from_pt(sa, pt_from_ct(sa, ct))
```

Steps: Checks sa and ct, calls `pt_from_ct`, then `entropy_from_pt`.

Range and errors: sa finite and >= 0 (`check_non_negative`), pt, ct, t finite (`check_finite`), p finite and >= 0; `Error::InvalidInput` names the argument; `Error::NoValue` for a result that is not finite. The errors of `pt_from_ct` pass through.

Source: none read; the method is an iteration or a composition, so the function is on the gap list until a source is read.

## entropy_from_pt

What it calculates: Specific entropy from the potential temperature, J/(kg K).

Equation:

```text
entropy_from_pt = -g_t(sa, pt, 0)
```

Steps: Checks sa and pt, evaluates g_t at sea pressure 0, negates it, applies `value`.

Range and errors: sa finite and >= 0 (`check_non_negative`), pt, ct, t finite (`check_finite`), p finite and >= 0; `Error::InvalidInput` names the argument; `Error::NoValue` for a result that is not finite.

Definition: The entropy is -g_t; the potential temperature is the temperature after an adiabatic move to p = 0, so the entropy is read at (sa, pt, 0). Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## pot_enthalpy_from_pt

What it calculates: Potential enthalpy from the potential temperature, J/kg.

Equation:

```text
pot_enthalpy_from_pt = h0(pt)
```

Steps: Checks sa and pt, evaluates g and g_t at sea pressure 0, forms h0, applies `value`.

Range and errors: sa finite and >= 0 (`check_non_negative`), pt, ct, t finite (`check_finite`), p finite and >= 0; `Error::InvalidInput` names the argument; `Error::NoValue` for a result that is not finite.

Definition: The potential enthalpy is the enthalpy at sea pressure 0 of the parcel moved adiabatically there: h0 = h(SA, pt, 0) = g - (T0 + pt) g_t at p = 0. h0(x) = g(sa, x, 0) - (T0 + x) g_t(sa, x, 0), J/kg, at sea pressure 0, CP0 = 3991.86795711963 J/(kg K). Starting equations: the Gibbs function g(SA, t, p) of seawater and its partial derivatives g_s, g_t, g_p, g_tt, g_tp, g_pp (`gibbs_unchecked`, p in Pa inside the derivative), with T0 = 273.15 K.

## pt_first_derivatives

What it calculates: First derivatives [pt_SA, pt_CT] of the potential temperature at fixed CT or SA.

Equation:

```text
pt_SA = -CT_SA / CT_pt, pt_CT = 1 / CT_pt
```

Steps: Gets pt = `pt_from_ct`, calls `ct_first_derivatives(sa, pt)`, forms the two quotients, applies `value`.

Range and errors: sa finite and >= 0 (`check_non_negative`), pt, ct, t finite (`check_finite`), p finite and >= 0; `Error::InvalidInput` names the argument; `Error::NoValue` for a result that is not finite. The errors of `pt_from_ct` pass through.

Derivation: CT(SA, pt) is a function of SA and pt; by the implicit function theorem at fixed CT, dpt/dSA = -CT_SA / CT_pt, and at fixed SA, dpt/dCT = 1 / CT_pt. The two CT derivatives are from `ct_first_derivatives`.

## pt_from_ct

What it calculates: Potential temperature from the Conservative Temperature, degrees C.

Equation:

```text
solve h0(x) / CP0 - ct = 0 for x
```

Steps: `solve::newton` from x0 = ct with residual r(x) = h0(x)/CP0 - ct and slope r'(x) = -(T0 + x) g_tt(sa, x, 0) / CP0 (positive for g_tt < 0); applies `value`.

Range and errors: sa finite and >= 0 (`check_non_negative`), pt, ct, t finite (`check_finite`), p finite and >= 0; `Error::InvalidInput` names the argument; `Error::NoValue` for a result that is not finite.

Source: none read; the method is an iteration or a composition, so the function is on the gap list until a source is read.

## pt_from_entropy

What it calculates: Potential temperature at sea pressure 0 from specific entropy, degrees C.

Equation:

```text
solve -g_t(sa, pt, 0) = entropy for pt
```

Steps: Starts at T0 (exp(entropy / CP0) - 1); runs `solve::newton` with residual -g_t(sa,x,0) - entropy and slope -g_tt(sa,x,0); applies `value`. Newton stops by the rule of `solve::newton`, which returns `Error::NoConvergence` when it does not stop.

Range and errors: sa finite and >= 0 (`check_non_negative`), pt, ct, t finite (`check_finite`), p finite and >= 0; `Error::InvalidInput` names the argument; `Error::NoValue` for a result that is not finite.

Source: none read; the method is an iteration or a composition, so the function is on the gap list until a source is read.

## t_from_ct

What it calculates: In-situ temperature from the Conservative Temperature, degrees C.

Equation:

```text
t_from_ct = pt_from_t(sa, pt_from_ct(sa, ct), 0, p)
```

Steps: Calls `pt_from_ct`, then `pt_from_t` from sea pressure 0 to p.

Range and errors: sa finite and >= 0 (`check_non_negative`), pt, ct, t finite (`check_finite`), p finite and >= 0; `Error::InvalidInput` names the argument; `Error::NoValue` for a result that is not finite.

Source: none read; the method is an iteration or a composition, so the function is on the gap list until a source is read.
