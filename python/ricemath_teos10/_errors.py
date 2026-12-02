# Copyright (c) 2026 Kevin J. Rice
"""Error classes over the detail struct of the C library."""

from __future__ import annotations

from ricemath_teos10._native import ERROR_DETAIL, LIB

_KIND_MASK = 255
_SHIFT = 8


class Teos10Error(Exception):
    """An error code of the C library with the fields of its detail struct."""

    def __init__(self, code: int, detail: ERROR_DETAIL) -> None:
        """Keep the code and read the texts of the detail."""
        self.code = code
        self.kind = code & _KIND_MASK
        name = LIB.rm_teos10_error_kind_name(code)
        self.kind_name = name.decode("utf-8") if name else ""
        self.position = (code >> _SHIFT) - 1 if code >> _SHIFT else None
        self.field = bytes(detail.field).decode("utf-8", "replace")
        self.reason = bytes(detail.reason).decode("utf-8", "replace")
        super().__init__(f"{self.kind_name} (code {code}): {self.field}: {self.reason}")


class InvalidInputError(Teos10Error, ValueError):
    """Kind 1: an input is outside the domain."""


class NoValueError(Teos10Error, ArithmeticError):
    """Kind 2: the function has no value for the input."""


class NoConvergenceError(Teos10Error, ArithmeticError):
    """Kind 3: an iteration did not converge."""


_CLASSES = {1: InvalidInputError, 2: NoValueError, 3: NoConvergenceError}


def check(code: int, detail: ERROR_DETAIL) -> None:
    """Raise the error class of a code other than 0, with the fields of this detail."""
    if code != 0:
        raise _CLASSES.get(code & _KIND_MASK, Teos10Error)(code, detail)
