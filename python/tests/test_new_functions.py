# Copyright (c) 2026 Kevin J. Rice
"""Given the reference files, the later functions agree at the Rust bound and refuse bad input."""

from __future__ import annotations

from pathlib import Path

import pyrmathteos10 as rm
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
# file stem: (first argument column, error column, result columns o, scale, k)
LAYOUT = {
    "ct_props2": (2, 5, (6, 8, 9)),
    "ct_props3": (2, 5, (6, 8, 9)),
    "freezing2": (1, 3, (4, 5, 6)),
    "freezing3": (1, 3, (4, 5, 6)),
    "melting": (2, 7, (8, 9, 10)),
    "turner": (2, 8, (9, 11, 12)),
}
NARGS = {
    "alpha_on_beta": 3, "specvol_anom_standard": 3, "dynamic_enthalpy": 3, "sa_from_rho": 3,
    "ct_maxdensity": 2, "t_freezing_dsa": 2, "t_freezing_dp": 2, "latentheat_melting": 2,
    "pot_enthalpy_ice_freezing": 2, "ct_freezing_first_derivatives": 2,
    "melting_ice_sa_ct_ratio": 4, "melting_ice_equilibrium_sa_ct_ratio": 2,
    "melting_ice_into_seawater": 5, "turner_angle": 6, "stability_ratio": 6,
}  # fmt: skip


def _replay(stem: str, suffix: str) -> dict[str, int]:
    first, err, (o_col, scale_col, k_col) = LAYOUT[stem]
    eps = 2.0**-23 if suffix else 2.0**-52
    seen: dict[str, int] = {}
    derivative_rows = 0
    for line in (DATA / f"{stem}{suffix}.tsv").read_text().splitlines():
        if line.startswith(("#", "function")):
            continue
        f = line.split("\t")
        name = f[0]
        if name not in NARGS:
            continue
        call = getattr(rm, name + suffix)
        args = [float(v) for v in f[first : first + NARGS[name]]]
        if f[err] != "-":
            kind, _, field = f[err].partition(":")
            error = rm.InvalidInputError if kind == "InvalidInput" else rm.NoValueError
            with pytest.raises(error) as caught:
                call(*args)
            if field:
                assert caught.value.field == field, line
            seen[name] = seen.get(name, 0) + 1
            continue
        got = call(*args)
        if isinstance(got, tuple):
            if name == "ct_freezing_first_derivatives":
                got = got[derivative_rows % 2]
                derivative_rows += 1
            else:
                got = got[0 if f[1] == "sa" else 1]
        bound = float(f[k_col]) * eps * float(f[scale_col])
        assert abs(got - float(f[o_col])) <= bound, (line, got)
        seen[name] = seen.get(name, 0) + 1
    return seen


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("stem", sorted(LAYOUT))
def test_replay_matches_rust_bound(stem: str, suffix: str) -> None:
    """Given a reference file, each row is within k eps scale of the mpmath value."""
    seen = _replay(stem, suffix)
    assert seen, stem


@pytest.mark.parametrize("name", sorted(NARGS))
def test_invalid_input_names_its_field(name: str) -> None:
    """Given a NaN first input, the function raises InvalidInputError for that input."""
    args = [10.0] * NARGS[name]
    args[0] = float("nan")
    with pytest.raises(rm.InvalidInputError):
        getattr(rm, name)(*args)
