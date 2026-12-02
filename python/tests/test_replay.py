# Copyright (c) 2026 Kevin J. Rice
"""Replay every native fixture outcome through the public Python functions."""

from __future__ import annotations

import os
import struct
from collections import Counter
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
import ricemath_teos10 as rm
from ricemath_teos10._functions import TABLE

if TYPE_CHECKING:
    from collections.abc import Callable

SIGNATURES = {name: (orders, floats) for name, orders, floats in TABLE}


@dataclass(frozen=True)
class Row:
    """Keep the eight columns of a native result row for reuse by thread tests."""

    precision: str
    name: str
    row_id: str
    arguments: str
    code: int
    results: str
    field: str


def read_rows() -> tuple[list[Row], int]:
    """Read the required results file, rejecting incomplete or malformed output."""
    path = os.environ.get("RICEMATH_TEOS10_RESULTS")
    assert path, "RICEMATH_TEOS10_RESULTS must name the native fixture results file"
    rows = []
    seen = set()
    end = None
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        if line.startswith("END "):
            assert end is None, "duplicate END"
            end = int(line.removeprefix("END "))
            continue
        assert end is None, "row after END"
        parts = line.split("\t")
        assert len(parts) == 8, f"expected eight R columns: {line}"
        tag, precision, name, row_id, arguments, code, results, field = parts
        assert tag == "R", f"unknown record tag: {tag}"
        assert precision in {"f64", "f32"}, f"unknown precision: {precision}"
        assert name in SIGNATURES, f"function absent from TABLE: {name}"
        key = (precision, row_id)
        assert key not in seen, f"duplicate row: {key}"
        seen.add(key)
        rows.append(Row(precision, name, row_id, arguments, int(code), results, field))
    assert end is not None, "missing END count"
    return rows, end


def from_bits(bits: str) -> float:
    """Decode the numeric hexadecimal representation of an f64 bit pattern."""
    assert len(bits) == 16, f"expected sixteen hex digits: {bits}"
    return struct.unpack("<d", int(bits, 16).to_bytes(8, "little"))[0]


def row_call(row: Row) -> tuple[Callable[..., float], tuple[int | float, ...]]:
    """Resolve the public twin and convert orders before floats in C order."""
    orders, floats = SIGNATURES[row.name]
    values = tuple(from_bits(bits) for bits in row.arguments.split(","))
    assert len(values) == len(orders) + len(floats), f"argument count: {row.name}"
    count = len(orders)
    assert all(value.is_integer() for value in values[:count]), "nonintegral order"
    args = tuple(int(value) for value in values[:count]) + values[count:]
    suffix = "_f32" if row.precision == "f32" else ""
    return getattr(rm, f"{row.name}{suffix}"), args


def compare_row(row: Row) -> str | None:
    """Return a contextual difference, or None when code, bits and field match.

    This helper is also available to the thread replay tests. Both precisions
    use f64 result bits: the native writer promotes each f32 result exactly.
    """
    function, args = row_call(row)
    context = f"{row.precision} {row.name} {row.row_id}"
    try:
        actual = function(*args)
    except rm.Teos10Error as error:
        expected_field = "" if row.field == "-" else row.field
        if row.code == 0 or (error.code, error.field) != (row.code, expected_field):
            return (
                f"{context}: expected code {row.code}, field {expected_field!r}; "
                f"got code {error.code}, field {error.field!r}"
            )
    else:
        if row.code != 0:
            return f"{context}: expected code {row.code}, got success"
        bits = f"{int.from_bytes(struct.pack('<d', actual), 'little'):016x}"
        if bits != row.results:
            return f"{context}: expected bits {row.results}, got {bits}"
    return None


def test_fixture_rows_replay() -> None:
    """Given native rows, when replayed, then result bits and error details match."""
    rows, _ = read_rows()
    differences = [difference for row in rows if (difference := compare_row(row)) is not None]
    assert not differences, f"{len(differences)} fixture differences:\n" + "\n".join(
        differences[:10]
    )


def test_every_function_covered() -> None:
    """Given native output, when counted, then all 37 functions and 8268 rows exist."""
    rows, end = read_rows()
    assert len(SIGNATURES) == 37, "expected 37 scalar functions in TABLE"
    assert len(rows) == end == 8268, "R count must equal END and 8268"
    counts = Counter(row.precision for row in rows)
    for precision in ("f64", "f32"):
        assert counts[precision] == 4134, f"{precision}: expected 4134 rows"
        names = {row.name for row in rows if row.precision == precision}
        assert names == set(SIGNATURES), f"{precision}: missing {set(SIGNATURES) - names}"


def test_results_variable_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given an unset results variable, when read, then fail with its name."""
    monkeypatch.delenv("RICEMATH_TEOS10_RESULTS", raising=False)
    with pytest.raises(AssertionError, match="RICEMATH_TEOS10_RESULTS"):
        read_rows()
