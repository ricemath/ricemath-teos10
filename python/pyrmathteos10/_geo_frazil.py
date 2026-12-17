# Copyright (c) 2026 Kevin J. Rice
"""Geostrophic, dynamic height and frazil functions over the C library, f64 and f32 forms."""

from __future__ import annotations

import ctypes
import inspect
from typing import TYPE_CHECKING

from pyrmathteos10._errors import check
from pyrmathteos10._native import ERROR_DETAIL, LIB

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

_FRAZIL_OUT = 3


def _signature(names: tuple[str, ...]) -> inspect.Signature:
    kind = inspect.Parameter.POSITIONAL_OR_KEYWORD
    return inspect.Signature([inspect.Parameter(n, kind, annotation=float) for n in names])


def _scalar(name: str, names: tuple[str, ...], doc: str, *, single: bool) -> Callable[..., float]:
    c_float = ctypes.c_float if single else ctypes.c_double
    full = f"{name}_f32" if single else name
    native = getattr(LIB, f"rm_teos10_{full}")
    count = len(names)
    signature = _signature(names)
    native.argtypes = (*([c_float] * count), ctypes.POINTER(c_float), ctypes.POINTER(ERROR_DETAIL))
    native.restype = ctypes.c_int32

    def function(*args: float, **kwargs: float) -> float:
        bound = signature.bind(*args, **kwargs).args
        out = c_float()
        detail = ERROR_DETAIL()
        check(native(*bound, ctypes.byref(out), ctypes.byref(detail)), detail)
        return float(out.value)

    function.__name__ = full
    function.__doc__ = doc
    function.__signature__ = signature  # type: ignore[attr-defined]
    return function


def _triple(
    name: str, names: tuple[str, ...], doc: str, *, single: bool
) -> Callable[..., tuple[float, float, float]]:
    c_float = ctypes.c_float if single else ctypes.c_double
    full = f"{name}_f32" if single else name
    native = getattr(LIB, f"rm_teos10_{full}")
    native.argtypes = (
        *([c_float] * 3),
        ctypes.POINTER(c_float),
        ctypes.POINTER(ERROR_DETAIL),
    )
    native.restype = ctypes.c_int32

    signature = _signature(names)

    def function(*args: float, **kwargs: float) -> tuple[float, float, float]:
        bound = signature.bind(*args, **kwargs).args
        out = (c_float * _FRAZIL_OUT)()
        detail = ERROR_DETAIL()
        check(native(*bound, out, ctypes.byref(detail)), detail)
        return (float(out[0]), float(out[1]), float(out[2]))

    function.__name__ = full
    function.__doc__ = doc
    function.__signature__ = signature  # type: ignore[attr-defined]
    return function


def _strf(name: str, doc: str, *, single: bool) -> Callable[..., tuple[float, ...]]:
    c_float = ctypes.c_float if single else ctypes.c_double
    full = f"{name}_f32" if single else name
    native = getattr(LIB, f"rm_teos10_{full}")
    pointer = ctypes.POINTER(c_float)
    native.argtypes = (
        *([pointer] * 3),
        ctypes.c_size_t,
        c_float,
        pointer,
        ctypes.POINTER(ERROR_DETAIL),
    )
    native.restype = ctypes.c_int32

    def function(
        sa: Sequence[float], ct: Sequence[float], p: Sequence[float], p_ref: float
    ) -> tuple[float, ...]:
        n = len(sa)
        if len(ct) != n or len(p) != n:
            msg = "sa, ct and p must have equal lengths"
            raise ValueError(msg)
        inputs = [(c_float * n)(*values) for values in (sa, ct, p)]
        out = (c_float * max(n, 1))()
        detail = ERROR_DETAIL()
        check(native(*inputs, n, p_ref, out, ctypes.byref(detail)), detail)
        return tuple(float(v) for v in out[:n])

    function.__name__ = full
    function.__doc__ = doc
    return function


_SCALARS = (
    ("coriolis", ("lat",), "Coriolis parameter in 1/s from latitude in degrees."),
    (
        "geostrophic_velocity",
        ("strf_a", "strf_b", "distance", "lat"),
        (
            "Geostrophic velocity in m/s from two streamfunction values (m^2/s^2), "
            "distance in m and latitude."
        ),
    ),
)
_STRFS = (
    (
        "geo_strf_dyn_height_trapz",
        "Dynamic height anomaly of each level in m^2/s^2, trapezoidal rule.",
    ),
    (
        "geo_strf_montgomery_trapz",
        "Montgomery streamfunction of each level in m^2/s^2, trapezoidal rule.",
    ),
)
_TRIPLES = (
    (
        "frazil_ratios_adiabatic",
        ("sa", "p", "w_ih"),
        "Frazil ratios (dSA/dCT, dSA/dP, dCT/dP); P in Pa.",
    ),
    (
        "frazil_properties",
        ("sa_bulk", "h_bulk", "p"),
        "Frazil properties (SA, CT, w_ih) from bulk SA and bulk enthalpy.",
    ),
    (
        "frazil_properties_potential",
        ("sa_bulk", "h_pot_bulk", "p"),
        "Frazil properties (SA, CT, w_ih) from bulk SA and bulk potential enthalpy.",
    ),
)

NAMES = tuple(
    f"{name}{suffix}"
    for name in (*(s[0] for s in _SCALARS), *(s[0] for s in _STRFS), *(t[0] for t in _TRIPLES))
    for suffix in ("", "_f32")
)


def _build() -> dict[str, Callable[..., object]]:
    made: dict[str, Callable[..., object]] = {}
    for single in (False, True):
        suffix = "_f32" if single else ""
        for name, names, doc in _SCALARS:
            made[name + suffix] = _scalar(name, names, doc, single=single)
        for name, doc in _STRFS:
            made[name + suffix] = _strf(name, doc, single=single)
        for name, names, doc in _TRIPLES:
            made[name + suffix] = _triple(name, names, doc, single=single)
    return made


FUNCTIONS = _build()
globals().update(FUNCTIONS)
