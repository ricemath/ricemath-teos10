"""Fixture generator of the ice property row: tests/data/ice_props.tsv and ice_props_f32.tsv.

Route O: mpmath at 60 digits on formulas.gibbs_ice (formulas.py, read only). Route X: gsw 3.6.23.
Run: python3 -I tools/oracle/gen_ice_props.py --date YYYY-MM-DD
"""

from __future__ import annotations

import argparse
import importlib.util
import math
import pathlib
import platform
import sys
from typing import TYPE_CHECKING

import gsw
import mpmath as mp
import numpy as np

if TYPE_CHECKING:
    from types import ModuleType

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parent.parent / "tests" / "data"
DPS = 60
H = mp.mpf(10) ** -20
X_EXACT_TOL = 1e-12
NAN = float("nan")
COLUMNS = ["function", "a1", "a2", "error", "o", "scale", "k", "x"]
FUNCS = (
    "entropy_ice",
    "enthalpy_ice",
    "internal_energy_ice",
    "cp_ice",
    "specvol_ice",
    "alpha_wrt_t_ice",
    "kappa_t_ice",
    "pt0_from_t_ice",
)


def load(name: str) -> ModuleType:
    """Load a module of this folder by its path (python3 -I does not add the folder)."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}"
        raise ImportError(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F = load("formulas")
mpf = mp.mpf


def pt0(t: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return the root x of g_t(x, 0) = g_t(t, p)."""
    target = F.gibbs_ice(1, 0, t, p, "a")
    zero = mpf(0)
    return F.newton(
        lambda x: F.gibbs_ice(1, 0, x, zero, "r") - target,
        lambda x: F.gibbs_ice(2, 0, x, zero, "s"),
        t,
    )


def enthalpy(t: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return g - (T0 + t) g_t."""
    gi = F.gibbs_ice
    return gi(0, 0, t, p, "g") - (F.const("T0") + t) * gi(1, 0, t, p, "t")


def oracle(name: str, a: list) -> mp.mpf:
    """Return the route O value of a function at mpf arguments."""
    t, p = a
    gi = F.gibbs_ice
    if name == "entropy_ice":
        return -gi(1, 0, t, p, "t")
    if name == "enthalpy_ice":
        return enthalpy(t, p)
    if name == "internal_energy_ice":
        # P0 = 101325 Pa and 10^4 Pa per dbar, as src/constants.rs
        return enthalpy(t, p) - (101325 + 10000 * p) * gi(0, 1, t, p, "p")
    if name == "cp_ice":
        return -(F.const("T0") + t) * gi(2, 0, t, p, "tt")
    if name == "specvol_ice":
        return gi(0, 1, t, p, "p")
    if name == "alpha_wrt_t_ice":
        return gi(1, 1, t, p, "tp") / gi(0, 1, t, p, "p")
    if name == "kappa_t_ice":
        return -gi(0, 2, t, p, "pp") / gi(0, 1, t, p, "p")
    if name == "pt0_from_t_ice":
        return pt0(t, p)
    raise KeyError(name)


def route_x(name: str, args: tuple) -> float:
    """Return the gsw value of the same name (kappa_t_ice is gsw.kappa_const_t_ice)."""
    gsw_name = "kappa_const_t_ice" if name == "kappa_t_ice" else name
    return float(getattr(gsw, gsw_name)(*args))


def rounded(v: float, typ: str) -> float:
    """Return v rounded to the type."""
    return float(np.float32(v)) if typ == "f32" else float(v)


def fmt(v: float) -> str:
    """Return the shortest round-trip text of a float."""
    return repr(float(v))


def row(name: str, args: tuple) -> str:
    """Return one value row."""
    mp.mp.dps = DPS
    a = [mpf(v) for v in args]
    F.PERT.clear()
    F.SITES.clear()
    o = oracle(name, a)
    sites = sorted(F.SITES)
    scale = abs(o)
    for i, v in enumerate(a):
        if v == 0:
            continue
        b = list(a)
        b[i] = v * (1 + H)
        scale += abs((oracle(name, b) - o) / H)
    for site in sites:
        F.PERT.clear()
        F.PERT[site] = H
        scale += abs((oracle(name, a) - o) / H)
    F.PERT.clear()
    k = 32 if name == "pt0_from_t_ice" else 16
    x = route_x(name, args)
    dx = abs(x - float(o)) / float(scale)
    if not math.isfinite(x) or dx > X_EXACT_TOL:
        msg = f"gsw differs from route O by {dx:.3e} scale: {name} {args}"
        raise ArithmeticError(msg)
    cells = [name, fmt(args[0]), fmt(args[1]), "-"]
    return "\t".join([*cells, fmt(float(o)), fmt(float(scale)), str(k), fmt(x)])


def value_rows(typ: str) -> list[str]:
    """Return the 24 value rows of each function."""
    return [
        row(name, (rounded(t, typ), rounded(p, typ)))
        for name in FUNCS
        for t in (-40.0, -30.0, -20.0, -10.0, -2.0, 0.0)
        for p in (0.0, 1000.0, 5000.0, 1e4)
    ]


def error_rows() -> list[str]:
    """Return the InvalidInput rows for t and p of each function."""
    cases = [
        ((NAN, 0.0), "t"),
        ((math.inf, -1.0), "t"),
        ((-2.0, -1.0), "p"),
        ((-2.0, NAN), "p"),
        ((-2.0, math.inf), "p"),
    ]
    return [
        "\t".join([n, fmt(t), fmt(p), f"InvalidInput:{bad}", "-", "-", "-", "-"])
        for n in FUNCS
        for (t, p), bad in cases
    ]


def main() -> None:
    """Write the two data files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    OUT.mkdir(exist_ok=True)
    for typ, fname in (("f64", "ice_props.tsv"), ("f32", "ice_props_f32.tsv")):
        lines = value_rows(typ) + error_rows()
        head = [
            (
                f"# generator: tools/oracle/gen_ice_props.py; python {platform.python_version()};"
                f" mpmath {mp.__version__}; numpy {np.__version__}; gsw {gsw.__version__};"
                f" date {args.date}"
            ),
            f"# file: {typ} values of the ice properties; {len(lines)} rows; precision 60 digits",
            (
                "# bound rule as the header of tests/fixtures/values.tsv: route O |y - o| <="
                " k eps scale (scale: |o| + sum |a do/da| + sum over Gibbs evaluations, by"
                " perturbation 1e-20); route X |y - x| <= k eps scale + |x - o|; error rows:"
                " InvalidInput:<name>"
            ),
            (
                "# k = 16, 32 for pt0_from_t_ice (root); a1 = t, a2 = p; the inputs of the f32"
                " file are rounded to f32 first"
            ),
            "\t".join(COLUMNS),
        ]
        (OUT / fname).write_text("\n".join([*head, *lines]) + "\n", encoding="utf-8")
        print(f"{fname}: {len(lines)} rows")


if __name__ == "__main__":
    sys.exit(main())
