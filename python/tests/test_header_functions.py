# Copyright (c) 2026 Kevin J. Rice
"""Call every header function that the Python wrappers do not bind and compare to the Rust core."""

from __future__ import annotations

import ctypes
import os
import re
import struct
from pathlib import Path

import pyrmathteos10 as rm
import pytest
from pyrmathteos10._native import ERROR_DETAIL, LIB

from .test_replay import compare_row, read_rows

ROOT = Path(__file__).resolve().parents[2]
HEADER = (ROOT / "capi" / "include" / "ricemath_teos10.h").read_text("utf-8")
PROTOTYPE = re.compile(r"^int32_t (rm_teos10_\w+)\(([^)]*)\);$", re.MULTILINE)
SKIPPED = ("_profile", "_trapz", "_f32")
SENTINEL = -12345.5
PRECISIONS = (("f64", ctypes.c_double, ""), ("f32", ctypes.c_float, "_f32"))
DEFAULTS = {
    "sa": 35.0, "ct": 10.0, "pt": 10.0, "t": 10.0, "p": 100.0, "rho": 1026.0,
    "sa1": 35.0, "ct1": 10.0, "p1": 100.0, "sa2": 35.1, "ct2": 9.0, "p2": 200.0,
    "lat": 45.0, "z": -100.0, "w_ih": 0.01, "t_ih": -10.0, "delta_sa": 0.0,
    "h": 100000.0, "entropy": 100.0, "pt0": -10.0, "p_ref": 0.0, "grav": 9.81,
    "strf_a": 10.0, "strf_b": 12.0, "distance": 50000.0,
    "sa_bulk": 35.0, "h_bulk": -20000.0, "h_pot_bulk": -20000.0,
}  # fmt: skip
OVERRIDES = {
    "sa_freezing_from_t": {"t": -1.0},
    "sa_freezing_from_ct": {"ct": -1.0},
    "pressure_freezing_ct": {"ct": -3.0},
}
NO_CONVERGENCE = 3
NO_CONVERGENCE_INPUTS = {
    "t_from_ct": [0.0, -100.0, 10000.0],
    "ct_from_t": [0.0, 500.0, 10000.0],
}


def expect(*, ok: bool, message: str) -> None:
    """Fail the test with a message when a condition is false."""
    if not ok:
        pytest.fail(message)


def _unbound() -> list[tuple[str, list[str]]]:
    """Return the header functions that the package does not bind, with their input names."""
    found = []
    for name, params in PROTOTYPE.findall(HEADER):
        short = name.removeprefix("rm_teos10_")
        if (
            short.endswith(SKIPPED)
            or hasattr(rm, short)
            or short.startswith("error_kind")
        ):
            continue
        names = [p.strip().split()[-1].lstrip("*") for p in params.split(",")]
        found.append((short, names[:-2]))
    return found


def _call(
    short: str,
    inputs: list[str],
    ctype: type[ctypes.c_double | ctypes.c_float],
    suffix: str,
    count: int,
) -> tuple[int, list[float]]:
    """Call one C function with the sample inputs; return the code and `count` outputs."""
    function = getattr(LIB, f"rm_teos10_{short}{suffix}")
    values = {**DEFAULTS, **OVERRIDES.get(short, {})}
    if short.endswith("_ice") and "t" in inputs:
        values["t"] = -10.0
    out = (ctype * count)(*([SENTINEL] * count))
    detail = ERROR_DETAIL()
    pointers = [ctypes.POINTER(ctype), ctypes.POINTER(ERROR_DETAIL)]
    function.argtypes = [ctype] * len(inputs) + pointers
    function.restype = ctypes.c_int32
    code = function(*[values[name] for name in inputs], out, ctypes.byref(detail))
    return code, list(out)


def _bits(value: float, precision: str) -> int:
    """Return the IEEE bit pattern of a value in the given precision."""
    if precision == "f32":
        return struct.unpack("<I", struct.pack("<f", value))[0]
    return struct.unpack("<Q", struct.pack("<d", value))[0]


def _reference() -> tuple[dict[tuple[str, str], list[int]], dict[str, int]]:
    """Read the Rust core results that capi/tests/replay.rs writes; fail when absent."""
    path = os.environ.get("RICEMATH_TEOS10_HEADER_REFERENCE")
    if not path:
        pytest.fail(
            "RICEMATH_TEOS10_HEADER_REFERENCE must name the Rust reference file"
        )
    results: dict[tuple[str, str], list[int]] = {}
    kinds: dict[str, int] = {}
    for line in Path(path).read_text("utf-8").splitlines():
        precision, name, rest = line.split("\t")
        if precision == "error":
            kinds[name] = int(rest)
        else:
            results[precision, name] = [int(word, 16) for word in rest.split()]
    return results, kinds


def _compare(
    short: str, precision: str, got: list[float], want: list[int]
) -> str | None:
    """Return a message when the C outputs differ in bits from the reference, else None."""
    if len(got) != len(want):
        return f"{short} {precision}: {len(got)} outputs, reference has {len(want)}"
    for index, (value, bits) in enumerate(zip(got, want, strict=True)):
        if _bits(value, precision) != bits:
            return (
                f"{short} {precision} output {index}: {value!r} differs from {bits:x}"
            )
    return None


def test_every_unbound_header_function_matches_rust() -> None:
    """Each header function gives the Rust core bits in f64 and f32, for every output."""
    functions = _unbound()
    expect(ok=len(functions) > 30, message=f"only {len(functions)} functions found")
    results, _ = _reference()
    for short, inputs in functions:
        for precision, ctype, suffix in PRECISIONS:
            want = results.get((precision, short))
            expect(
                ok=want is not None,
                message=f"no Rust reference for {short} {precision}",
            )
            code, got = _call(short, inputs, ctype, suffix, len(want or []))
            expect(ok=code == 0, message=f"{short} {precision}: code {code}")
            message = _compare(short, precision, got, want or [])
            expect(ok=message is None, message=message or "")


def test_bound_header_functions_match_rust() -> None:
    """Given native core rows, when bound header twins run, then all results match."""
    rows, _ = read_rows()
    for row in rows:
        message = compare_row(row)
        expect(ok=message is None, message=message or "")


def test_n_squared_profile_matches_rust() -> None:
    """Given three bottles, when either twin runs, then every Rust profile output matches."""
    results, _ = _reference()
    inputs = ([35.0, 35.1, 35.2], [10.0, 9.0, 8.0], [0.0, 100.0, 200.0])
    for precision, _, suffix in PRECISIONS:
        profile = getattr(rm, f"n_squared_profile{suffix}")(*inputs, 9.81)
        got = [*profile.n2, *profile.p_mid]
        message = _compare(
            "n_squared_profile", precision, got, results[precision, "n_squared_profile"]
        )
        expect(ok=message is None, message=message or "")


def test_turner_profile_matches_rust() -> None:
    """The array function turner_profile gives the Rust core bits for every output array."""
    results, _ = _reference()
    inputs = ([35.0, 35.1, 35.2], [10.0, 9.0, 8.0], [0.0, 100.0, 200.0])
    for precision, ctype, suffix in PRECISIONS:
        function = getattr(LIB, f"rm_teos10_turner_profile{suffix}")
        detail = ERROR_DETAIL()
        outs = [(ctype * 2)(*([SENTINEL] * 2)) for _ in range(3)]
        arrays = [(ctype * 3)(*values) for values in inputs]
        function.argtypes = [ctypes.POINTER(ctype)] * 3 + [ctypes.c_size_t]
        function.argtypes += [ctypes.POINTER(ctype)] * 3 + [
            ctypes.POINTER(ERROR_DETAIL)
        ]
        function.restype = ctypes.c_int32
        code = function(*arrays, 3, *outs, ctypes.byref(detail))
        expect(ok=code == 0, message=f"turner_profile {precision}: code {code}")
        got = [value for out in outs for value in out]
        message = _compare(
            "turner_profile", precision, got, results[precision, "turner_profile"]
        )
        expect(ok=message is None, message=message or "")


def test_streamfunctions_match_rust() -> None:
    """Each streamfunction of the header gives the Rust core bits for every level."""
    results, _ = _reference()
    inputs = ([35.0, 35.1, 35.2], [10.0, 9.0, 8.0], [0.0, 100.0, 200.0])
    for name in ("geo_strf_dyn_height_trapz", "geo_strf_montgomery_trapz"):
        for precision, ctype, suffix in PRECISIONS:
            function = getattr(LIB, f"rm_teos10_{name}{suffix}")
            detail = ERROR_DETAIL()
            out = (ctype * 3)(*([SENTINEL] * 3))
            arrays = [(ctype * 3)(*values) for values in inputs]
            function.argtypes = [ctypes.POINTER(ctype)] * 3 + [ctypes.c_size_t, ctype]
            function.argtypes += [ctypes.POINTER(ctype), ctypes.POINTER(ERROR_DETAIL)]
            function.restype = ctypes.c_int32
            code = function(*arrays, 3, 0.0, out, ctypes.byref(detail))
            expect(ok=code == 0, message=f"{name} {precision}: code {code}")
            message = _compare(name, precision, list(out), results[precision, name])
            expect(ok=message is None, message=message or "")


def test_comparison_fails_for_a_wrong_reference() -> None:
    """Guard: a reference that differs by one bit, or has an extra output, is a mismatch."""
    results, _ = _reference()
    want = results["f64", "sigma1"]
    code, got = _call("sigma1", ["sa", "ct"], ctypes.c_double, "", len(want))
    expect(
        ok=code == 0 and _compare("sigma1", "f64", got, want) is None, message="control"
    )
    expect(
        ok=_compare("sigma1", "f64", got, [want[0] ^ 1]) is not None,
        message="wrong bits",
    )
    expect(
        ok=_compare("sigma1", "f64", got, [*want, 0]) is not None,
        message="extra output",
    )


def test_no_convergence_from_actual_calls() -> None:
    """Solver inputs that the Rust core rejects give error kind 3 from the C call too."""
    _, kinds = _reference()
    for name, values in NO_CONVERGENCE_INPUTS.items():
        expect(ok=kinds.get(name) == NO_CONVERGENCE, message=f"Rust kind of {name}")
        for _, ctype, suffix in PRECISIONS:
            function = getattr(LIB, f"rm_teos10_{name}{suffix}")
            function.argtypes = [ctype] * 3 + [
                ctypes.POINTER(ctype),
                ctypes.POINTER(ERROR_DETAIL),
            ]
            function.restype = ctypes.c_int32
            out, detail = ctype(SENTINEL), ERROR_DETAIL()
            code = function(*values, ctypes.byref(out), ctypes.byref(detail))
            expect(
                ok=code == detail.code == NO_CONVERGENCE,
                message=f"{name}{suffix}: code {code}",
            )
            expect(
                ok=out.value == SENTINEL, message=f"{name}{suffix}: output on failure"
            )
            expect(
                ok=LIB.rm_teos10_error_kind(code) == kinds[name],
                message=f"{name}{suffix}",
            )
            name_text = LIB.rm_teos10_error_kind_name(code)
            expect(ok=name_text == b"no_convergence", message=f"name {name_text!r}")
