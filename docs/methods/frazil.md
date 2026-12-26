# Methods of frazil.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the definition or derivation. No source was read for these functions (`read: none` in the register); a Definition or Derivation line gives the full argument from the starting equations. The functions of the forms `_u`, `_propagate` and `_batch` have the method of the plain function.

## frazil_properties

What it calculates: Final (SA, CT, w_ih) of a mixture of given bulk salinity and enthalpy.

Equation:

```text
enthalpy of the mixture (1 - w) h_sw + w h_ih = h_bulk with SA = sa_bulk / (1 - w), liquid at freezing
```

Steps: Checks inputs; if h_bulk is at least the freezing enthalpy returns (sa_bulk, ct_from_enthalpy, 0); otherwise `solve_ice` runs `solve::newton` on the ice fraction w from the first guess deficit / 3.34e5 limited to [0, 0.9]; the result must lie in [0, 1).

Range and errors: `Error::InvalidInput` naming the argument; errors of the freezing functions; `Error::NoConvergence`; `Error::NoValue`.

Source: none read; the method is an iteration or a composition, so the function is on the gap list until a source is read.

## frazil_properties_potential

What it calculates: Final (SA, CT, w_ih) of a mixture of given bulk salinity and potential enthalpy.

Equation:

```text
(1 - w) CP0 CT_freezing + w h_pot_ice = h_pot_bulk
```

Steps: As `frazil_properties` with potential enthalpies: the freezing value is CP0 ct_freezing; the solve is `solve_ice` over w; no ice returns (sa_bulk, h_pot_bulk / CP0, 0).

Range and errors: `Error::InvalidInput` naming the argument; errors of the freezing functions; `Error::NoConvergence`; `Error::NoValue`.

Source: none read; the method is an iteration or a composition, so the function is on the gap list until a source is read.

## frazil_ratios_adiabatic

What it calculates: Rates (dSA/dCT, dSA/dP, dCT/dP) of an adiabatic pressure change of seawater with frazil ice.

Equation:

```text
dSA/dP = -per_p / per_sa, dCT/dP = CT_SA dSA/dP + CT_P, ratio = dSA/dP over dCT/dP
```

Steps: Checks sa > 0, p >= 0, 0 <= w_ih < 1; gets t_freezing and its SA and p derivatives; builds the entropy terms of the liquid (g_t, g_st, g_tt, g_tp) and of ice at (t, p); forms per_sa and per_p with the factor 1 - w_ih; takes the two quotients; applies `value`.

Range and errors: `Error::InvalidInput` naming the argument; errors of the freezing functions; `Error::NoConvergence`; `Error::NoValue`.

Source: none read; the method is an iteration or a composition, so the function is on the gap list until a source is read.
