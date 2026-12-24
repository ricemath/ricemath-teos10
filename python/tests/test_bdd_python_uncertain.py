# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/python_uncertain.feature: uncertain numbers in the Python functions."""

from __future__ import annotations

import math
import re
import sys
import warnings
from pathlib import Path
from typing import Any

import pyrmathteos10 as _g
import pytest
from pyrmathteos10 import _uncertain
from pyrmathteos10._table import TABLE

g: Any = _g  # calls here mix test numbers; the stub test checks the overloads
ROOT = Path(__file__).resolve().parents[2]
REFERENCE = ROOT / "tests" / "data" / "uncertain_reference.tsv"


class Num:
    """A small uncertain number: nominal, std_dev and a sparse gradient over named sources."""

    def __init__(
        self, nominal: float, std_dev: float, grad: dict[int, float] | None = None
    ) -> None:
        """Make a number with its own source."""
        self.nominal = nominal
        self.std_dev = std_dev
        self.grad = grad if grad is not None else {id(self): 1.0}
        self.sources = {id(self): std_dev}
        self.cov: dict[tuple[int, int], float] = {}

    def _make(self, nominal: float, grad: dict[int, float], other: Num | None) -> Num:
        out = Num(nominal, 0.0, grad)
        out.sources = dict(self.sources)
        out.cov = dict(self.cov)
        if other is not None:
            out.sources.update(other.sources)
            out.cov.update(other.cov)
        var = sum((grad[k] * s) ** 2 for k, s in out.sources.items() if k in grad)
        var += sum(
            2 * grad.get(a, 0) * grad.get(b, 0) * c
            for (a, b), c in out.cov.items()
            if a < b
        )
        out.std_dev = math.sqrt(max(var, 0.0))
        return out

    def covariance(self, other: Num) -> float:
        """Return the covariance with another number."""
        return (
            self.cov.get((id(self), id(other)), 0.0)
            if self is not other
            else self.std_dev**2
        )

    def __sub__(self, o: Num | float) -> Num:
        """Operator of the test class."""
        if isinstance(o, Num):
            keys = set(self.grad) | set(o.grad)
            grad = {k: self.grad.get(k, 0.0) - o.grad.get(k, 0.0) for k in keys}
            return self._make(self.nominal - o.nominal, grad, o)
        return self._make(self.nominal - o, dict(self.grad), None)

    def __add__(self, o: Num | float) -> Num:
        """Operator of the test class."""
        if isinstance(o, Num):
            keys = set(self.grad) | set(o.grad)
            grad = {k: self.grad.get(k, 0.0) + o.grad.get(k, 0.0) for k in keys}
            return self._make(self.nominal + o.nominal, grad, o)
        return self._make(self.nominal + o, dict(self.grad), None)

    __radd__ = __add__

    def __rmul__(self, k: float) -> Num:
        """Operator of the test class."""
        return self._make(
            k * self.nominal, {a: k * b for a, b in self.grad.items()}, None
        )


def _correlate(a: Num, b: Num, rho: float) -> None:
    a.cov[(id(a), id(b))] = a.cov[(id(b), id(a))] = rho * a.std_dev * b.std_dev
    b.cov = dict(a.cov)
    b.sources.update(a.sources)
    a.sources.update(b.sources)


def _args(names: tuple[str, ...]) -> dict[str, Any]:
    base: dict[str, Any] = {
        "sa": 35.0,
        "t": 10.0,
        "ct": 9.0,
        "p": 1000.0,
        "pt": 9.5,
        "p_ref": 0.0,
        "sp": 35.0,
        "sr": 35.0,
        "delta_sa": 0.1,
        "saturation_fraction": 0.5,
        "w_ih": 0.01,
        "t_ih": -10.0,
        "rho": 1027.0,
        "sa1": 34.0,
        "sa2": 35.0,
        "ct1": 10.0,
        "ct2": 8.0,
        "p1": 100.0,
        "p2": 200.0,
        "grav": 9.8,
        "lat": 30.0,
        "strf_a": 1.0,
        "strf_b": 2.0,
        "distance": 1000.0,
        "sa_bulk": 35.0,
        "h_bulk": -7000.0,
        "h_pot_bulk": -7000.0,
    }
    return {n: base[n] for n in names}


def test_plain_calls_do_not_change() -> None:
    """Scenario: Plain calls do not change."""
    assert not any(m.startswith("pyrmathuncertain") for m in sys.modules)
    assert isinstance(g.rho_t(35.0, 10.0, 1000.0), float)
    with pytest.raises(g.InvalidInputError, match="sa"):
        g.rho_t(-1.0, 10.0, 0.0)
    with pytest.raises((TypeError, Exception), match=r"real number|argument"):
        g.rho_t("a", 10.0, 0.0)
    assert not any(m.startswith("pyrmathuncertain") for m in sys.modules)


def _reference_rows() -> list[tuple[str, list[float]]]:
    rows = []
    for line in REFERENCE.read_text().splitlines()[2:]:
        cells = line.split("\t")
        rows.append((cells[0], [float(c) for c in cells[1:]]))
    return rows


def _call_row(name: str, nums: list[float]) -> tuple[str, dict[str, float]]:
    if name.startswith("sw:"):
        plain = name[3:]
        return plain, {"sa": nums[0], "t": nums[1], "p": nums[2]}
    if name.startswith("gibbs_ice_"):
        return "gibbs_ice", {"t": nums[0], "p": nums[1]}
    if name == "pt_from_t_ice":
        return name, {"t": nums[0], "p": nums[1], "p_ref": nums[2]}
    return name, {"t": nums[0], "p": nums[1]}


def test_results_agree_with_the_reference() -> None:
    """Scenario: Results agree with the reference."""
    checked = 0
    for name, nums in _reference_rows():
        fn_name, kw = _call_row(name, nums)
        extra: dict[str, int] = {}
        if name.startswith("gibbs_ice_"):
            nt, np_ = name.split("_")[2:]
            extra = {"nt": int(nt), "np": int(np_)}
        fn = getattr(g, fn_name, None)
        if fn is None:  # a C function that the Python package does not export
            continue
        plain_value = fn(**extra, **kw)
        assert plain_value == pytest.approx(nums[3], rel=1e-9, abs=1e-12), name
        xs = {k: Num(v, 0.5) for k, v in kw.items()}
        with warnings.catch_warnings():
            warnings.simplefilter("ignore", g.NearLimitWarning)
            res = fn(**extra, **xs)
        assert res.nominal == plain_value
        grads = nums[4 : 4 + len(kw)]
        expected = math.sqrt(sum((gr * 0.5) ** 2 for gr in grads))
        assert res.std_dev == pytest.approx(expected, rel=1e-6, abs=1e-12), name
        checked += 1
    assert checked > 50
    # every in-scope function runs with an uncertain input and keeps the plain bits
    for name, orders, floats in TABLE:
        kw = _args(floats)
        kw.update({"sa": 1.0} if name == "ct_maxdensity" else {})
        ord_kw = dict.fromkeys(orders, 0)
        plain = getattr(g, name)(**ord_kw, **kw)
        kw[floats[0]] = Num(kw[floats[0]], 1e-6)
        res = getattr(g, name)(**ord_kw, **kw)
        assert res.nominal == plain, name
    for name, (_, floats, fields) in vars(_uncertain)["_EXTRA"].items():
        if name in {"coriolis", "geostrophic_velocity"}:
            continue
        kw = _args(floats)
        plain = getattr(g, name)(**kw)
        kw[floats[0]] = Num(kw[floats[0]], 1e-6)
        res = getattr(g, name)(**kw)
        assert len(res) == len(fields)
        assert [r.nominal for r in res] == list(plain), name


def test_shared_input_keeps_its_correlation() -> None:
    """Scenario: Shared input keeps its correlation."""
    x = Num(10.0, 0.1)
    a, b = g.rho_t(35.0, x, 1000.0), g.rho_t(35.0, x, 500.0)
    d = a - b
    slope = (g.rho_t(35.0, 10.001, 1000.0) - g.rho_t(35.0, 9.999, 1000.0)) / 0.002
    slope -= (g.rho_t(35.0, 10.001, 500.0) - g.rho_t(35.0, 9.999, 500.0)) / 0.002
    assert d.std_dev == pytest.approx(abs(slope) * 0.1, rel=1e-4)
    assert (a - g.rho_t(35.0, x, 1000.0)).std_dev == 0.0


def test_correlated_inputs() -> None:
    """Scenario: Correlated inputs."""
    sa, t = Num(35.0, 0.1), Num(10.0, 0.5)
    ind = g.rho_t(sa, t, 1000.0).std_dev
    _correlate(sa, t, 0.8)
    corr = g.rho_t(sa, t, 1000.0).std_dev
    assert corr != pytest.approx(ind, rel=1e-3)
    d_sa = (g.rho_t(35.001, 10.0, 1000.0) - g.rho_t(34.999, 10.0, 1000.0)) / 0.002
    d_t = (g.rho_t(35.0, 10.001, 1000.0) - g.rho_t(35.0, 9.999, 1000.0)) / 0.002
    var = (d_sa * 0.1) ** 2 + (d_t * 0.5) ** 2 + 2 * d_sa * d_t * 0.8 * 0.1 * 0.5
    assert corr == pytest.approx(math.sqrt(var), rel=1e-4)


def test_near_a_limit_or_corner() -> None:
    """Scenario: Near a limit or corner."""
    with pytest.warns(g.NearLimitWarning, match="sa"):
        res = g.rho_t(Num(0.001, 0.01), 10.0, 0.0)
    assert res.nominal == g.rho_t(0.001, 10.0, 0.0)
    assert issubclass(g.NearLimitWarning, UserWarning)
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        g.rho_t(Num(35.0, 0.01), 10.0, 0.0)


@pytest.mark.parametrize("bad", [-1.0, math.inf, math.nan])
def test_errors_name_their_cause(bad: float) -> None:
    """Scenario: Errors name their cause."""
    with pytest.raises(g.Teos10Error, match="std_dev"):
        g.rho_t(Num(35.0, bad), 10.0, 0.0)
    with pytest.raises(g.InvalidInputError, match="sa"):
        g.rho_t(Num(-1.0, 0.1), 10.0, 0.0)
    assert g.rho_t(Num(35.0, 0.0), 10.0, 0.0).std_dev == 0.0


def test_unavailable_fields_and_batch_arrays() -> None:
    """Scenario: Unavailable fields and batch arrays."""
    with pytest.raises(TypeError, match="array"):
        g.n_squared_profile([Num(35.0, 0.1), 35.0], [10.0, 9.0], [0.0, 10.0], 30.0)
    res = _uncertain.UncertainResult((None, 1.0), ("a", "b"), {"a": "no std_dev here"})
    assert res.unavailable == {"a": "no std_dev here"}
    assert "no std_dev here" in repr(res)
    assert res[0] is None


def test_stub_shows_the_plain_signature_first() -> None:
    """Scenario: Stub shows the plain signature first."""
    stub = (ROOT / "python" / "pyrmathteos10" / "__init__.pyi").read_text()
    for name in ("rho_t", "frazil_properties", "gibbs_ice"):
        found = re.findall(
            rf"@overload\ndef {name}\(([^)]*)\) -> ([^:]*): \.\.\.", stub
        )
        assert len(found) == 2, name
        assert "_U" not in found[0][0]
        assert "_U" in found[1][0] or "_U" in found[1][1]
