# Copyright (c) 2026 Kevin J. Rice
"""Tests of the 14 functions over the C library: documented lines, core bits, errors."""

from __future__ import annotations

import struct
from pathlib import Path

import pyrmathteos10 as rm
import pytest

NO_VALUE_CODE = 2
DOC = Path(__file__).resolve().parents[2] / "docs" / "c-api.md"

# The expected bit patterns below come from one run of the Rust functions (through the
# C library): f64 as "<d" hex, f32 as "<f" hex.
BITS = (
    ("sr_from_sp", (35.0,), "1344dd0720954140", "00a90c42"),
    ("sr_from_sp", (0.5,), "ba03387c5013e03f", "849a003f"),
    ("sp_from_sr", (35.16504,), "0000000000804140", "00000c42"),
    ("sp_from_sr", (10.0,), "6faaa066f8e72340", "c33f1f41"),
    ("sa_from_sp", (35.0, 0.0), "1344dd0720954140", "00a90c42"),
    ("sa_from_sp", (20.0, 0.01), "6bfa6ef7b31a3440", "a0d5a041"),
    ("sp_from_sa", (35.0, 0.0), "2195cc59f96a4140", "cb570b42"),
    ("sp_from_sa", (30.0, 0.005), "87519075aeda3d40", "74d5ee41"),
    ("pt_from_t", (35.16504, 10.0, 1000.0, 0.0), "d6b7e2da1fc22340", "fe101e41"),
    ("pt_from_t", (34.0, 5.0, 2000.0, 500.0), "6e8b7d1353701340", "9c829b40"),
    ("gibbs", (0, 0, 0, 35.16504, 10.0, 1000.0), "473f7ec39791c140", "c38c0c46"),
    ("gibbs", (0, 1, 0, 30.0, 20.0, 100.0), "735c20f7c6d171c0", "368e8ec3"),
    ("pt0_from_t", (35.16504, 10.0, 1000.0), "d6b7e2da1fc22340", "fe101e41"),
    ("pt0_from_t", (30.0, 20.0, 100.0), "3ecf078d68fb3340", "43db9f41"),
    ("rho_t", (35.16504, 10.0, 1000.0), "a2bd2926bb1d9040", "d7ed8044"),
    ("rho_t", (30.0, 20.0, 100.0), "e374d17c52ea8f40", "94527f44"),
    ("specvol_t", (35.16504, 10.0, 1000.0), "ed67c565f7c44f3f", "bf277e3a"),
    ("specvol_t", (30.0, 20.0, 100.0), "f985481ede0a503f", "f156803a"),
    ("alpha_wrt_t", (35.16504, 10.0, 1000.0), "1d2cb368b120283f", "87054139"),
    ("alpha_wrt_t", (30.0, 20.0, 100.0), "0a00ff394881303f", "410a8439"),
    ("beta_const_t", (35.16504, 10.0, 1000.0), "7b527e698979483f", "4acc433a"),
    ("beta_const_t", (30.0, 20.0, 100.0), "4f9a93e4d746483f", "c036423a"),
    ("kappa_t", (35.16504, 10.0, 1000.0), "a595e259d55efd3d", "a5f6ea2f"),
    ("kappa_t", (30.0, 20.0, 100.0), "09c73685a739fd3d", "39cde92f"),
    ("kappa_const_t", (35.16504, 10.0, 1000.0), "4f196ef41e88fd3d", "f340ec2f"),
    ("kappa_const_t", (30.0, 20.0, 100.0), "fa128def5589fd3d", "ac4aec2f"),
    ("sound_speed_t", (35.16504, 10.0, 1000.0), "d35598588b889740", "5f44bc44"),
    ("sound_speed_t", (30.0, 20.0, 100.0), "3fc547f668b59740", "49abbd44"),
)


def expect(*, ok: bool, message: str) -> None:
    """Fail the test with a message when a condition is false."""
    if not ok:
        pytest.fail(message)


def test_documented_lines() -> None:
    """The lines of docs/c-api.md come out the same with %.15g and %.7g."""
    lines = DOC.read_text(encoding="utf-8").splitlines()
    sa = rm.sa_from_sp(35.0, 0.0)
    got = {
        "sa_from_sp": f"{sa:.15g}",
        "rho_t": f"{rm.rho_t(sa, 10.0, 1000.0):.15g}",
        "rho_t_f32": f"{rm.rho_t_f32(sa, 10.0, 1000.0):.7g}",
    }
    for name, text in got.items():
        expect(
            ok=f"{name}: {text}" in lines, message=f"{name}: {text} not in the document"
        )


@pytest.mark.parametrize(("name", "args", "bits64", "bits32"), BITS)
def test_core_bits(
    name: str, args: tuple[float, ...], bits64: str, bits32: str
) -> None:
    """Each function and its f32 twin return the bits of the Rust core."""
    got64 = struct.pack("<d", getattr(rm, name)(*args)).hex()
    got32 = struct.pack("<f", getattr(rm, f"{name}_f32")(*args)).hex()
    expect(ok=got64 == bits64, message=f"{name}{args}: {got64} != {bits64}")
    expect(ok=got32 == bits32, message=f"{name}_f32{args}: {got32} != {bits32}")


def test_f32_results_are_f32_values() -> None:
    """An f32 result survives a round trip through 4 bytes."""
    value = rm.rho_t_f32(35.16504, 10.0, 1000.0)
    expect(
        ok=struct.unpack("<f", struct.pack("<f", value))[0] == value, message="not f32"
    )


def test_invalid_sa() -> None:
    """A negative salinity is InvalidInputError with code 257, position 0, field sa."""
    with pytest.raises(rm.InvalidInputError) as caught:
        rm.rho_t(-1.0, 10.0, 1000.0)
    err = caught.value
    expect(
        ok=(err.code, err.kind, err.position, err.field) == (257, 1, 0, "sa"),
        message="fields",
    )
    expect(ok=err.kind_name == "invalid_input" and bool(err.reason), message="texts")
    expect(ok=isinstance(err, ValueError), message="not a ValueError")


def test_invalid_order() -> None:
    """Orders (2, 1, 0) give code 1, no position and field order."""
    with pytest.raises(rm.InvalidInputError) as caught:
        rm.gibbs(2, 1, 0, 35.0, 10.0, 1000.0)
    err = caught.value
    expect(
        ok=(err.code, err.position, err.field) == (1, None, "order"), message="fields"
    )


def test_no_value() -> None:
    """A negative anomaly result is NoValueError with code 2."""
    with pytest.raises(rm.NoValueError) as caught:
        rm.sa_from_sp(0.0, -0.01)
    expect(ok=caught.value.code == NO_VALUE_CODE, message="code")


@pytest.mark.parametrize("order", [-1, 2**32, 1.0, True, "1"])
def test_bad_order_type(order: object) -> None:
    """An order that is not an int from 0 to 2**32 - 1 raises ValueError."""
    with pytest.raises(ValueError, match="int from 0"):
        rm.gibbs(order, 0, 0, 35.0, 10.0, 1000.0)  # type: ignore[arg-type]


def test_metadata() -> None:
    """Functions keep a name, a one-line doc with the unit and the C parameter names."""
    expect(ok=rm.rho_t_f32.__name__ == "rho_t_f32", message="name")
    expect(ok="kg/m^3" in (rm.rho_t.__doc__ or ""), message="doc")
    expect(
        ok=list(rm.gibbs.__signature__.parameters)[:3] == ["ns", "nt", "np"],
        message="sig",
    )  # type: ignore[attr-defined]
