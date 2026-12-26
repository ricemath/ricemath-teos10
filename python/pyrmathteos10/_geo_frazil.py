# Copyright (c) 2026 Kevin J. Rice
"""Geostrophic, dynamic height and frazil functions over the C library, f64 and f32 forms."""

from __future__ import annotations

import ctypes
import inspect
from typing import TYPE_CHECKING, Any

from pyrmathteos10._errors import check
from pyrmathteos10._functions import _make
from pyrmathteos10._native import ERROR_DETAIL, LIB

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

_OUT_COUNT = {
    "melting_ice_into_seawater": 2,
    "ct_freezing_first_derivatives": 2,
    "ct_first_derivatives": 2,
    "pt_first_derivatives": 2,
}
_SCALARS = (
    ("coriolis", ("lat",)),
    ("geostrophic_velocity", ("strf_a", "strf_b", "distance", "lat")),
)


def _native(full: str, *argtypes: object) -> Callable[..., int]:
    native: Any = getattr(LIB, f"rm_teos10_{full}")
    native.argtypes = (*argtypes, ctypes.POINTER(ERROR_DETAIL))
    native.restype = ctypes.c_int32
    return native


def _named(function: Callable[..., Any], **attributes: object) -> Callable[..., Any]:
    for key, value in attributes.items():
        setattr(function, key, value)
    return function


def _triple(
    name: str, names: tuple[str, ...], doc: str, *, single: bool
) -> Callable[..., tuple[float, ...]]:
    """Make a function whose C result is `out` consecutive numbers (2 or 3, by its name)."""
    count = _OUT_COUNT.get(name, 3)
    c_float = ctypes.c_float if single else ctypes.c_double
    full = f"{name}_f32" if single else name
    native = _native(full, *([c_float] * len(names)), ctypes.POINTER(c_float))
    kind = inspect.Parameter.POSITIONAL_OR_KEYWORD
    signature = inspect.Signature([inspect.Parameter(n, kind, annotation=float) for n in names])

    def function(*args: float, **kwargs: float) -> tuple[float, ...]:
        bound = signature.bind(*args, **kwargs).args
        out = (c_float * count)()
        detail = ERROR_DETAIL()
        check(native(*bound, out, ctypes.byref(detail)), detail)
        return tuple(out)

    return _named(function, __name__=full, __doc__=doc, __signature__=signature)


def _strf(name: str, doc: str, *, single: bool) -> Callable[..., tuple[float, ...]]:
    c_float = ctypes.c_float if single else ctypes.c_double
    full = f"{name}_f32" if single else name
    pointer = ctypes.POINTER(c_float)
    native = _native(full, *([pointer] * 3), ctypes.c_size_t, c_float, pointer)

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

    return _named(function, __name__=full, __doc__=doc)


_STRFS = (
    ("geo_strf_dyn_height_trapz", "Dynamic height anomaly of each level in m^2/s^2."),
    (
        "geo_strf_montgomery_trapz",
        "Montgomery streamfunction of each level in m^2/s^2.",
    ),
)
_TRIPLES = (
    (
        "melting_ice_into_seawater",
        ("sa", "ct", "p", "w_ih", "t_ih"),
        "Absolute Salinity in g/kg and Conservative Temperature in degrees C after melting.",
    ),
    (
        "ct_freezing_first_derivatives",
        ("sa", "p"),
        "Derivatives of the freezing Conservative Temperature with SA (K kg/g) and p (K/Pa).",
    ),
    (
        "ct_first_derivatives",
        ("sa", "pt"),
        "Derivatives of Conservative Temperature with SA (K kg/g) and potential temperature.",
    ),
    (
        "pt_first_derivatives",
        ("sa", "ct"),
        "Derivatives of potential temperature with SA (K kg/g) and Conservative Temperature.",
    ),
    (
        "ct_first_derivatives_wrt_t",
        ("sa", "t", "p"),
        "Derivatives of Conservative Temperature with SA, in-situ temperature and pressure.",
    ),
    ("frazil_ratios_adiabatic", ("sa", "p", "w_ih"), "Frazil ratios; P in Pa."),
    (
        "frazil_properties",
        ("sa_bulk", "h_bulk", "p"),
        "SA, CT, w_ih from bulk enthalpy.",
    ),
    (
        "frazil_properties_potential",
        ("sa_bulk", "h_pot_bulk", "p"),
        "SA, CT, w_ih from bulk potential enthalpy.",
    ),
)


def _build() -> dict[str, Callable[..., object]]:
    made: dict[str, Callable[..., object]] = {}
    for single in (False, True):
        suffix = "_f32" if single else ""
        for name, names in _SCALARS:
            made[name + suffix] = _make((name, (), names), single=single)
        for name, doc in _STRFS:
            made[name + suffix] = _strf(name, doc, single=single)
        for name, names, doc in _TRIPLES:
            made[name + suffix] = _triple(name, names, doc, single=single)
    return made


FUNCTIONS = _build()
