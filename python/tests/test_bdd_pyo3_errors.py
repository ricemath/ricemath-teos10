# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/pyo3_errors.feature: the exception classes of the pyo3 module."""

from __future__ import annotations

import inspect
from typing import Any

import pytest
from pyrmteos10 import _errors
from pyrmteos10._native import ERROR_DETAIL

from tests.test_bdd_pyo3_package import expect, native

STATUSES = (1, 2, 3)


def _ctypes_classes() -> dict[str, type]:
    return {
        name: value
        for name, value in vars(_errors).items()
        if inspect.isclass(value) and issubclass(value, _errors.Teos10Error)
    }


def _names(classes: tuple[type, ...]) -> list[str]:
    return [cls.__name__ for cls in classes]


def _ctypes_error(code: int, field: str, reason: str) -> _errors.Teos10Error:
    detail = ERROR_DETAIL(field=field.encode(), reason=reason.encode())
    with pytest.raises(_errors.Teos10Error) as caught:
        _errors.check(code, detail)
    return caught.value


def _pyo3_error(status: int) -> Any:  # noqa: ANN401
    with pytest.raises(native().Teos10Error) as caught:
        native().raise_for_status(status)
    return caught.value


def test_error_classes_match() -> None:
    """Scenario: error classes match."""
    module = native()
    classes = _ctypes_classes()
    expect(ok=len(classes) == len(STATUSES) + 1, message=f"ctypes classes: {sorted(classes)}")
    for name, cls in classes.items():
        twin = getattr(module, name, None)
        expect(ok=isinstance(twin, type), message=f"{name} is missing")
        expect(ok=_names(twin.__bases__) == _names(cls.__bases__), message=f"{name} bases")
        expect(ok=_names(twin.__mro__) == _names(cls.__mro__), message=f"{name} mro")
    expect(
        ok={s: c.__name__ for s, c in module.CLASSES.items()}
        == {s: c.__name__ for s, c in _errors._CLASSES.items()},  # noqa: SLF001
        message="status numbers differ",
    )
    for status in STATUSES:
        error = _pyo3_error(status)
        twin = _ctypes_error(error.code, error.field, error.reason)
        expect(ok=sorted(vars(error)) == sorted(vars(twin)), message=f"fields of {status}")


def test_status_maps_to_the_same_class() -> None:
    """Scenario: status maps to the same class."""
    for status in STATUSES:
        error = _pyo3_error(status)
        twin = _ctypes_error(error.code, error.field, error.reason)
        expect(ok=type(error).__name__ == type(twin).__name__, message=f"class of {status}")
        expect(ok=error.kind == status == twin.kind, message=f"status field of {status}")
        expect(ok=vars(error) == vars(twin), message=f"fields of {status}: {vars(error)}")
        expect(ok=str(error) == str(twin), message=f"message of {status}")
    with pytest.raises(ValueError, match="no core error has status 9"):
        native().raise_for_status(9)
