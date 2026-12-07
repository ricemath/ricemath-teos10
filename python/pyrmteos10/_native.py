# Copyright (c) 2026 Kevin J. Rice
"""Load the C library of ricemath-teos10 and declare the ctypes types of its fixed parts."""

from __future__ import annotations

import ctypes
import os
import sys
from pathlib import Path

ENV_NAME = "RICEMATH_TEOS10_LIB"


class LibraryNotFoundError(OSError):
    """The C library is in none of the three places that `load` searches."""


class _ErrorDetail(ctypes.Structure):
    """The ctypes mirror of `rm_teos10_error_detail`, fields in header order."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


ERROR_DETAIL = _ErrorDetail


def _library_name() -> str:
    if sys.platform == "darwin":
        return "libricemath_teos10_capi.dylib"
    if sys.platform == "win32":
        return "ricemath_teos10_capi.dll"
    return "libricemath_teos10_capi.so"


def _candidates() -> list[Path]:
    """Return the library paths that `load` tries, in order."""
    given = os.environ.get(ENV_NAME)
    if given:
        return [Path(given)]
    here = Path(__file__).resolve().parent
    return [
        here / "_lib" / _library_name(),
        here.parents[1] / "target" / "release" / _library_name(),
    ]


def load() -> ctypes.CDLL:
    """Return the C library from `RICEMATH_TEOS10_LIB`, the installed `_lib/` or `target/release`."""
    path = next((p for p in _candidates() if p.is_file()), None)
    if path is None:
        here = Path(__file__).resolve().parent
        installed = here / "_lib" / _library_name()
        built = here.parents[1] / "target" / "release" / _library_name()
        msg = (
            f"C library not found: set {ENV_NAME} to its path, install a pyrmteos10 wheel "
            f"that holds {installed}, or build {built}"
        )
        raise LibraryNotFoundError(msg)
    lib = ctypes.CDLL(str(path))
    lib.rm_teos10_error_kind.argtypes = (ctypes.c_int32,)
    lib.rm_teos10_error_kind.restype = ctypes.c_int32
    lib.rm_teos10_error_kind_name.argtypes = (ctypes.c_int32,)
    lib.rm_teos10_error_kind_name.restype = ctypes.c_char_p
    lib.rm_teos10_version.argtypes = ()
    lib.rm_teos10_version.restype = ctypes.c_char_p
    return lib


LIB = load()
