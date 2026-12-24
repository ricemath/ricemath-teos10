# Copyright (c) 2026 Kevin J. Rice
"""Geostrophic, dynamic height and frazil functions agree with the Rust reference values."""

from __future__ import annotations

from pathlib import Path

import pyrmathteos10 as rm
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "geo_frazil.tsv"
REL = {"": 1e-12, "_f32": 2e-4}
PRECISIONS = pytest.mark.parametrize("suffix", ["", "_f32"])


def rows(name: str) -> list[list[float]]:
    """Return the numeric columns of the reference rows of one function."""
    lines = DATA.read_text(encoding="ascii").splitlines()
    return [
        [float(v) for v in ln.split("\t")[1:]]
        for ln in lines
        if ln.split("\t")[0] == name
    ]


@PRECISIONS
def test_values(suffix: str) -> None:
    """Given reference inputs, when each function runs, then its result matches."""
    for lat, want in rows("coriolis"):
        assert getattr(rm, f"coriolis{suffix}")(lat) == pytest.approx(
            want, rel=REL[suffix]
        )
    data = rows("geo_strf_dyn_height_trapz")
    profile = [[r[i] for r in data] for i in range(3)]
    for column, name in ((3, "dyn_height"), (4, "montgomery")):
        got = getattr(rm, f"geo_strf_{name}_trapz{suffix}")(*profile, 1000.0)
        want = [r[column] for r in data]
        assert got == pytest.approx(want, rel=REL[suffix], abs=1e-3)
    for name in (
        "frazil_properties",
        "frazil_properties_potential",
        "frazil_ratios_adiabatic",
    ):
        for row in rows(name):
            got = getattr(rm, f"{name}{suffix}")(*row[:3])
            assert got == pytest.approx(tuple(row[3:6]), rel=REL[suffix])


@PRECISIONS
def test_velocity_and_errors(suffix: str) -> None:
    """Given equal streamfunction values the velocity is zero; bad inputs raise."""
    assert getattr(rm, f"geostrophic_velocity{suffix}")(1.0, 1.0, 1000.0, 30.0) == 0.0
    with pytest.raises(rm.InvalidInputError):
        getattr(rm, f"coriolis{suffix}")(100.0)
    with pytest.raises(ValueError, match="equal lengths"):
        getattr(rm, f"geo_strf_dyn_height_trapz{suffix}")(
            [35.0], [10.0, 9.0], [0.0], 1000.0
        )
