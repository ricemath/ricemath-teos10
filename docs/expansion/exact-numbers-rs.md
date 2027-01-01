# Exact numbers in the Rust sources

An exact number has no measurement in it: an integer, a fraction of two integers in a formula
(1/2, 4/405), a number that a standard defines, a mathematical constant (pi, ln 10). It is
rounded to the float type one time only. The gate step `tools/gate.d/15-exact-numbers.sh` runs
`tools/check_exact_numbers.py` on the files of `tools/exact_scope.txt`.

## Rule, parts a to g

- a. A fraction is two integers and one division in the float type (`1.0 / 3.0`), never
  `0.3333333333333333`.
- b. Combine exact factors before the rounding: (2/3) * (9/4) is the one fraction 3/2.
- c. Fewest roundings: for 1/q divide by the integer (`x / 3.0`); else multiply by one constant.
- d. An integer exponent is a product or `powi`; 1/2 is `sqrt`, 1/3 is `cbrt`; another fixed
  p/q is `pow` with the one constant.
- e. A mathematical constant comes from `core::f64::consts` (or `f32`), or it is one constant with
  17 significant digits and its exact formula in a comment. A number that a standard defines has
  all its digits.
- f. A power of ten is `1eN` with N of 0 or more; never a negative power of ten: divide
  (`x / 1e7`).
- g. A measured, fitted or chosen number is not exact: it is written as the source prints it,
  with the mark `cited`.

## What the check reads

Of each file it reads the code up to a line that is `#[cfg(test)]`: not comments, not strings,
raw strings or character literals. A decimal literal (decimal point, exponent or float suffix)
passes when its value is an integer or has a power of two as denominator (`2.0`, `0.125`,
`1e3`), or when a mark covers it. Integers, hexadecimal, octal and binary literals, tuple
indexes, ranges and method calls on an integer are not decimal literals.

## Marks

- `// cited: <source>` on the line, or `// cited-begin: <source>` ... `// cited-end`: a number of
  rule g with the citation of its documentation.
- `// exact-ok: <reason>` on the line: only a tolerance or a limit of an algorithm.
- `// exact-ok-begin: <reason>` ... `// exact-ok-end`: only a table of constants of rule e; the
  reason gives the formula or the generator.

A mark with no text after the colon stops the check.

## Scope

`tools/exact_scope.txt` holds 17 hand-written files that pass. A task that adds a source file
with new functions adds its path there. `python3 -I tools/check_exact_numbers.py --report
<files>` prints the number of refused literals of each file.

## Files not in the scope (refused literals)

For a later task; these files are not changed by the task that added the check.

| File | Refused literals |
| --- | --- |
| src/stability.rs | 12 |
| src/freezing.rs | 11 |
| src/constants.rs | 4 |
| src/gibbs.rs | 4 |
| src/ice.rs | 4 |
| src/freezing_air.rs | 3 |
| src/uncertain.rs | 3 |
| src/conservative.rs | 2 |
| src/frazil.rs | 1 |
| src/geostrophy.rs | 1 |

Total: 45 literals in 10 files. The files of `src/generated/` are written by a tool and stay out.
