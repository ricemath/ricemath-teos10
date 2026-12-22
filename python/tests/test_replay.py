# Copyright (c) 2026 Kevin J. Rice
"""Replay every native fixture outcome through the public Python functions."""

from __future__ import annotations

import os
import struct
from collections import Counter
from dataclasses import dataclass, replace
from pathlib import Path
from typing import TYPE_CHECKING

import pyrmathteos10 as rm
import pytest
from pyrmathteos10._table import TABLE

if TYPE_CHECKING:
    from collections.abc import Callable

ROW_COLUMNS = 8
HEX_DIGITS = 16
SCALAR_FUNCTIONS = 39
ROWS_PER_PRECISION = 4134
TOTAL_ROWS = 2 * ROWS_PER_PRECISION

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


def expect(*, ok: bool, message: str) -> None:
    """Fail with a useful diagnostic when a replay invariant is false."""
    if not ok:
        pytest.fail(message)


def read_rows() -> tuple[list[Row], int]:
    """Read the required results file, rejecting incomplete or malformed output."""
    path = os.environ.get("RICEMATH_TEOS10_RESULTS")
    if not path:
        pytest.fail("RICEMATH_TEOS10_RESULTS must name the native fixture results file")
    rows = []
    seen = set()
    end = None
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        if line.startswith("END "):
            expect(ok=end is None, message="duplicate END")
            end = int(line.removeprefix("END "))
            continue
        expect(ok=end is None, message="row after END")
        parts = line.split("\t")
        expect(ok=len(parts) == ROW_COLUMNS, message=f"expected eight R columns: {line}")
        tag, precision, name, row_id, arguments, code, results, field = parts
        expect(ok=tag == "R", message=f"unknown record tag: {tag}")
        expect(ok=precision in {"f64", "f32"}, message=f"unknown precision: {precision}")
        expect(ok=name in SIGNATURES, message=f"function absent from TABLE: {name}")
        key = (precision, row_id)
        expect(ok=key not in seen, message=f"duplicate row: {key}")
        seen.add(key)
        rows.append(Row(precision, name, row_id, arguments, int(code), results, field))
    if end is None:
        pytest.fail("missing END count")
    return rows, end


def from_bits(bits: str) -> float:
    """Decode the numeric hexadecimal representation of an f64 bit pattern."""
    expect(ok=len(bits) == HEX_DIGITS, message=f"expected sixteen hex digits: {bits}")
    return struct.unpack("<d", int(bits, 16).to_bytes(8, "little"))[0]


def row_call(row: Row) -> tuple[Callable[..., float], tuple[int | float, ...]]:
    """Resolve the public twin and convert orders before floats in C order."""
    orders, floats = SIGNATURES[row.name]
    values = tuple(from_bits(bits) for bits in row.arguments.split(","))
    expect(ok=len(values) == len(orders) + len(floats), message=f"argument count: {row.name}")
    count = len(orders)
    expect(ok=all(value.is_integer() for value in values[:count]), message="nonintegral order")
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
    expect(
        ok=not differences,
        message=f"{len(differences)} fixture differences:\n" + "\n".join(differences[:10]),
    )


def test_replay_runs_through_pyo3_in_the_wheel() -> None:
    """Given the installed wheel, when the replay runs, then the pyo3 module answers it."""
    if not os.environ.get("RICEMATH_TEOS10_WHEEL_INSTALLED"):
        pytest.skip("the wheel step of tools/gate.sh runs this test")
    for name in ("rho", "rho_f32", "gibbs", "gibbs_f32", "Teos10Error"):
        owner = getattr(rm, name).__module__
        expect(ok=owner == "pyrmathteos10._native_pyo3", message=f"{name} comes from {owner}")


def test_every_function_covered() -> None:
    """Given native output, when counted, then all 39 functions have reference coverage."""
    rows, end = read_rows()
    expect(ok=len(SIGNATURES) == SCALAR_FUNCTIONS, message="expected 39 scalar functions in TABLE")
    expect(ok=len(rows) == end == TOTAL_ROWS, message="R count must equal END and 8268")
    counts = Counter(row.precision for row in rows)
    for precision in ("f64", "f32"):
        expect(
            ok=counts[precision] == ROWS_PER_PRECISION,
            message=f"{precision}: expected 4134 rows",
        )
        names = {row.name for row in rows if row.precision == precision}
        names.update(replay_air(precision))
        expect(
            ok=names == set(SIGNATURES),
            message=f"{precision}: missing {set(SIGNATURES) - names}",
        )


def test_results_variable_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given an unset results variable, when read, then fail with its name."""
    monkeypatch.delenv("RICEMATH_TEOS10_RESULTS", raising=False)
    with pytest.raises(pytest.fail.Exception, match="RICEMATH_TEOS10_RESULTS"):
        read_rows()


@pytest.mark.parametrize("change", ["bits", "code", "field", "expected_error", "expected_success"])
def test_comparison_rejects_changes(change: str) -> None:
    """Given an altered native outcome, when compared, then report its row context."""
    rows, _ = read_rows()
    error_row = change in {"code", "field", "expected_success"}
    row = next(row for row in rows if (row.code != 0) == error_row)
    if change == "bits":
        altered = replace(row, results=f"{int(row.results, 16) ^ 1:016x}")
    elif change == "code":
        altered = replace(row, code=row.code ^ 256)
    elif change == "field":
        altered = replace(row, field=f"{row.field}_changed")
    elif change == "expected_error":
        altered = replace(row, code=1)
    else:
        altered = replace(row, code=0)
    difference = compare_row(altered)
    expect(
        ok=difference is not None and f"{row.precision} {row.name} {row.row_id}" in difference,
        message=f"comparison accepted changed {change} or omitted row context",
    )


def replay_air(precision: str) -> set[str]:
    """Replay the separate air-saturation references, with the Rust test bounds."""
    suffix = "_f32" if precision == "f32" else ""
    path = Path(__file__).resolve().parents[2] / "tests" / "data" / f"freezing_air{suffix}.tsv"
    names = set()
    count = 0
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith(("#", "function")):
            continue
        name, sa, pressure, fraction, error, expected, scale, k = line.split("\t")
        function = getattr(rm, name + suffix)
        args = (float(sa), float(pressure), float(fraction))
        if error != "-":
            with pytest.raises(rm.InvalidInputError) as caught:
                function(*args)
            expect(ok=error == f"InvalidInput:{caught.value.field}", message=line)
        else:
            result = function(*args)
            eps = 2 ** (-23 if suffix else -52)
            expect(ok=abs(result - float(expected)) <= float(k) * eps * float(scale), message=line)
        names.add(name)
        count += 1
    expect(ok=count == 110 and len(names) == 2, message="air-saturation reference coverage")
    return names
