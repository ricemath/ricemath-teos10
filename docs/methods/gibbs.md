# Methods of gibbs.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the definition or derivation. No source was read for these functions unless the section says so (`read: none` in the register). The functions of the forms `_u` and `_propagate` have the method of the plain function.

## gibbs

What it calculates: Specific Gibbs energy of seawater or one of its derivatives (ns, nt, np), J/kg per (g/kg)^ns K^nt Pa^np.

Equation:

```text
g(SA, t, p) as the sum of a pure-water fit and a saline fit; derivative (ns, nt, np) of the same expression
```

Steps: Checks that ns, nt, np <= 2 and ns + nt + np <= 2 (else `InvalidInput` order), then `check_state` (sa, t, p), and sa > 0 when ns >= 1; evaluates `gibbs_unchecked` and passes it through `value`.

Range and errors: order sum at most 2; sa finite and >= 0 (> 0 when ns >= 1), t finite, p finite and >= 0 (`Error::InvalidInput` naming `order`, `sa`, `t`, `p`); `Error::NoValue` when the result is not finite.

Source: none read. The coefficients are fitted values written in the seed session and checked against gsw values only (`PROVENANCE.md`); a fit cannot be derived, so the function stays on the gap list until the IAPWS releases are read.
