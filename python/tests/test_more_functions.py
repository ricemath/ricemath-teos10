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
