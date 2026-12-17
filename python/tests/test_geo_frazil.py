# Copyright (c) 2026 Kevin J. Rice
"""Geostrophic, dynamic height and frazil functions agree with the Rust reference values."""

from __future__ import annotations

from pathlib import Path

import pyrmathteos10 as rm
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "geo_frazil.tsv"
P_REF = 1000.0
REL = {"": 1e-12, "_f32": 2e-4}


def rows(name: str) -> list[list[float]]:
    """Return the numeric columns of the reference rows of one function."""
    lines = DATA.read_text(encoding="ascii").splitlines()
    return [[float(v) for v in ln.split("\t")[1:]] for ln in lines if ln.split("\t")[0] == name]


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_coriolis(suffix: str) -> None:
    """Given latitudes, when coriolis runs, then it matches the reference."""
    for lat, want in rows("coriolis"):
        got = getattr(rm, f"coriolis{suffix}")(lat)
        assert got == pytest.approx(want, rel=REL[suffix])


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_strf(suffix: str) -> None:
    """Given a profile, when the streamfunctions run, then each level matches."""
    data = rows("geo_strf_dyn_height_trapz")
    sa, ct, p = ([r[i] for r in data] for i in range(3))
    dyn = getattr(rm, f"geo_strf_dyn_height_trapz{suffix}")(sa, ct, p, P_REF)
    mont = getattr(rm, f"geo_strf_montgomery_trapz{suffix}")(sa, ct, p, P_REF)
    assert len(dyn) == len(mont) == len(sa)
    for got, row in zip(dyn, data, strict=True):
        assert got == pytest.approx(row[3], rel=REL[suffix], abs=1e-3)
    for got, row in zip(mont, data, strict=True):
        assert got == pytest.approx(row[4], rel=REL[suffix], abs=1e-3)


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    "name", ["frazil_properties", "frazil_properties_potential", "frazil_ratios_adiabatic"]
)
def test_frazil(name: str, suffix: str) -> None:
    """Given frazil inputs, when a frazil function runs, then the triple matches."""
    for row in rows(name):
        got = getattr(rm, f"{name}{suffix}")(*row[:3])
        assert len(got) == 3
        assert got == pytest.approx(tuple(row[3:6]), rel=REL[suffix])


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_velocity_and_errors(suffix: str) -> None:
    """Given equal streamfunction values the velocity is zero; bad inputs raise."""
    assert getattr(rm, f"geostrophic_velocity{suffix}")(1.0, 1.0, 1000.0, 30.0) == 0.0
    with pytest.raises(rm.InvalidInputError):
        getattr(rm, f"coriolis{suffix}")(100.0)
    with pytest.raises(ValueError, match="equal lengths"):
        getattr(rm, f"geo_strf_dyn_height_trapz{suffix}")([35.0], [10.0, 9.0], [0.0], P_REF)
