# Copyright (c) 2026 Kevin J. Rice
"""Replay air-saturated freezing through ctypes and, when requested, pyo3."""

from __future__ import annotations

import importlib
import sys
from pathlib import Path

import pyrmathteos10 as rm


def replay(module: object) -> None:
    """Given each reference row, require the Rust bound or named input error."""
    root = Path(__file__).resolve().parents[2]
    for suffix, filename, eps in (
        ("", "freezing_air.tsv", 2.0**-52),
        ("_f32", "freezing_air_f32.tsv", 2.0**-23),
    ):
        rows = 0
        for line in (root / "tests/data" / filename).read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            fields = line.split("\t")
            call = getattr(module, fields[0] + suffix)
            try:
                got = call(*map(float, fields[1:4]))
            except ValueError as error:
                assert fields[4] == f"InvalidInput:{error.field}", line
                assert error.position == ["sa", "p", "saturation_fraction"].index(error.field)
            else:
                assert fields[4] == "-", line
                bound = float(fields[7]) * eps * float(fields[6])
                assert abs(got - float(fields[5])) <= bound, (line, got)
            rows += 1
        assert rows == 110
    print(f"{module.__name__}: freezing air 220 rows passed")


if __name__ == "__main__":
    replay(rm)
    if len(sys.argv) == 2:
        rm.__path__.append(sys.argv[1])
        replay(importlib.import_module("pyrmathteos10._native_pyo3"))
