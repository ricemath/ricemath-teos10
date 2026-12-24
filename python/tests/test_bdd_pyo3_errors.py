# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/pyo3_errors.feature: the exception classes of the pyo3 module."""

from __future__ import annotations

from typing import Any

import pytest
from pyrmathteos10 import _errors
from pyrmathteos10._native import ERROR_DETAIL

from tests.test_bdd_pyo3_package import expect, native

CLASSES = (
    _errors.Teos10Error,
    _errors.InvalidInputError,
    _errors.NoValueError,
    _errors.NoConvergenceError,
)


def _names(classes: tuple[type, ...]) -> list[str]:
    return [cls.__name__ for cls in classes]


def _pair(status: int) -> tuple[Any, _errors.Teos10Error]:
    """Return the pyo3 error of a status and the ctypes error of the same code and detail."""
    with pytest.raises(native().Teos10Error) as pyo3_caught:
        native().raise_for_status(status)
    error: Any = pyo3_caught.value
    detail = ERROR_DETAIL(field=error.field.encode(), reason=error.reason.encode())
    with pytest.raises(_errors.Teos10Error) as ctypes_caught:
        _errors.check(error.code, detail)
    return error, ctypes_caught.value


def test_error_classes_match() -> None:
    """Scenario: error classes match."""
    module = native()
    for cls in CLASSES:
        twin = getattr(module, cls.__name__, None)
        if not isinstance(twin, type):
            pytest.fail(f"{cls.__name__} is missing")
        expect(
            ok=_names(twin.__bases__) == _names(cls.__bases__), message=f"{twin} bases"
        )
        expect(ok=_names(twin.__mro__) == _names(cls.__mro__), message=f"{twin} mro")
    statuses = {s: c.__name__ for s, c in module.CLASSES.items()}
    ctypes_statuses = {s: c.__name__ for s, c in vars(_errors)["_CLASSES"].items()}
    expect(ok=statuses == ctypes_statuses, message=f"status numbers differ: {statuses}")
    for status in statuses:
        error, twin = _pair(status)
        expect(
            ok=sorted(vars(error)) == sorted(vars(twin)), message=f"fields of {status}"
        )


def test_status_maps_to_the_same_class() -> None:
    """Scenario: status maps to the same class."""
    for status in (1, 2, 3):
        error, twin = _pair(status)
        expect(
            ok=type(error).__name__ == type(twin).__name__, message=f"class of {status}"
        )
        expect(
            ok=error.kind == status == twin.kind, message=f"status field of {status}"
        )
        expect(
            ok=vars(error) == vars(twin), message=f"fields of {status}: {vars(error)}"
        )
        expect(ok=str(error) == str(twin), message=f"message of {status}")
    with pytest.raises(ValueError, match="no core error has status 9"):
        native().raise_for_status(9)
