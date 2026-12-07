# Copyright (c) 2026 Kevin J. Rice
"""Call every header function that the Python wrappers do not bind, and check error kind 3."""

from __future__ import annotations

import ctypes
import re
from pathlib import Path

import pytest
import ricemath_teos10 as rm
from ricemath_teos10._native import ERROR_DETAIL, LIB

ROOT = Path(__file__).resolve().parents[2]
HEADER = (ROOT / "capi" / "include" / "ricemath_teos10.h").read_text("utf-8")
PROTOTYPE = re.compile(r"^int32_t (rm_teos10_\w+)\(([^)]*)\);$", re.MULTILINE)
SKIPPED = ("_profile", "_f32")
DEFAULTS = {
    "sa": 35.0, "ct": 10.0, "pt": 10.0, "t": 10.0, "p": 100.0, "rho": 1026.0,
    "sa1": 35.0, "ct1": 10.0, "p1": 100.0, "sa2": 35.1, "ct2": 9.0, "p2": 200.0,
    "lat": 45.0, "z": -100.0, "w_ih": 0.01, "t_ih": -10.0, "delta_sa": 0.0,
    "h": 100000.0, "entropy": 100.0, "pt0": -10.0, "p_ref": 0.0, "grav": 9.81,
}  # fmt: skip
OVERRIDES = {
    "sa_freezing_from_t": {"t": -1.0},
    "sa_freezing_from_ct": {"ct": -1.0},
    "pressure_freezing_ct": {"ct": -3.0},
}
F32_RELATIVE = 1e-3
NO_CONVERGENCE = 3
POSITION_SHIFT = 256


def expect(*, ok: bool, message: str) -> None:
    """Fail the test with a message when a condition is false."""
    if not ok:
        pytest.fail(message)


def _unbound() -> list[tuple[str, list[str]]]:
    """Return the header functions that the package does not bind, with their input names."""
    found = []
    for name, params in PROTOTYPE.findall(HEADER):
        short = name.removeprefix("rm_teos10_")
        if short.endswith(SKIPPED) or hasattr(rm, short) or short.startswith("error_kind"):
            continue
        names = [p.strip().split()[-1].lstrip("*") for p in params.split(",")]
        found.append((short, names[:-2]))
    return found


def _call(
    short: str,
    inputs: list[str],
    ctype: type[ctypes.c_double] | type[ctypes.c_float],
    suffix: str,
) -> tuple[int, list[float]]:
    """Call one C function with the sample inputs; return the code and four outputs."""
    function = getattr(LIB, f"rm_teos10_{short}{suffix}")
    values = {**DEFAULTS, **OVERRIDES.get(short, {})}
    if short.endswith("_ice") and "t" in inputs:
        values["t"] = -10.0
    out = (ctype * 4)()
    detail = ERROR_DETAIL()
    pointers = [ctypes.POINTER(ctype), ctypes.POINTER(ERROR_DETAIL)]
    function.argtypes = [ctype] * len(inputs) + pointers
    function.restype = ctypes.c_int32
    code = function(*[values[name] for name in inputs], out, ctypes.byref(detail))
    return code, list(out)


def test_every_unbound_header_function_is_called() -> None:
    """Each header function is called in f64 and f32 and the two results agree."""
    functions = _unbound()
    expect(ok=len(functions) > 40, message=f"only {len(functions)} functions found")
    for short, inputs in functions:
        code64, out64 = _call(short, inputs, ctypes.c_double, "")
        code32, out32 = _call(short, inputs, ctypes.c_float, "_f32")
        expect(ok=code64 == code32 == 0, message=f"{short}: codes {code64} {code32}")
        for a, b in zip(out64, out32, strict=True):
            bound = F32_RELATIVE * max(abs(a), 1.0)
            expect(ok=abs(a - b) <= bound, message=f"{short}: f64 {a}, f32 {b}")


def test_no_convergence_kind_is_three() -> None:
    """Error kind 3 is NoConvergence; the decoder keeps it under every position."""
    expect(ok=issubclass(rm.NoConvergenceError, ArithmeticError), message="class")
    for code in (NO_CONVERGENCE, NO_CONVERGENCE + POSITION_SHIFT * 2):
        expect(ok=LIB.rm_teos10_error_kind(code) == NO_CONVERGENCE, message=f"kind of {code}")
        name = LIB.rm_teos10_error_kind_name(code)
        expect(ok=name == b"no_convergence", message=f"name of {code}: {name!r}")
