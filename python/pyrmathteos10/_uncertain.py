# Copyright (c) 2026 Kevin J. Rice
"""Uncertain numbers for the scalar functions, through the C `_propagate` functions.

An uncertain number is any object with the number attributes `nominal` and `std_dev`. A wrapped
function first runs the plain call. Only when the plain call finds an argument that is not a
number does this module look for the two attributes. It gets value, gradient, notes and the
std_dev check from the C function, and builds the result with the operators of the caller's
objects: value + sum of g[i] * (x[i] - x[i].nominal). The package does not import any package of
uncertain numbers.

Two inputs are correlated when their type has a `covariance(other)` method; the C call then gets
their correlation matrix.
"""

from __future__ import annotations

import ctypes
import functools
import importlib
import inspect
import math
import warnings
from typing import TYPE_CHECKING

from pyrmathteos10._table import TABLE

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

_ORDER_MAX = 2**32 - 1
_NEAR_LIMIT = 1
_UNAVAILABLE = 2
_KIND_MASK = 255
_SHIFT = 8

# Name -> (order names, float names, output field names) of the functions that are not in TABLE.
_EXTRA: dict[str, tuple[tuple[str, ...], tuple[str, ...], tuple[str, ...]]] = {
    "coriolis": ((), ("lat",), ()),
    "geostrophic_velocity": ((), ("strf_a", "strf_b", "distance", "lat"), ()),
    "melting_ice_into_seawater": ((), ("sa", "ct", "p", "w_ih", "t_ih"), ("sa", "ct")),
    "ct_freezing_first_derivatives": ((), ("sa", "p"), ("d_sa", "d_p")),
    "ct_first_derivatives": ((), ("sa", "pt"), ("d_sa", "d_pt")),
    "pt_first_derivatives": ((), ("sa", "ct"), ("d_sa", "d_ct")),
    "ct_first_derivatives_wrt_t": ((), ("sa", "t", "p"), ("d_sa", "d_t", "d_p")),
    "frazil_ratios_adiabatic": (
        (),
        ("sa", "p", "w_ih"),
        ("d_sa_d_ct", "d_sa_d_p", "d_ct_d_p"),
    ),
    "frazil_properties": ((), ("sa_bulk", "h_bulk", "p"), ("sa", "ct", "w_ih")),
    "frazil_properties_potential": (
        (),
        ("sa_bulk", "h_pot_bulk", "p"),
        ("sa", "ct", "w_ih"),
    ),
}
_SPECS: dict[str, tuple[tuple[str, ...], tuple[str, ...], tuple[str, ...]]] = {
    **{name: (orders, floats, ()) for name, orders, floats in TABLE},
    **_EXTRA,
}
# The array functions: an uncertain number in an array is an error (batch arrays are not in scope).
ARRAY_NAMES = (
    "n_squared_profile",
    "geo_strf_dyn_height_trapz",
    "geo_strf_montgomery_trapz",
)


class NearLimitWarning(UserWarning):
    """An input is within 2 standard deviations of its limit, or the point is near a corner."""


class UncertainResult:
    """The fields of an uncertain result; an unavailable field is None.

    The reason of each unavailable field is in `unavailable`. The result unpacks and indexes like
    a tuple, and each field is also an attribute with the name of the field.
    """

    def __init__(
        self,
        values: tuple[object, ...],
        fields: tuple[str, ...],
        unavailable: dict[str, str],
    ) -> None:
        """Keep the values, the field names and the reason of each unavailable field."""
        self.values = values
        self.fields = fields
        self.unavailable = unavailable
        for field, value in zip(fields, values, strict=True):
            setattr(self, field, value)

    def __iter__(self) -> Iterator[object]:
        """Iterate over the fields in order."""
        return iter(self.values)

    def __len__(self) -> int:
        """Return the number of fields."""
        return len(self.values)

    def __getitem__(self, index: int) -> object:
        """Return one field by position."""
        return self.values[index]

    def __repr__(self) -> str:
        """Show each field and the reason of each unavailable field."""
        body = ", ".join(f"{n}={v!r}" for n, v in zip(self.fields, self.values, strict=True))
        gone = ", ".join(f"{n}: {r}" for n, r in self.unavailable.items())
        return f"UncertainResult({body}; unavailable: {{{gone}}})"


def _is_uncertain(value: object) -> bool:
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def _std_dev(value: object) -> float:
    """Return a std_dev as a float; the C call refuses a negative, infinite or NaN one."""
    try:
        return float(value)  # type: ignore[arg-type]
    except (TypeError, ValueError):
        return math.nan


def _call_c(
    name: str,
    *,
    single: bool,
    orders: list[int],
    columns: tuple[list[float], list[float], list[float] | None],
    count: int,
) -> tuple[list[float], list[float], list[int], list[float]]:
    # The C library loads here, so the pyo3 wheel imports this module without it.
    check = importlib.import_module("pyrmathteos10._errors").check
    native_module = importlib.import_module("pyrmathteos10._native")
    ERROR_DETAIL, LIB = native_module.ERROR_DETAIL, native_module.LIB

    values, sds, corr = columns
    ctype = ctypes.c_float if single else ctypes.c_double
    n = len(values)
    pointer = ctypes.POINTER(ctype)
    native = getattr(LIB, f"rm_teos10_{name}_propagate{'_f32' if single else ''}")
    native.argtypes = (
        *([ctypes.c_uint32] * len(orders)),
        *([pointer] * 3),
        pointer,
        pointer,
        ctypes.POINTER(ctypes.c_int32),
        pointer,
        ctypes.POINTER(ERROR_DETAIL),
    )
    native.restype = ctypes.c_int32
    v_arr = (ctype * n)(*values)
    s_arr = (ctype * n)(*sds)
    c_arr = (ctype * (n * n))(*corr) if corr is not None else None
    o_val = (ctype * count)()
    o_sd = (ctype * count)()
    o_note = (ctypes.c_int32 * count)()
    o_grad = (ctype * (count * n))()
    detail = ERROR_DETAIL()
    code = native(*orders, v_arr, s_arr, c_arr, o_val, o_sd, o_note, o_grad, ctypes.byref(detail))
    check(code, detail)
    return list(o_val), list(o_sd), list(o_note), list(o_grad)


def _correlation(args: list[object], sds: list[float]) -> list[float] | None:
    """Return the row-major correlation matrix from `covariance`, or None if independent."""
    n = len(args)
    matrix = [1.0 if i == j else 0.0 for i in range(n) for j in range(n)]
    found = False
    for i in range(n):
        for j in range(i + 1, n):
            a, b = args[i], args[j]
            cov_of = getattr(a, "covariance", None)
            if not (_is_uncertain(a) and _is_uncertain(b) and callable(cov_of)):
                continue
            if sds[i] == 0.0 or sds[j] == 0.0:
                continue
            r = float(cov_of(b)) / (sds[i] * sds[j])  # type: ignore[arg-type]
            if r != 0.0:
                matrix[i * n + j] = matrix[j * n + i] = r
                found = True
    return matrix if found else None


def _uncertain_call(
    name: str,
    *,
    single: bool,
    args: tuple[object, ...],
    kwargs: dict[str, object],
    signature: inspect.Signature,
) -> object:
    check_order = importlib.import_module("pyrmathteos10._functions").check_order
    orders_n, floats_n, fields = _SPECS[name]
    bound = signature.bind(*args, **kwargs).arguments
    orders = [check_order(n, bound[n]) for n in orders_n]
    inputs = [bound[n] for n in floats_n]
    values: list[float] = []
    sds: list[float] = []
    for x in inputs:
        if _is_uncertain(x):
            values.append(float(x.nominal))
            sds.append(_std_dev(x.std_dev))
        else:
            values.append(float(x))
            sds.append(0.0)
    count = max(len(fields), 1)
    vals, _, notes, grad = _call_c(
        name,
        single=single,
        orders=orders,
        columns=(values, sds, _correlation(inputs, sds)),
        count=count,
    )
    unavailable: dict[str, str] = {}
    out: list[object] = []
    for k in range(count):
        label = fields[k] if fields else name
        note = notes[k]
        if note & _KIND_MASK == _UNAVAILABLE:
            unavailable[label] = "the std_dev is unavailable at this point"
            out.append(None)
            continue
        if note & _KIND_MASK == _NEAR_LIMIT:
            where = (note >> _SHIFT) - 1
            who = floats_n[where] if 0 <= where < len(floats_n) else "an input"
            warnings.warn(
                NearLimitWarning(f"{name}: input {who} is near its limit or a corner"),
                stacklevel=4,
            )
        total: object = vals[k]
        for i, x in enumerate(inputs):
            if _is_uncertain(x):
                total = total + grad[k * len(inputs) + i] * (x - x.nominal)
        out.append(total)
    if not fields:
        return out[0]
    return UncertainResult(tuple(out), fields, unavailable)


def wrap(name: str, plain: Callable[..., object], *, single: bool) -> Callable[..., object]:
    """Return `plain` with a fallback for uncertain arguments; the plain path is unchanged."""
    if name not in _SPECS:
        return plain
    orders_n, floats_n, _ = _SPECS[name]
    kind = inspect.Parameter.POSITIONAL_OR_KEYWORD
    signature = inspect.Signature([inspect.Parameter(n, kind) for n in (*orders_n, *floats_n)])

    @functools.wraps(plain)
    def function(*args: object, **kwargs: object) -> object:
        try:
            return plain(*args, **kwargs)
        except (TypeError, ctypes.ArgumentError):
            if not any(_is_uncertain(a) for a in (*args, *kwargs.values())):
                raise
        return _uncertain_call(name, single=single, args=args, kwargs=kwargs, signature=signature)

    return function


def wrap_array(plain: Callable[..., object]) -> Callable[..., object]:
    """Return `plain` with a clear type error for an uncertain number in an array input."""

    @functools.wraps(plain)
    def function(*args: object, **kwargs: object) -> object:
        try:
            return plain(*args, **kwargs)
        except (TypeError, ctypes.ArgumentError):
            for a in (*args, *kwargs.values()):
                items = a if isinstance(a, (list, tuple)) else ()
                if _is_uncertain(a) or any(_is_uncertain(i) for i in items):
                    msg = (
                        "uncertain numbers are not supported in array inputs of "
                        f"{plain.__name__}; pass plain numbers"
                    )
                    raise TypeError(msg) from None
            raise

    return function
