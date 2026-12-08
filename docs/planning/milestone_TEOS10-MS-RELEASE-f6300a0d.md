# Milestone TEOS10-MS-RELEASE-f6300a0d: Release: the next version

- TEOS10-MUTANTS-4-FREEZING | Teos10 tests: kill the 28 mutants that the tests do not catch in src/freezing.rs. | 7a6f9f28e409573d054dca4ca8268875f1e2bad6
- TEOS10-MUTANTS-5-CT-PROPS-FLOAT | Teos10 tests: kill the 9 mutants that the tests do not catch in src/ct_props.rs and src/float.rs. | 4a416e34ac14ece6c8c122f7db12342961c85d8b
- TEOS10-PYTHON-PYO3-PYRMATHTEOS10 | Python pyrmathteos10 by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - TEOS10-PYTHON-PYO3-PYRMATHTEOS10-1 | pyrmathteos10 pyo3 (a): Cargo package python/pyo3 and the exception classes | 6bfca4788724c7feebe149d24bfd78387139b4e0
    - TEOS10-PYTHON-WHEEL-PYRMATHTEOS10 | Python wheel pyrmathteos10: the Rust C library inside a platform wheel, import package pyrmathteos10, gate step, wheel workflow | 122606bbb5e5edfa3940561ee6c978ee3ff5e203
  - TEOS10-PYTHON-PYO3-PYRMATHTEOS10-2 | pyrmathteos10 pyo3 (b): every public function of the ctypes package in the pyo3 module | 6e4c1c3cb7035a6b95d9eb181605b4be8d814a7c
  - TEOS10-PYTHON-PYO3-PYRMATHTEOS10-3 | pyrmathteos10 pyo3 (c): replay through pyo3, import switch, maturin wheel, CI workflow and docs | e3dc8e4eee703d0ca240ee7eb52ae5379c299665
