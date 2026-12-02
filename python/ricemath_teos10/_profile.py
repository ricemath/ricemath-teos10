# Copyright (c) 2026 Kevin J. Rice
"""Profile arrays over the C library, with caller-owned outputs and error details."""

from __future__ import annotations

import ctypes
from dataclasses import dataclass
from typing import TYPE_CHECKING

from ricemath_teos10._errors import check
from ricemath_teos10._native import ERROR_DETAIL, LIB

if TYPE_CHECKING:
    from collections.abc import Sequence


@dataclass(frozen=True)
class Profile:
    """Buoyancy frequency squared in 1/s^2 and midpoint sea pressure in dbar."""

    n2: tuple[float, ...]
    p_mid: tuple[float, ...]


for _single in (False, True):
    _float = ctypes.c_float if _single else ctypes.c_double
    _native = getattr(
        LIB,
        "rm_teos10_n_squared_profile_f32" if _single else "rm_teos10_n_squared_profile",
    )
    _pointer = ctypes.POINTER(_float)
    _native.argtypes = (
        _pointer,
        _pointer,
        _pointer,
        ctypes.c_size_t,
        _float,
        _pointer,
        _pointer,
        ctypes.POINTER(ERROR_DETAIL),
    )
    _native.restype = ctypes.c_int32


def _run(
    sa: Sequence[float],
    ct: Sequence[float],
    p: Sequence[float],
    grav: float,
    *,
    single: bool,
) -> Profile:
    n = len(sa)
    if len(ct) != n or len(p) != n:
        msg = "sa, ct and p must have equal lengths"
        raise ValueError(msg)
    c_float = ctypes.c_float if single else ctypes.c_double
    inputs = [(c_float * n)(*values) for values in (sa, ct, p)]
    outputs = [(c_float * max(n - 1, 1))() for _ in range(2)]
    detail = ERROR_DETAIL()
    native = LIB.rm_teos10_n_squared_profile_f32 if single else LIB.rm_teos10_n_squared_profile
    code = native(*inputs, n, grav, *outputs, ctypes.byref(detail))
    check(code, detail)
    return Profile(tuple(outputs[0][: n - 1]), tuple(outputs[1][: n - 1]))


def n_squared_profile(
    sa: Sequence[float],
    ct: Sequence[float],
    p: Sequence[float],
    grav: float,
) -> Profile:
    """Return adjacent-bottle N^2 (1/s^2) and midpoint pressures (dbar) in f64."""
    return _run(sa, ct, p, grav, single=False)


def n_squared_profile_f32(
    sa: Sequence[float],
    ct: Sequence[float],
    p: Sequence[float],
    grav: float,
) -> Profile:
    """Return adjacent-bottle N^2 (1/s^2) and midpoint pressures (dbar) in f32."""
    return _run(sa, ct, p, grav, single=True)
