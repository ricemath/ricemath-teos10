# Copyright (c) 2026 Kevin J. Rice
"""Dispatch real arguments to plain f64, f32, integer or ratio forms.

Rules:
- All `float`: the plain f64 form, with identical bits.
- All `numpy.float32`: the `_f32` form, detected without importing `numpy`.
- `int` or `fractions.Fraction` in all real arguments: the C `_i64` or `_ratio` form.
- `int` or `fractions.Fraction` mixed with `float`: the plain form with each `int` checked for
  exact representation in `float` (for example `2**53 + 1` is an error).
- `bool` is refused.
"""

from __future__ import annotations

import ctypes
import functools
import importlib
import inspect
import math
import sys
from fractions import Fraction
from typing import TYPE_CHECKING, Any

from pyrmathteos10._number_forms_data import F32_ONLY_SPECS, RATIO_SPECS

if TYPE_CHECKING:
    from collections.abc import Callable

_I64_MIN = -(1 << 63)
_I64_MAX = (1 << 63) - 1
_KIND_MASK = 255
_SHIFT = 8
_ORDER_MAX = (1 << 32) - 1


class _RmRatio(ctypes.Structure):
    """The ctypes mirror of `rm_ratio`: `{ int64_t num; int64_t den; }`."""

    _fields_ = (
        ("num", ctypes.c_int64),
        ("den", ctypes.c_int64),
    )


_I64_CACHE: dict[str, Any] = {}
_RATIO_CACHE: dict[str, Any] = {}


def _is_f32(value: object) -> bool:
    """Return True for `numpy.float32` without importing `numpy`."""
    cls = type(value)
    return cls.__name__ == "float32" and cls.__module__ == "numpy"


def _is_uncertain(value: object) -> bool:
    """Return True for duck-typed uncertain numbers."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def _check_order(name: str, value: object) -> int:
    if not isinstance(value, int) or isinstance(value, bool) or not 0 <= value <= _ORDER_MAX:
        msg = f"{name} must be an int from 0 to {_ORDER_MAX}, got {value!r}"
        raise ValueError(msg)
    return value


def _raise_invalid(position: int, field: str, reason: str) -> None:
    """Raise the active `InvalidInputError` with the C error fields populated."""
    code = 1 + ((position + 1) << _SHIFT)
    pyo3 = sys.modules.get("pyrmathteos10._native_pyo3")
    if pyo3 is not None:
        cls = pyo3.InvalidInputError
        err = cls(f"invalid_input (code {code}): {field}: {reason}")
        err.code = code
        err.kind = 1
        err.kind_name = "invalid_input"
        err.position = position
        err.field = field
        err.reason = reason
        raise err
    errors_mod = importlib.import_module("pyrmathteos10._errors")
    native_mod = importlib.import_module("pyrmathteos10._native")
    detail = native_mod.ERROR_DETAIL()
    detail.code = code
    detail.field = field.encode("utf-8")[:31]
    detail.reason = reason.encode("utf-8")[:127]
    raise errors_mod.InvalidInputError(code, detail)


def _check_c_status(code: int, detail: object) -> None:
    """Raise the active package error class when a C call returns a non-zero status."""
    if code == 0:
        return
    pyo3 = sys.modules.get("pyrmathteos10._native_pyo3")
    if pyo3 is not None:
        native_mod = importlib.import_module("pyrmathteos10._native")
        kind = code & _KIND_MASK
        raw_name = native_mod.LIB.rm_teos10_error_kind_name(code)
        kind_name = raw_name.decode("utf-8") if raw_name else ""
        position = (code >> _SHIFT) - 1 if code >> _SHIFT else None
        field = bytes(detail.field).decode("utf-8", "replace")  # type: ignore[attr-defined]
        reason = bytes(detail.reason).decode("utf-8", "replace")  # type: ignore[attr-defined]
        cls = pyo3.CLASSES.get(kind, pyo3.Teos10Error)
        err = cls(f"{kind_name} (code {code}): {field}: {reason}")
        err.code = code
        err.kind = kind
        err.kind_name = kind_name
        err.position = position
        err.field = field
        err.reason = reason
        raise err
    errors_mod = importlib.import_module("pyrmathteos10._errors")
    errors_mod.check(code, detail)


def _int_to_f64(value: int, position: int, field: str) -> float:
    """Convert an integer to `float` only when `float` holds it with no rounding."""
    try:
        as_float = float(value)
    except OverflowError:
        _raise_invalid(position, field, "integer is outside the range of f64")
    if not math.isfinite(as_float) or int(as_float) != value:
        _raise_invalid(position, field, "integer cannot be held exactly in f64")
    return as_float


def _fraction_to_f64(value: Fraction, position: int, field: str) -> float:
    """Convert a `Fraction` to `float`, raising `InvalidInputError` on overflow."""
    try:
        as_float = float(value)
    except OverflowError:
        _raise_invalid(position, field, "ratio is outside the range of f64")
    if not math.isfinite(as_float):
        _raise_invalid(position, field, "ratio is not finite in f64")
    return as_float


def _call_i64(
    name: str,
    orders: list[int],
    reals: list[int],
    reals_n: tuple[str, ...],
) -> float:
    """Call `rm_teos10_<name>_i64` through the loaded C library."""
    native_mod = importlib.import_module("pyrmathteos10._native")
    ERROR_DETAIL, LIB = native_mod.ERROR_DETAIL, native_mod.LIB

    offset = len(orders)
    for idx, val in enumerate(reals):
        if not _I64_MIN <= val <= _I64_MAX:
            _raise_invalid(offset + idx, reals_n[idx], "integer is outside the range of i64")

    native = _I64_CACHE.get(name)
    if native is None:
        native = getattr(LIB, f"rm_teos10_{name}_i64")
        native.argtypes = (
            *([ctypes.c_uint32] * len(orders)),
            *([ctypes.c_int64] * len(reals)),
            ctypes.POINTER(ctypes.c_double),
            ctypes.POINTER(ERROR_DETAIL),
        )
        native.restype = ctypes.c_int32
        _I64_CACHE[name] = native

    out = ctypes.c_double()
    detail = ERROR_DETAIL()
    code = native(*orders, *reals, ctypes.byref(out), ctypes.byref(detail))
    _check_c_status(code, detail)
    return float(out.value)


def _call_ratio(
    name: str,
    orders: list[int],
    reals: list[int | Fraction],
    reals_n: tuple[str, ...],
) -> float:
    """Call `rm_teos10_<name>_ratio` through the loaded C library."""
    native_mod = importlib.import_module("pyrmathteos10._native")
    ERROR_DETAIL, LIB = native_mod.ERROR_DETAIL, native_mod.LIB

    offset = len(orders)
    c_ratios: list[_RmRatio] = []
    for idx, val in enumerate(reals):
        if isinstance(val, int):
            num, den = val, 1
        else:
            num, den = val.numerator, val.denominator
        if not (_I64_MIN <= num <= _I64_MAX and _I64_MIN <= den <= _I64_MAX):
            _raise_invalid(offset + idx, reals_n[idx], "ratio components exceed i64")
        c_ratios.append(_RmRatio(num, den))

    native = _RATIO_CACHE.get(name)
    if native is None:
        native = getattr(LIB, f"rm_teos10_{name}_ratio")
        native.argtypes = (
            *([ctypes.c_uint32] * len(orders)),
            *([_RmRatio] * len(reals)),
            ctypes.POINTER(ctypes.c_double),
            ctypes.POINTER(ERROR_DETAIL),
        )
        native.restype = ctypes.c_int32
        _RATIO_CACHE[name] = native

    out = ctypes.c_double()
    detail = ERROR_DETAIL()
    code = native(*orders, *c_ratios, ctypes.byref(out), ctypes.byref(detail))
    _check_c_status(code, detail)
    return float(out.value)


def _convert_mixed(
    reals: list[object],
    offset: int,
    reals_n: tuple[str, ...],
) -> list[object]:
    """Convert mixed real arguments to floats, checking every `int` for exactness."""
    converted: list[object] = []
    for idx, x in enumerate(reals):
        if isinstance(x, int):
            converted.append(_int_to_f64(x, offset + idx, reals_n[idx]))
        elif isinstance(x, Fraction):
            converted.append(_fraction_to_f64(x, offset + idx, reals_n[idx]))
        elif _is_f32(x):
            converted.append(float(x))  # type: ignore[arg-type]
        else:
            converted.append(x)
    return converted


def _dispatch_exact(
    name: str,
    plain: Callable[..., object],
    spec: tuple[tuple[str, ...], tuple[str, ...], str, bool, bool],
    bound: dict[str, object],
    reals: list[object],
) -> object:
    """Dispatch a call containing at least one `int` or `Fraction` real argument."""
    orders_n, reals_n, _mode, has_i64, _has_f32 = spec
    if all(isinstance(x, (int, Fraction)) for x in reals):
        orders = [_check_order(n, bound[n]) for n in orders_n]
        if has_i64 and all(isinstance(x, int) for x in reals):
            return _call_i64(name, orders, reals, reals_n)  # type: ignore[arg-type]
        return _call_ratio(name, orders, reals, reals_n)  # type: ignore[arg-type]
    converted = _convert_mixed(reals, len(orders_n), reals_n)
    return plain(*(bound[n] for n in orders_n), *converted)


def _dispatch_ratio(
    name: str,
    plain: Callable[..., object],
    single_fn: Callable[..., object] | None,
    spec: tuple[tuple[str, ...], tuple[str, ...], str, bool, bool],
    bound: dict[str, object],
) -> object:
    """Dispatch a bound call for a function in `RATIO_SPECS`."""
    orders_n, reals_n, _mode, _has_i64, has_f32 = spec
    reals = [bound[n] for n in reals_n]
    if any(_is_uncertain(x) for x in reals):
        return plain(*(bound[n] for n in (*orders_n, *reals_n)))
    if any(isinstance(x, bool) for x in reals):
        msg = f"{name}: bool is not a real number"
        raise TypeError(msg)
    if all(type(x) is float for x in reals):
        return plain(*(bound[n] for n in (*orders_n, *reals_n)))
    if has_f32 and single_fn is not None and all(_is_f32(x) for x in reals):
        return single_fn(
            *(bound[n] for n in orders_n),
            *(float(x) for x in reals),  # type: ignore[arg-type]
        )
    if any(isinstance(x, (int, Fraction)) for x in reals):
        return _dispatch_exact(name, plain, spec, bound, reals)
    converted = [float(x) if _is_f32(x) else x for x in reals]  # type: ignore[arg-type]
    return plain(*(bound[n] for n in orders_n), *converted)


def wrap(
    name: str,
    plain: Callable[..., object],
    single_fn: Callable[..., object] | None,
) -> Callable[..., object]:
    """Wrap a plain public function with number-form dispatch."""
    if name in RATIO_SPECS:
        spec = RATIO_SPECS[name]
        orders_n, reals_n = spec[0], spec[1]
        kind = inspect.Parameter.POSITIONAL_OR_KEYWORD
        signature = inspect.Signature([inspect.Parameter(n, kind) for n in (*orders_n, *reals_n)])
        n_reals = len(reals_n)
        no_orders = not orders_n

        @functools.wraps(plain)
        def function(*args: object, **kwargs: object) -> object:
            if (
                no_orders
                and not kwargs
                and len(args) == n_reals
                and all(type(x) is float for x in args)
            ):
                return plain(*args)
            bound = signature.bind(*args, **kwargs).arguments
            return _dispatch_ratio(name, plain, single_fn, spec, bound)

        return function

    if name in F32_ONLY_SPECS:
        orders_n, reals_n = F32_ONLY_SPECS[name]
        kind = inspect.Parameter.POSITIONAL_OR_KEYWORD
        signature = inspect.Signature([inspect.Parameter(n, kind) for n in (*orders_n, *reals_n)])

        @functools.wraps(plain)
        def f32_dispatch(*args: object, **kwargs: object) -> object:
            bound = signature.bind(*args, **kwargs).arguments
            reals = [bound[n] for n in reals_n]
            if any(isinstance(x, bool) for x in reals):
                msg = f"{name}: bool is not a real number"
                raise TypeError(msg)
            if single_fn is not None and all(_is_f32(x) for x in reals):
                return single_fn(
                    *(bound[n] for n in orders_n),
                    *(float(x) for x in reals),  # type: ignore[arg-type]
                )
            return plain(*args, **kwargs)

        return f32_dispatch

    return plain


def wrap_f32(name: str, plain: Callable[..., object]) -> Callable[..., object]:
    """Wrap an `_f32` function so `bool` is refused in real arguments."""
    base = name.removesuffix("_f32")
    if base in RATIO_SPECS:
        orders_n, reals_n = RATIO_SPECS[base][0], RATIO_SPECS[base][1]
    elif base in F32_ONLY_SPECS:
        orders_n, reals_n = F32_ONLY_SPECS[base]
    else:
        return plain
    kind = inspect.Parameter.POSITIONAL_OR_KEYWORD
    signature = inspect.Signature([inspect.Parameter(n, kind) for n in (*orders_n, *reals_n)])

    @functools.wraps(plain)
    def function(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        if any(isinstance(bound[n], bool) for n in reals_n):
            msg = f"{name}: bool is not a real number"
            raise TypeError(msg)
        return plain(*args, **kwargs)

    return function
