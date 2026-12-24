# Copyright (c) 2026 Kevin J. Rice
"""SVERIF F3: header calls against the fresh mpmath oracle points, and real solver errors."""

from __future__ import annotations

import ctypes
import math
import struct
from pathlib import Path

import pyrmathteos10 as rm
import pytest
from pyrmathteos10._native import ERROR_DETAIL, LIB

from .test_header_functions import HEADER, PROTOTYPE, _reference

ROOT = Path(__file__).resolve().parents[2]
FRESH = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
GENERATOR = "# generator: tools/sverif/fresh_points.py "
PRECISIONS = (
    ("f64", ctypes.c_double, "", 2.0**-52),
    ("f32", ctypes.c_float, "_f32", 2.0**-23),
)
OUT_SLOTS = 4
SENTINEL = -12345.5
COMPONENT = {"sa": 0, "ct": 1}
SOLVER_FAILURES = {
    "t_from_ct": (0.0, -100.0, 10000.0),
    "ct_from_t": (0.0, 500.0, 10000.0),
}
MIN_ROWS = 300


def expect(*, ok: bool, message: str) -> None:
    """Fail the test with a message when a condition is false."""
    if not ok:
        pytest.fail(message)


def _signatures() -> dict[str, tuple[int, int]]:
    """Return, per header function, the count of order parameters and of float inputs."""
    found = {}
    for name, params in PROTOTYPE.findall(HEADER):
        kinds = [p.strip().split()[0] for p in params.split(",")][:-2]
        orders = sum(kind == "uint32_t" for kind in kinds)
        found[name.removeprefix("rm_teos10_")] = (orders, len(kinds) - orders)
    return found


def _rows() -> list[list[str]]:
    """Read the data rows of the generated fresh-point file (no header, no comments)."""
    text = FRESH.read_text("utf-8")
    expect(ok=text.startswith(GENERATOR), message="fresh_points.tsv generator line")
    lines = [line for line in text.splitlines() if not line.startswith("#")]
    expect(
        ok=lines[0].split("\t")[0] == "function", message="fresh_points.tsv column line"
    )
    return [line.split("\t") for line in lines[1:]]


def _round(value: float, precision: str) -> float:
    """Round a decimal input to the precision under test."""
    if precision == "f32":
        return struct.unpack("<f", struct.pack("<f", value))[0]
    return value


def _call_row(
    row: list[str], signature: tuple[int, int], precision: str, ctype: type, suffix: str
) -> tuple[int, float]:
    """Call the C function of one row; return the code and the output that the row names."""
    function_name, variant = row[0], row[1]
    orders, count = signature
    inputs = [_round(float(word), precision) for word in row[2:9] if word != "-"]
    # Some ice rows carry an extra generator column; like tests/sverif.rs, use the leading inputs.
    expect(ok=len(inputs) >= count, message=f"{function_name}: {len(inputs)} inputs")
    inputs = inputs[:count]
    order_values = [int(word) for word in variant.split(",")] if orders else []
    expect(
        ok=len(order_values) == orders, message=f"{function_name}: variant {variant}"
    )
    component = 0
    if not orders and variant != "-":
        component = COMPONENT[variant] if variant in COMPONENT else int(variant)
    function = getattr(LIB, f"rm_teos10_{function_name}{suffix}")
    function.argtypes = [ctypes.c_uint32] * orders + [ctype] * count
    function.argtypes += [ctypes.POINTER(ctype), ctypes.POINTER(ERROR_DETAIL)]
    function.restype = ctypes.c_int32
    out = (ctype * OUT_SLOTS)(*([SENTINEL] * OUT_SLOTS))
    detail = ERROR_DETAIL()
    code = function(*order_values, *inputs, out, ctypes.byref(detail))
    return code, out[component]


@pytest.mark.parametrize(("precision", "ctype", "suffix", "eps"), PRECISIONS)
def test_header_calls_match_fresh_oracle(
    precision: str, ctype: type, suffix: str, eps: float
) -> None:
    """Given fresh rows, when the header twin runs, then |y - o| <= k * eps * scale."""
    signatures = _signatures()
    rows = _rows()
    expect(ok=len(rows) >= MIN_ROWS, message=f"only {len(rows)} fresh rows")
    failures = []
    for row in rows:
        expect(ok=row[0] in signatures, message=f"{row[0]} is not in the header")
        code, got = _call_row(row, signatures[row[0]], precision, ctype, suffix)
        oracle, bound = float(row[9]), float(row[11]) * eps * float(row[10])
        if code != 0 or not math.isfinite(got) or abs(got - oracle) > bound:
            failures.append(
                f"{row[:9]}: code {code} got {got!r} oracle {oracle!r} bound {bound}"
            )
    expect(
        ok=not failures, message=f"{len(failures)} rows failed:\n" + "\n".join(failures)
    )


def test_fresh_bound_rejects_a_moved_result() -> None:
    """Guard: a result moved by twice the bound from the oracle fails the same comparison."""
    row = next(r for r in _rows() if r[0] == "rho_t")
    code, got = _call_row(row, _signatures()["rho_t"], "f64", ctypes.c_double, "")
    oracle, bound = float(row[9]), float(row[11]) * 2.0**-52 * float(row[10])
    expect(ok=code == 0 and abs(got - oracle) <= bound, message="control row")
    moved = oracle + 2.0 * bound
    expect(ok=abs(moved - oracle) > bound, message="moved result accepted")


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("name", sorted(SOLVER_FAILURES))
def test_public_solver_error_has_rust_kind(name: str, suffix: str) -> None:
    """Given a failing public solver call, when the kind is read, then it is the Rust kind."""
    _, kinds = _reference()
    expect(ok=name in kinds, message=f"no Rust error kind for {name}")
    with pytest.raises(rm.Teos10Error) as caught:
        getattr(rm, f"{name}{suffix}")(*SOLVER_FAILURES[name])
    err = caught.value
    expect(ok=err.kind == kinds[name], message=f"{name}{suffix}: kind {err.kind}")
    expect(
        ok=LIB.rm_teos10_error_kind(err.code) == kinds[name],
        message="C kind of the code",
    )
    expect(
        ok=isinstance(err, rm.NoConvergenceError), message=f"class {type(err).__name__}"
    )
    expect(ok=err.kind_name == "no_convergence", message=f"name {err.kind_name}")
