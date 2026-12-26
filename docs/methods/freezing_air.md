# Methods of freezing_air.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the definition or derivation. No source was read for these functions unless the section says so (`read: none` in the register). The functions of the forms `_u` and `_propagate` have the method of the plain function.

## ct_freezing_air

What it calculates: Freezing point of seawater with dissolved air as Conservative Temperature, degrees C.

Equation:

```text
CT_f_air = ct_from_t(SA, t_freezing_air(SA, p, f), p)
```

Steps: Calls `t_freezing_air`, then `ct_from_t`; saturation_fraction 0 gives `ct_freezing` bit for bit.

Range and errors: As `t_freezing_air`; errors of `ct_from_t` pass on.

Source: TEOS-10 manual, section 3.33, printed pages 53 to 54, read directly (see `t_freezing_air`).

## t_freezing_air

What it calculates: In-situ freezing temperature of seawater with dissolved air, degrees C (ITS-90).

Equation:

```text
t_f_air = t_freezing(SA, p) - f (2.4e-3 + (1.9e-3 - 2.4e-3) SA / 35.16504) in K
```

Steps: Checks sa and p finite and >= 0, then the saturation fraction f finite and in 0 to 1; takes `t_freezing(sa, p)` and subtracts f times the straight line through 2.4 mK at SA = 0 and 1.9 mK at SA = 35.16504 g/kg; f = 0 returns `t_freezing` bit for bit.

Range and errors: sa and p finite and >= 0, saturation_fraction finite in 0 to 1 (`Error::InvalidInput` naming the argument); errors of `t_freezing`.

Source: TEOS-10 manual, section 3.33, printed pages 53 to 54, read directly: air saturation lowers the freezing point by about 2.4 mK (pure water) and about 1.9 mK (SA = 35.16504 g/kg). The straight line between the two values is an approximation of this library and has no pressure term.
