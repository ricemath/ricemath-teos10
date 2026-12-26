# Copyright (c) 2026 Kevin J. Rice
"""Bulk calls in the ctypes form and the compiled form: plain bits, bad rows, threads."""

from __future__ import annotations

import array
import importlib
import math
import struct
import sys
from concurrent.futures import ThreadPoolExecutor
from typing import TYPE_CHECKING

import pyrmathteos10 as rm
import pytest
from pyrmathteos10 import _bulk

if TYPE_CHECKING:
    from collections.abc import Callable

POOL = [35.0, 34.0, 0.0, 30.5, 10.0, 2.0, 1000.0, -1.0, 1025.0, 4000.0]
ROWS = 23
NAMES = [
    "rho",
    "sr_from_sp",
    "ct_from_t",
    "t_freezing",
    "sound_speed_t",
    "pt_from_t",
    "sigma0",
]
FORMS = [_bulk.call_batch_ctypes, _bulk.call_batch_compiled]
IDS = ["ctypes", "compiled"]


def column(k: int) -> list[float]:
    """Return reference column k: the pool of the Rust tests, shifted by column."""
    return [POOL[(i * (k + 1) + 3 * k) % len(POOL)] for i in range(ROWS)]


def bits(value: float) -> int:
    """Return the bits of a float."""
    return struct.unpack("<Q", struct.pack("<d", value))[0]


def plain(name: str, row: list[float]) -> float:
    """Return the plain call, NaN for an error."""
    try:
        return float(getattr(rm, name)(*row))
    except rm.Teos10Error:
        return float("nan")


def has_compiled() -> bool:
    """Return True when the compiled module is installed and has call_batch."""
    try:
        native = importlib.import_module("pyrmathteos10._native_pyo3")
    except ImportError:
        return False
    return hasattr(native, "call_batch")


def inputs_of(name: str) -> list[array.array]:
    """Return the reference columns of a function."""
    count = _bulk.LIB.rm_teos10_bulk_input_count(_bulk.function_id(name))
    return [array.array("d", column(k)) for k in range(count)]


def run(
    form: Callable[..., None], name: str, cols: list[array.array]
) -> tuple[array.array, array.array]:
    """Run a form over the columns; return the output and status arrays."""
    out = array.array("d", [1.0] * len(cols[0]))
    status = array.array("i", [-1] * len(cols[0]))
    form(name, cols, [out], status)
    return out, status


@pytest.mark.parametrize("form", FORMS, ids=IDS)
@pytest.mark.parametrize("name", NAMES)
def test_given_reference_rows_when_bulk_runs_then_bits_equal_plain(
    form: Callable[..., None], name: str
) -> None:
    """Given the reference rows, when call_batch runs, then each row has plain bits."""
    if form is _bulk.call_batch_compiled and not has_compiled():
        pytest.skip("compiled module not installed")
    cols = inputs_of(name)
    out, status = run(form, name, cols)
    for i in range(ROWS):
        want = plain(name, [c[i] for c in cols])
        if math.isnan(want):
            assert math.isnan(out[i])
            assert status[i] != 0
        else:
            assert bits(out[i]) == bits(want)
            assert status[i] == 0


@pytest.mark.parametrize("form", FORMS, ids=IDS)
def test_given_a_bad_row_when_bulk_runs_then_nan_and_status(form: Callable[..., None]) -> None:
    """Given one bad row, when bulk runs, then that row is NaN with a status that is not 0."""
    if form is _bulk.call_batch_compiled and not has_compiled():
        pytest.skip("compiled module not installed")
    cols = [
        array.array("d", [35.0, -1.0, 34.0]),
        array.array("d", [10.0]),
        array.array("d", [100.0]),
    ]
    out, status = run(form, "rho", [array.array("d", cols[0]), cols[1] * 3, cols[2] * 3])
    assert math.isnan(out[1])
    assert status[1] != 0
    assert bits(out[0]) == bits(rm.rho(35.0, 10.0, 100.0))
    assert status[0] == status[2] == 0


@pytest.mark.parametrize("form", FORMS, ids=IDS)
def test_given_a_bad_call_when_bulk_runs_then_error_before_any_write(
    form: Callable[..., None],
) -> None:
    """Given an unknown name or other lengths, when bulk runs, then ValueError and no write."""
    if form is _bulk.call_batch_compiled and not has_compiled():
        pytest.skip("compiled module not installed")
    cols = inputs_of("rho")
    out = array.array("d", [1.0] * ROWS)
    status = array.array("i", [-1] * ROWS)
    with pytest.raises(ValueError, match="unknown"):
        form("nope", cols, [out], status)
    with pytest.raises(ValueError, match="length"):
        form("rho", [cols[0][:5], cols[1], cols[2]], [out], status)
    assert list(out) == [1.0] * ROWS
    assert list(status) == [-1] * ROWS


def test_given_four_threads_when_parts_are_joined_then_equal_one_call() -> None:
    """Given four parts on four threads, when joined, then the bits equal one call."""
    cols = inputs_of("rho")
    whole, whole_status = run(_bulk.call_batch_ctypes, "rho", cols)
    cuts = [0, 6, 12, 18, ROWS]

    def part(k: int) -> tuple[array.array, array.array]:
        lo, hi = cuts[k], cuts[k + 1]
        return run(_bulk.call_batch_ctypes, "rho", [c[lo:hi] for c in cols])

    with ThreadPoolExecutor(max_workers=4) as pool:
        parts = list(pool.map(part, range(4)))
    out = [v for p in parts for v in p[0]]
    status = [v for p in parts for v in p[1]]
    assert [bits(v) for v in out] == [bits(v) for v in whole]
    assert status == list(whole_status)


def test_given_no_numpy_when_call_array_runs_then_import_error_names_the_extra(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Given Python without NumPy, when call_array runs, then ImportError names the extra."""
    monkeypatch.setitem(sys.modules, "numpy", None)
    with pytest.raises(ImportError, match=r"pyrmathteos10\[numpy\]"):
        _bulk.call_array("rho", [[35.0], [10.0], [0.0]])
    cols = inputs_of("rho")
    out, status = run(_bulk.call_batch, "rho", cols)
    assert status[0] == 0
    assert bits(out[0]) == bits(rm.rho(*[c[0] for c in cols]))


@pytest.mark.parametrize("kind", ["list", "numpy", "pandas"])
def test_given_inputs_when_call_array_runs_then_bits_equal_plain(kind: str) -> None:
    """Given lists, NumPy arrays and pandas columns, when call_array runs, then plain bits."""
    np = pytest.importorskip("numpy")
    cols = [column(k) for k in range(3)]
    if kind == "numpy":
        cols = [np.array(c) for c in cols]
    elif kind == "pandas":
        pd = pytest.importorskip("pandas")
        cols = [pd.Series(c) for c in cols]
    (result,), status = _bulk.call_array("rho", cols)
    for i in range(ROWS):
        want = plain("rho", [column(k)[i] for k in range(3)])
        if math.isnan(want):
            assert np.isnan(result[i])
            assert status[i] != 0
        else:
            assert bits(float(result[i])) == bits(want)
