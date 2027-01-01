# Function descriptions for assistants

`functions.json` describes every plain function exported by `pyrmathteos10`. Its
`forms` list contains the exported precision variants rather than separate entries.
Python accepts uncertain numbers through the same function; it does not export
separate `_u` or `_propagate` functions.

The quantities, units and meanings follow `docs/pages/functions.md`, the Python
function reference, `spec/`, and `docs/methods/`. Pressure arguments are sea pressure
in dbar; pressure derivatives are per Pa. In particular, the frazil functions take
sea pressure in dbar, as their Rust API documents. The Python reference's Pa label
for those three arguments is inconsistent with that API. Gibbs derivative units
depend on the derivative orders, as stated in the output unit expression.

`source` is a work key from `docs/bibliography/works.toml` when the function register
identifies that source. `definition` and `derivation` refer to the corresponding
method or composition in the repository. They do not assert that a publication was
read. The bibliography retains the source reading status and any missing citations.
The catalog adds no source claims. No function-specific notice is labeled in the
root README, so entries do not add a notice.

`whole_task` identifies calls that directly answer a quantity or conversion
question. The two general Gibbs functions are lower-level building blocks. For
multiple-output tuples, the `outputs` order is the tuple order. The `Profile`
result is an object with its `n2` and `p_mid` fields.

`questions.tsv` contains questions from every group, without function names. The
checker uses the supplied weighted word search; each expected function must occur
in its first three results. Improve descriptions or aliases when a question fails.

With the C library built, refresh examples and the package copy with:

```sh
PYTHONPATH=python RICEMATH_TEOS10_LIB="$PWD/target/release/libricemath_teos10_capi.so" \
  python3 tools/check_assistant.py pyrmathteos10 --write
```

Run the same command without `--write` to check all examples, entries and questions.
Use `--self-test` to verify rejection of a missing entry, a false result and an
unmatched question. Each entry occupies one JSON line to keep both copies within
the task's line budget.

The wheel includes `pyrmathteos10/assistant.json`. The resource test opens it through
`importlib.resources.files` and compares its bytes with the documented catalog.
The gate runs that test again with the installed wheel's interpreter and isolation
enabled, so it cannot accidentally read the source package instead.
