# pyrmathteos10: notes for Python users

## Number types

A scalar function accepts a `float`, an `int` or a number that converts to a float.
It returns a `float`.
A `bool` is an `int`, thus a floating argument accepts it.
A `str` or `None` causes an error (see "Backend in use").

## The f32 forms

Each function has a twin with the suffix `_f32`, for example `rho` and `rho_f32`.
The twin rounds its floating inputs to f32 and calculates in f32.
It returns a Python `float` that holds the f32 result exactly.

```python
import pyrmathteos10 as rm

print(rm.rho(35.0, 10.0, 1000.0))
print(rm.rho_f32(35.0, 10.0, 1000.0))
```

## Derivative orders

The orders of `gibbs` (`ns`, `nt`, `np`) and `gibbs_ice` (`nt`, `np`) must be `int` values.
A `bool`, a `float` or a negative number raises `ValueError`.
A total order of more than 2 raises `InvalidInputError`.

## Sequences and buffers

Only `n_squared_profile` and `n_squared_profile_f32` accept sequences.
You can give a `list`, a `tuple`, an `array.array` or a `memoryview`.
The three sequences must have equal lengths, or the function raises `ValueError`.
The result is a frozen dataclass `Profile` with two tuples, `n2` and `p_mid`.
Each tuple is one item shorter than the inputs.

```python
from array import array

import pyrmathteos10 as rm

sa = array("d", [35.0, 35.1, 35.2])
profile = rm.n_squared_profile(sa, [10.0, 8.0, 5.0], (0.0, 500.0, 1000.0), 9.81)
print(profile.n2, profile.p_mid)
```

The scalar functions accept one value for each argument.
The package does not need NumPy.

## NaN and infinity

An input that is NaN or infinite raises `InvalidInputError`.
The functions do not return NaN to show an error.
In an `_f32` form, a value that is too large for f32 is infinite and thus not valid.

```python
import math

import pyrmathteos10 as rm

try:
    rm.rho(35.0, math.nan, 1000.0)
except rm.InvalidInputError as error:
    print(error.field, error.reason)
```

## Errors

| Exception | Also a subclass of | Rust error | C status |
|---|---|---|---|
| `InvalidInputError` | `ValueError` | `Error::InvalidInput` | 1 |
| `NoValueError` | `ArithmeticError` | `Error::NoValue` | 2 |
| `NoConvergenceError` | `ArithmeticError` | `Error::NoConvergence` | 3 |

`Teos10Error` is the base class of these three exceptions.
Each one has the attributes `code`, `kind`, `kind_name`, `position`, `field` and `reason`.
The low byte of `code` is `kind`, which is the C status.
`position` is the index of the incorrect argument, from 0, or `None`.
`LibraryNotFoundError` is an `OSError` and not a `Teos10Error`.

```python
import pyrmathteos10 as rm

try:
    rm.rho_t(35.0, 10.0, -1.0)
except ValueError as error:
    print(error.kind, error.position, error.field)
```

## Keyword arguments and defaults

You can give each argument by position or by name.
No argument has a default value.

```python
import pyrmathteos10 as rm

print(rm.rho(p=1000.0, sa=35.0, ct=10.0))
```

## Threads and the GIL

The compiled module releases the GIL while the Rust core calculates.
The ctypes layer also releases the GIL during a call of the C library.
Each call has its own error data.
Tests run calls in eight threads and get the same bits as serial calls.

## Backend in use

The package uses the compiled module `pyrmathteos10._native_pyo3` when Python can import it.
A wheel holds this module.
Otherwise the package uses the ctypes layer over the C library.
Both have the same public names, signatures and exception class names.

```python
import pyrmathteos10 as rm

print(rm.rho.__module__)
```

The compiled module prints `pyrmathteos10._native_pyo3`.
The ctypes layer prints `pyrmathteos10._functions`.

Some incorrect types act differently in the two backends:

- For a `str` argument, the compiled module raises `TypeError`.
  The ctypes layer raises `ctypes.ArgumentError`.
- The compiled module also accepts a generator as a profile input.
  The ctypes layer needs a sequence that has a length.

## Differences from the Rust API

- Rust functions are generic over `f64` and `f32`. Python uses the `_f32` suffix.
- Rust functions return `Result`. Python functions raise exceptions.
- Rust `n_squared_profile` writes to two output slices. Python returns a `Profile`.
- Python raises a plain `ValueError` for profile inputs of different lengths.
- The function names, argument names and units are the same.

## Units

`sa` is in g/kg and `sp` has no dimension.
`t`, `pt` and `ct` are in degrees Celsius.
`p` is sea pressure in dbar.
The docstring of each function gives the unit of its result.

## Version

`rm.__version__` gives the version of the Rust library.

## Source package and free-threaded Python

The workflow `wheels.yml` builds the source package with `maturin sdist`. It holds the Rust sources and no built C library: the module file `_native_pyo3` keeps the exported C functions, and the ctypes layer loads them from that file when no other C library is found.
The free-threaded wheel for Python 3.14t is built with `--no-default-features --features free-threaded`, because PyO3 does not support the free-threaded build below 3.14 and the abi3 wheels cannot be used with it.
Both kinds of file are uploaded as artifacts with names that start with `extra-`; the publish job takes only `wheels-*`.
