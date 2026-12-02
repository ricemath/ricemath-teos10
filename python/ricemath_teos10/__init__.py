# Copyright (c) 2026 Kevin J. Rice
"""Pure-Python ctypes bindings of the ricemath-teos10 C library."""

from __future__ import annotations

from ricemath_teos10._errors import (
    InvalidInputError,
    NoConvergenceError,
    NoValueError,
    Teos10Error,
)
from ricemath_teos10._functions import FUNCTIONS
from ricemath_teos10._native import LIB, LibraryNotFoundError
from ricemath_teos10._profile import Profile, n_squared_profile, n_squared_profile_f32

globals().update(FUNCTIONS)

__version__: str = LIB.rm_teos10_version().decode("ascii")

__all__ = [
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NoValueError",
    "Profile",
    "Teos10Error",
    "__version__",
]

__all__ += list(FUNCTIONS)
__all__ += ["n_squared_profile", "n_squared_profile_f32"]
