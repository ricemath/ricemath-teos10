# Methods of batch.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the definition or derivation. No source was read for these functions (`read: none` in the register); a Definition or Derivation line gives the full argument from the starting equations. The functions of the forms `_u`, `_propagate` and `_batch` have the method of the plain function.

## batch_kernel

What it calculates: The name of the kernel that runs the batch lanes.

Equation:

```text
"scalar", "avx2" or "neon"
```

Steps: With the `simd` feature and `simd::available()` it returns "neon" on aarch64 and "avx2" otherwise; else "scalar".

Range and errors: No arguments, no error.

Definition: A helper that reports which kernel is in use; it calls no formula.
