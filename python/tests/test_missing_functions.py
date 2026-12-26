# Copyright (c) 2026 Kevin J. Rice
"""Given the reference files, the ice, sigma, entropy and derivative functions agree at the Rust bound."""

from __future__ import annotations

from pathlib import Path

import pyrmathteos10 as rm
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
# stem: (first argument column, error column, o column, scale column, k column)
LAYOUT = {
    "ice_props": (1, 3, 4, 5, 6),
    "ice_props2": (1, 4, 5, 6, 7),
    "entropy_conv": (1, 3, 4, 5, 6),
    "ct_derivs": (1, 5, 6, 7, 8),
    "ct_props2": (2, 5, 6, 8, 9),
}
THREE_ARGS = {"pt_from_t_ice", "ct_from_enthalpy", "ct_first_derivatives_wrt_t"}
NEW = {
    "adiabatic_lapse_rate_ice", "alpha_wrt_t_ice", "chem_potential_water_ice", "cp_ice",
    "ct_first_derivatives", "ct_first_derivatives_wrt_t", "ct_from_enthalpy", "ct_from_entropy",
    "entropy_from_ct", "entropy_from_pt", "entropy_ice", "helmholtz_energy_ice",
    "internal_energy_ice", "kappa_ice", "kappa_t_ice", "pressure_coefficient_ice",
    "pt0_from_t_ice", "pt_first_derivatives", "pt_from_entropy", "pt_from_t_ice", "sigma1",
    "sigma2", "sigma3", "sigma4", "sound_speed_ice", "specvol_ice", "t_from_pt0_ice",
    "enthalpy_ice",
}  # fmt: skip
PAIRS = {"ct_first_derivatives", "pt_first_derivatives"}


def _nargs(name: str) -> int:
    if name in THREE_ARGS:
        return 3
    return 2


def _replay(stem: str, suffix: str) -> set[str]:
    first, err, o_col, scale_col, k_col = LAYOUT[stem]
    eps = 2.0**-23 if suffix else 2.0**-52
    seen: set[str] = set()
    for line in (DATA / f"{stem}{suffix}.tsv").read_text().splitlines():
        if line.startswith(("#", "function")):
            continue
        f = line.split("\t")
        name = f[0]
        if name not in NEW or (stem == "ct_props2" and f[1] != "-"):
            continue
        call = getattr(rm, name + suffix)
        args = [float(v) for v in f[first : first + _nargs(name)]]
        if f[err] != "-":
            kind, _, field = f[err].partition(":")
            error = rm.InvalidInputError if kind == "InvalidInput" else rm.NoValueError
            with pytest.raises(error) as caught:
                call(*args)
            if field:
                assert caught.value.field == field, line
            seen.add(name)
            continue
        got = call(*args)
        if stem == "ct_derivs" and name != "ct_from_enthalpy":
            got = got[int(f[4])]
        bound = float(f[k_col]) * eps * float(f[scale_col])
        assert abs(got - float(f[o_col])) <= bound, (line, got)
        seen.add(name)
    return seen


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("stem", sorted(LAYOUT))
def test_replay_matches_rust_bound(stem: str, suffix: str) -> None:
    """Given a reference file, each new function row is within k eps scale of the mpmath value."""
    seen = _replay(stem, suffix)
    assert seen, stem


def test_every_new_function_is_covered() -> None:
    """Given all reference files, each new function has at least one checked row."""
    seen: set[str] = set()
    for stem in LAYOUT:
        seen |= _replay(stem, "")
    assert seen >= NEW


@pytest.mark.parametrize("name", sorted(NEW))
def test_invalid_input_raises(name: str) -> None:
    """Given a NaN first input, the function raises InvalidInputError."""
    args = [10.0] * _nargs(name)
    args[0] = float("nan")
    with pytest.raises(rm.InvalidInputError):
        getattr(rm, name)(*args)


@pytest.mark.parametrize("name", sorted(PAIRS))
def test_pair_has_two_results(name: str) -> None:
    """Given a valid point, a derivative pair returns two numbers."""
    assert len(getattr(rm, name)(35.0, 10.0)) == 2
