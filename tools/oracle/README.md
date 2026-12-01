# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and gsw (the owner's oracle Python,
`/home/kevin/my_code/ricemath-oracles/bin/python`). The gate does not run them; it checks their output
with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `coefficients.py` | The coefficients of the pure-water and saline parts of the seawater Gibbs function, the ice Gibbs function constants and the TEOS-10 constants (`PROVENANCE.md`). |
| `formulas.py` | Route O (the definition of each function on the Gibbs functions in mpmath at 60 digits, Newton roots) and route S (Horner value with `mp.diff`, secant roots from another start); the scale of each row from perturbations. |
| `gen_fixtures.py` | The grids, the input error rows, the scales, the tolerance factors and route X (the gsw package). Writes `values.tsv`, `values_f32.tsv`, `MANIFEST` and, with `--write-rust`, `src/generated/coefficients.rs` (without it, it checks that file). It stops when routes O and S differ, when an exact gsw value differs from route O, or when a row cannot be computed. |

Run from the repository root (about 2.5 minutes with 12 worker processes):

```
nice -n 10 /home/kevin/my_code/ricemath-oracles/bin/python -I -W ignore tools/oracle/gen_fixtures.py --date YYYY-MM-DD --write-rust
python3 -I tools/check_fixtures.py
```

A change of `coefficients.py`, `formulas.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so
the gate fails until the generator is run again. Function rows do not run it and do not edit this
directory.
