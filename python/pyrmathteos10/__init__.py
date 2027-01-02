# Copyright (c) 2026 Kevin J. Rice
"""TEOS-10 seawater functions of ricemath-teos10.

The package uses the compiled pyo3 module `pyrmathteos10._native_pyo3` when it is present
(the wheel holds it). Otherwise it uses the ctypes layer over the C library. Both give the
same public names, signatures and error classes.
"""

from __future__ import annotations

from typing import Any

from pyrmathteos10 import _number_forms, _uncertain
from pyrmathteos10._geo_frazil_names import NAMES as _GEO_FRAZIL_NAMES
from pyrmathteos10._table import TABLE

_pyo3: Any
try:
    from pyrmathteos10 import _native_pyo3 as _pyo3
except ImportError:
    _pyo3 = None

_PROFILES = ("n_squared_profile", "n_squared_profile_f32", *_GEO_FRAZIL_NAMES)
_NAMES = [f"{name}{suffix}" for name, _, _ in TABLE for suffix in ("", "_f32")]

if _pyo3 is not None:
    from pyrmathteos10._native_pyo3 import (
        InvalidInputError,
        LibraryNotFoundError,
        NoConvergenceError,
        NoValueError,
        Profile,
        Teos10Error,
    )

    FUNCTIONS = {name: getattr(_pyo3, name) for name in _NAMES}
    _profile_functions = {name: getattr(_pyo3, name) for name in _PROFILES}
    __version__: str = _pyo3.__version__
else:
    from pyrmathteos10 import _geo_frazil
    from pyrmathteos10._errors import (
        InvalidInputError,
        NoConvergenceError,
        NoValueError,
        Teos10Error,
    )
    from pyrmathteos10._functions import FUNCTIONS
    from pyrmathteos10._native import LIB, LibraryNotFoundError
    from pyrmathteos10._profile import Profile, n_squared_profile, n_squared_profile_f32

    _profile_functions = {
        "n_squared_profile": n_squared_profile,
        "n_squared_profile_f32": n_squared_profile_f32,
        **_geo_frazil.FUNCTIONS,
    }
    __version__ = LIB.rm_teos10_version().decode("ascii")

FUNCTIONS = {
    name: _uncertain.wrap(name.removesuffix("_f32"), function, single=name.endswith("_f32"))
    for name, function in FUNCTIONS.items()
}
FUNCTIONS = {
    name: _number_forms.wrap_f32(name, function)
    if name.endswith("_f32")
    else _number_forms.wrap(name, function, FUNCTIONS.get(f"{name}_f32"))
    for name, function in FUNCTIONS.items()
}
_profile_functions = {
    name: _uncertain.wrap_array(function)
    if name.removesuffix("_f32") in _uncertain.ARRAY_NAMES
    else _uncertain.wrap(name.removesuffix("_f32"), function, single=name.endswith("_f32"))
    for name, function in _profile_functions.items()
}
_profile_functions = {
    name: _number_forms.wrap_f32(name, function)
    if name.endswith("_f32")
    else _number_forms.wrap(name, function, _profile_functions.get(f"{name}_f32"))
    for name, function in _profile_functions.items()
}

globals().update(FUNCTIONS)
globals().update(_profile_functions)
NearLimitWarning = _uncertain.NearLimitWarning
UncertainResult = _uncertain.UncertainResult

__all__ = [
    "InvalidInputError",
    "LibraryNotFoundError",
    "NearLimitWarning",
    "NoConvergenceError",
    "NoValueError",
    "Profile",
    "Teos10Error",
    "UncertainResult",
    "__version__",
]

__all__ += list(FUNCTIONS) + list(_PROFILES)
