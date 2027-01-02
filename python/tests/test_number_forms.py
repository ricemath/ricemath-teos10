# Copyright (c) 2026 Kevin J. Rice
"""Tests for f32, integer, and ratio number forms in pyrmathteos10."""

from __future__ import annotations

import csv
import ctypes
import importlib
import math
import os
import re
import struct
import subprocess
import sys
from fractions import Fraction
from pathlib import Path
from typing import TYPE_CHECKING

import pyrmathteos10 as rm
import pytest
from pyrmathteos10._native import ERROR_DETAIL, LIB
from pyrmathteos10._number_forms import _RmRatio
from pyrmathteos10._number_forms_data import (
    C_ABSENT_RATIO_FORMS,
    F32_ONLY_SPECS,
    RATIO_SPECS,
)

if TYPE_CHECKING:
    from typing import SupportsFloat

ROOT = Path(__file__).resolve().parents[2]
TSV = ROOT / "docs" / "number-forms.tsv"
README = ROOT / "python" / "README.md"

# Functions in docs/number-forms.tsv that are not exposed as top-level Python functions.
NOT_IN_PYTHON = frozenset(
    {
        "batch_kernel",
        "call_batch",
        "call_batch_stats",
        "enthalpy",
        "function_count",
        "function_id",
        "function_info",
        "grav",
        "internal_energy",
        "kappa",
        "pressure_freezing_ct",
        "sa_freezing_from_ct",
        "sa_freezing_from_t",
        "sa_from_sp_batch",
        "sp_from_sr_batch",
        "sr_from_sp_batch",
        "status_code",
        "turner_profile",
    }
)


def _bits64(value: float) -> int:
    return struct.unpack("<Q", struct.pack("<d", value))[0]


def _parse_example(example: str) -> list[int | float]:
    """Parse a scalar example from docs/number-forms.tsv into Python ints and floats."""
    items: list[int | float] = []
    for raw in example.split(","):
        token = raw.strip().removesuffix("_f64").replace("_", "")
        if "." in token or "e" in token.lower():
            items.append(float(token))
        else:
            items.append(int(token))
    return items


def _tsv_rows() -> list[dict[str, str]]:
    with TSV.open(encoding="utf-8", newline="") as handle:
        return list(csv.DictReader(handle, delimiter="\t"))


def _make_float32(value: float) -> SupportsFloat:
    """Create a numpy.float32 value (or a lightweight fake if numpy is not installed)."""
    try:
        np = importlib.import_module("numpy")
        return np.float32(value)
    except ImportError:

        class _FakeF32:
            __name__ = "float32"
            __module__ = "numpy"

            def __init__(self, v: float) -> None:
                self._v = struct.unpack("<f", struct.pack("<f", v))[0]

            def __float__(self) -> float:
                return float(self._v)

        _FakeF32.__name__ = "float32"
        _FakeF32.__module__ = "numpy"
        return _FakeF32(value)


def test_all_forms_for_every_listed_function() -> None:
    """Every function in RATIO_SPECS works with float, int, Fraction, mixed, and numpy.float32."""
    rows = {r["function"]: r for r in _tsv_rows()}
    for name, (orders_n, reals_n, _mode, has_i64, has_f32) in RATIO_SPECS.items():
        fn = getattr(rm, name)
        fn_f32 = getattr(rm, f"{name}_f32")
        parsed = _parse_example(rows[name]["example"])
        n_ord = len(orders_n)
        orders = [int(x) for x in parsed[:n_ord]]
        reals = [float(x) for x in parsed[n_ord:]]
        assert len(reals) == len(reals_n), name

        plain = fn(*orders, *reals)
        assert isinstance(plain, float)

        # Fraction form: exact decimal fractions match the plain float call.
        fracs = [Fraction(str(x)) for x in reals]
        got_ratio = fn(*orders, *fracs)
        assert _bits64(got_ratio) == _bits64(plain), f"{name} ratio mismatch"

        # Integer form: round each example real to an integer when all are integral.
        if has_i64 and all(x.is_integer() for x in reals):
            ints = [int(x) for x in reals]
            got_int = fn(*orders, *ints)
            assert _bits64(got_int) == _bits64(plain), f"{name} int mismatch"

        # Mixed int + float (when at least 2 real arguments and first is integral).
        if len(reals) >= 2 and reals[0].is_integer():
            mixed_int: list[object] = [int(reals[0]), *reals[1:]]
            got_mixed = fn(*orders, *mixed_int)
            assert _bits64(got_mixed) == _bits64(plain), f"{name} mixed int+float mismatch"

        # Mixed Fraction + float (when at least 2 real arguments).
        if len(reals) >= 2:
            mixed_frac: list[object] = [fracs[0], *reals[1:]]
            got_mixed_frac = fn(*orders, *mixed_frac)
            assert _bits64(got_mixed_frac) == _bits64(plain), f"{name} mixed Fraction+float"

        # numpy.float32 in all real arguments dispatches to the f32 form.
        if has_f32:
            f32_args = [_make_float32(x) for x in reals]
            got_f32 = fn(*orders, *f32_args)
            want_f32 = fn_f32(*orders, *reals)
            assert _bits64(got_f32) == _bits64(want_f32), f"{name} float32 mismatch"


def test_f32_only_multi_output_dispatch() -> None:
    """Multi-output functions dispatch all-float32 calls to their _f32 twin."""
    rows = {r["function"]: r for r in _tsv_rows()}
    for name, (orders_n, _reals_n) in F32_ONLY_SPECS.items():
        fn = getattr(rm, name)
        fn_f32 = getattr(rm, f"{name}_f32")
        parsed = _parse_example(rows[name]["example"])
        n_ord = len(orders_n)
        orders = [int(x) for x in parsed[:n_ord]]
        reals = [float(x) for x in parsed[n_ord:]]
        got = fn(*orders, *[_make_float32(x) for x in reals])
        want = fn_f32(*orders, *reals)
        assert tuple(_bits64(v) for v in got) == tuple(_bits64(v) for v in want), name


def test_large_integer_2_pow_53_plus_1_is_error() -> None:
    """Given 2^53 + 1, both all-int and mixed int+float calls raise InvalidInputError."""
    too_big = (1 << 53) + 1
    with pytest.raises(rm.InvalidInputError):
        rm.sr_from_sp(too_big)
    with pytest.raises(rm.InvalidInputError):
        rm.rho_t(too_big, 10, 1000)
    with pytest.raises(rm.InvalidInputError):
        rm.rho_t(too_big, 10.0, 1000.0)
    with pytest.raises(rm.InvalidInputError):
        rm.rho_t(35.0, too_big, 1000.0)
    with pytest.raises(rm.InvalidInputError):
        rm.sr_from_sp(1 << 70)


def test_denominator_zero_is_error() -> None:
    """Denominator 0 is rejected by Fraction and by the C _ratio function."""
    with pytest.raises(ZeroDivisionError):
        Fraction(1, 0)
    c_fn = LIB.rm_teos10_sr_from_sp_ratio
    c_fn.argtypes = (_RmRatio, ctypes.POINTER(ctypes.c_double), ctypes.POINTER(ERROR_DETAIL))
    c_fn.restype = ctypes.c_int32
    out = ctypes.c_double()
    detail = ERROR_DETAIL()
    code = c_fn(_RmRatio(1, 0), ctypes.byref(out), ctypes.byref(detail))
    assert code != 0
    assert (code & 255) == 1


def test_value_above_f32_range_is_error() -> None:
    """A value above f32 max overflows to infinity and raises InvalidInputError."""
    with pytest.raises(rm.InvalidInputError):
        rm.sr_from_sp_f32(1e40)
    with pytest.raises(rm.InvalidInputError):
        rm.rho_t_f32(1e40, 10.0, 0.0)


def test_bool_is_refused() -> None:
    """Bool arguments are refused for real parameters in plain and _f32 forms."""
    yes = bool(1)
    no = bool(0)
    with pytest.raises(TypeError, match="bool"):
        rm.sr_from_sp(yes)
    with pytest.raises(TypeError, match="bool"):
        rm.rho_t(35.0, no, 0.0)
    with pytest.raises(TypeError, match="bool"):
        rm.sr_from_sp_f32(yes)
    with pytest.raises(TypeError, match="bool"):
        rm.frazil_properties(yes, -20000.0, 0.0)


def test_numpy_is_not_imported_by_package() -> None:
    """Importing and calling pyrmathteos10 with float, int, and Fraction never imports numpy."""
    env = {**os.environ, "PYTHONPATH": str(ROOT / "python")}
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys\n"
                "from fractions import Fraction\n"
                "import pyrmathteos10 as rm\n"
                "assert rm.sr_from_sp(35.0) > 35.0\n"
                "assert rm.sr_from_sp(35) > 35.0\n"
                "assert rm.sr_from_sp(Fraction(35, 1)) > 35.0\n"
                "assert 'numpy' not in sys.modules, 'numpy was imported'\n"
            ),
        ],
        capture_output=True,
        text=True,
        env=env,
        check=False,
    )
    assert result.returncode == 0, result.stderr


def test_number_forms_coverage() -> None:
    """Every form in docs/number-forms.tsv is covered in Python or documented on the page."""
    rows = _tsv_rows()
    readme_text = README.read_text(encoding="utf-8")
    number_types_section = readme_text.split("## Number types", 1)[1].split("\n## ", 1)[0]

    for row in rows:
        name = row["function"]
        wants_ratio = row["ratio"] != "-"
        wants_int = row["integer"] == "yes"
        wants_f32 = row["f32"] != "-"
        if not (wants_ratio or wants_int or wants_f32):
            continue
        if name in NOT_IN_PYTHON:
            continue
        if wants_f32:
            assert hasattr(rm, f"{name}_f32"), f"{name}_f32 missing"
        if wants_ratio or wants_int:
            if name in RATIO_SPECS:
                assert hasattr(rm, name), f"{name} missing"
            else:
                assert name in C_ABSENT_RATIO_FORMS, f"{name} missing ratio/int support"
                assert f"`{name}`" in number_types_section, (
                    f"{name} lacks ratio/int form and is not named in python/README.md"
                )


def test_mixed_float32_and_float_uses_f64() -> None:
    """Mixing numpy.float32 with float promotes to f64 rather than f32."""
    got = rm.rho_t(_make_float32(35.0), 10.0, 1000.0)
    want = rm.rho_t(35.0, 10.0, 1000.0)
    assert math.isclose(got, want, rel_tol=0.0, abs_tol=0.0)


def test_readme_number_types_has_forms() -> None:
    """python/README.md has the Number types section naming Fraction and numpy.float32."""
    text = README.read_text(encoding="utf-8")
    match = re.search(r"^## Number types\n(.*?)(?=\n## |\Z)", text, re.MULTILINE | re.DOTALL)
    assert match is not None
    section = match.group(1)
    assert "Fraction" in section
    assert "float32" in section
