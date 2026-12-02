# Copyright (c) 2026 Kevin J. Rice
"""Core bits, documented values and profile errors for the remaining bindings."""

from __future__ import annotations

import struct
from dataclasses import FrozenInstanceError
from pathlib import Path

import pytest
import ricemath_teos10 as rm


def test_documented_lines() -> None:
    """Given C example inputs, when bound calls run, then documented lines match."""
    lines = (Path(__file__).resolve().parents[2] / "docs" / "c-api.md").read_text().splitlines()
    sa = rm.sa_from_sp(35.0, 0.0)
    ct = rm.ct_from_t(sa, 10.0, 1000.0)
    results = {
        "ct_from_t": ct,
        "rho": rm.rho(sa, ct, 1000.0),
        "t_freezing": rm.t_freezing(sa, 1000.0),
        "n_squared": rm.n_squared(sa, 10.0, 0.0, sa, 5.0, 1000.0, 9.81),
    }
    for name, value in results.items():
        assert f"{name}: {value:.15g}" in lines


@pytest.mark.parametrize(("name", "args", "bits64", "bits32"), BITS)
def test_core_bits(name: str, args: tuple[float, ...], bits64: str, bits32: str) -> None:
    """Given two states per scalar, when both twins run, then core bits match."""
    assert struct.pack("<d", getattr(rm, name)(*args)).hex() == bits64
    assert struct.pack("<f", getattr(rm, f"{name}_f32")(*args)).hex() == bits32


@pytest.mark.parametrize("single", [False, True])
def test_profile_bits(*, single: bool) -> None:
    """Given five levels, when evaluated, then core bits and neighbouring pairs match."""
    sa = (35.0, 35.1, 35.2, 35.3, 35.4)
    ct = (10.0, 8.0, 6.0, 4.0, 2.0)
    p = (0.0, 500.0, 1000.0, 1500.0, 2000.0)
    suffix, fmt = ("_f32", "<f") if single else ("", "<d")
    result = getattr(rm, f"n_squared_profile{suffix}")(sa, ct, p, 9.81)
    assert isinstance(result, rm.Profile)
    n2, mid = PROFILE_BITS[int(single)]
    assert tuple(struct.pack(fmt, v).hex() for v in result.n2) == n2
    assert tuple(struct.pack(fmt, v).hex() for v in result.p_mid) == mid
    for i, value in enumerate(result.n2):
        assert value == getattr(rm, f"n_squared{suffix}")(
            sa[i],
            ct[i],
            p[i],
            sa[i + 1],
            ct[i + 1],
            p[i + 1],
            9.81,
        )
    with pytest.raises(FrozenInstanceError):
        result.n2 = ()  # type: ignore[misc]


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("lengths", [(1, 2, 2), (2, 1, 2), (2, 2, 1)])
def test_unequal_lengths(suffix: str, lengths: tuple[int, int, int]) -> None:
    """Given unequal lengths, when called, then ValueError precedes native validation."""
    with pytest.raises(ValueError, match="equal lengths"):
        getattr(rm, f"n_squared_profile{suffix}")(*[(float("nan"),) * n for n in lengths], 9.81)


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("n", [0, 1])
def test_short_profile(suffix: str, n: int) -> None:
    """Given fewer than two levels, when called, then the core error is preserved."""
    with pytest.raises(rm.InvalidInputError) as caught:
        getattr(rm, f"n_squared_profile{suffix}")((35.0,) * n, (10.0,) * n, (0.0,) * n, 9.81)
    err = caught.value
    assert (err.code, err.position, err.field) == (257, 0, "sa")


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_profile_pair_error(suffix: str) -> None:
    """Given a NaN in a later pair, when called, then an error replaces partial results."""
    with pytest.raises(rm.InvalidInputError) as caught:
        getattr(rm, f"n_squared_profile{suffix}")(
            (35.0,) * 3,
            (10.0, 8.0, float("nan")),
            (0.0, 500.0, 1000.0),
            9.81,
        )
    err = caught.value
    assert (err.code, err.position, err.field) == (1, None, "ct2")
