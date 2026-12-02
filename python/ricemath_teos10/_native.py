# Copyright (c) 2026 Kevin J. Rice
"""Load the C library of ricemath-teos10 and declare the ctypes types of its fixed parts."""

from __future__ import annotations

import ctypes
import os
import sys
from pathlib import Path

ENV_NAME = "RICEMATH_TEOS10_LIB"


class LibraryNotFoundError(OSError):
    """The C library is in neither of the two places that `load` searches."""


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


def load() -> ctypes.CDLL:
    """Return the C library, found by `RICEMATH_TEOS10_LIB` or under `target/release`."""
    default = Path(__file__).resolve().parents[2] / "target" / "release" / _library_name()
    given = os.environ.get(ENV_NAME)
    path = Path(given) if given else default
    if not path.is_file():
        msg = f"C library not found: set {ENV_NAME} to its path, or build {default}"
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
