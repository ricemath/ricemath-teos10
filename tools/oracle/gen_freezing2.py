"""Fixture generator of the second freezing row: tests/data/freezing2.tsv and freezing2_f32.tsv.

Route O: mpmath at 60 digits (formulas.py, read only). Route X: gsw 3.6.23, air-free.
Run: python3 -I tools/oracle/gen_freezing2.py --date YYYY-MM-DD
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
K = 32
X_EXACT_TOL = 1e-12
SA0 = 35.16504
NAN = float("nan")
COLUMNS = ["function", "a1", "a2", "error", "o", "scale", "k", "x"]
FUNCS = ("t_freezing_dsa", "t_freezing_dp", "latentheat_melting", "sa_freezing_from_t")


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


def parts(sa: mp.mpf, p: mp.mpf) -> tuple:
    """Return (tf, g_s-terms) at the freezing state: D, N_sa, N_p, latent factor."""
    tf = F.t_freezing(sa, p)
    g = F.gibbs
    gi = F.gibbs_ice
    d = (
        g((0, 1, 0), sa, tf, p, "t")
        - sa * g((1, 1, 0), sa, tf, p, "st")
        - gi(1, 0, tf, p, "it")
    )
    return tf, d


def oracle(name: str, a: list) -> mp.mpf:
    """Return the route O value of a function at mpf arguments."""
    g = F.gibbs
    gi = F.gibbs_ice
    if name == "sa_freezing_from_t":
        t, p = a

        def res(s: mp.mpf) -> mp.mpf:
            return (
                g((0, 0, 0), s, t, p, "r")
                - s * g((1, 0, 0), s, t, p, "rs")
                - gi(0, 0, t, p, "ri")
            )

        def slope(s: mp.mpf) -> mp.mpf:
            return -s * g((2, 0, 0), s, t, p, "rss")

        return F.newton(res, slope, mpf(SA0))
    sa, p = a
    tf, d = parts(sa, p)
    if name == "t_freezing_dsa":
        return sa * g((2, 0, 0), sa, tf, p, "ss") / d
    gp = (
        g((0, 0, 1), sa, tf, p, "p")
        - sa * g((1, 0, 1), sa, tf, p, "sp")
        - gi(0, 1, tf, p, "ip")
    )
    if name == "t_freezing_dp":
        return -gp / d
    if name == "latentheat_melting":
        return (F.const("T0") + tf) * (-d)
    raise KeyError(name)


def route_x(name: str, a: tuple) -> float:
    """Return the gsw value (air-free) at float arguments."""
    if name == "t_freezing_dsa":
        return float(gsw.t_freezing_first_derivatives(a[0], a[1], 0.0)[0])
    if name == "t_freezing_dp":
        return float(gsw.t_freezing_first_derivatives(a[0], a[1], 0.0)[1])
    if name == "latentheat_melting":
        return float(gsw.latentheat_melting(a[0], a[1]))
    return float(gsw.SA_freezing_from_t(a[0], a[1], 0.0))


def rounded(v: float, typ: str) -> float:
    """Return v rounded to the type."""
    return float(np.float32(v)) if typ == "f32" else float(v)


def states() -> list[tuple]:
    """Return the (sa, p) states of the three derivative functions."""
    return [
        (sa, p) for sa in (1.0, 10.0, SA0, 42.0) for p in (0.0, 1000.0, 5000.0, 1e4)
    ]


def value_args(typ: str) -> list[tuple]:
    """Return (function, args) of the value rows; the inverse uses t_freezing of the states."""
    mp.mp.dps = DPS
    rows = [(n, tuple(rounded(v, typ) for v in s)) for n in FUNCS[:3] for s in states()]
    for sa0, p0 in states():
        sa, p = rounded(sa0, typ), rounded(p0, typ)
        t = rounded(float(F.t_freezing(mpf(sa), mpf(p))), typ)
        rows.append(("sa_freezing_from_t", (t, p)))
    return rows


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
    x = route_x(name, args)
    dx = abs(x - float(o)) / float(scale)
    if not math.isfinite(x) or dx > X_EXACT_TOL:
        msg = f"gsw differs from route O by {dx:.3e} scale: {name} {args}"
        raise ArithmeticError(msg)
    return "\t".join(
        [
            name,
            fmt(args[0]),
            fmt(args[1]),
            "-",
            fmt(float(o)),
            fmt(float(scale)),
            str(K),
            fmt(x),
        ]
    )


def error_rows(typ: str) -> list[str]:
    """Return the error rows."""
    cases = [
        ("t_freezing_dsa", (0.0, 0.0), "InvalidInput:sa"),
        ("t_freezing_dsa", (-1.0, 0.0), "InvalidInput:sa"),
        ("t_freezing_dsa", (NAN, 0.0), "InvalidInput:sa"),
        ("t_freezing_dsa", (35.0, -1.0), "InvalidInput:p"),
        ("t_freezing_dsa", (35.0, NAN), "InvalidInput:p"),
        ("t_freezing_dp", (-1.0, 0.0), "InvalidInput:sa"),
        ("t_freezing_dp", (NAN, 0.0), "InvalidInput:sa"),
        ("t_freezing_dp", (35.0, -1.0), "InvalidInput:p"),
        ("latentheat_melting", (-1.0, 0.0), "InvalidInput:sa"),
        ("latentheat_melting", (35.0, NAN), "InvalidInput:p"),
        ("sa_freezing_from_t", (NAN, 0.0), "InvalidInput:t"),
        ("sa_freezing_from_t", (-2.0, -1.0), "InvalidInput:p"),
        ("sa_freezing_from_t", (-2.0, NAN), "InvalidInput:p"),
        ("sa_freezing_from_t", (1.0, 0.0), "NoValue"),
        ("sa_freezing_from_t", (0.01, 0.0), "NoValue"),
    ]
    return [
        "\t".join([n, *(fmt(rounded(v, typ)) for v in a), e, "-", "-", "-", "-"])
        for n, a, e in cases
    ]


def main() -> None:
    """Write the two data files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    OUT.mkdir(exist_ok=True)
    for typ, fname in (("f64", "freezing2.tsv"), ("f32", "freezing2_f32.tsv")):
        lines = [row(n, a) for n, a in value_args(typ)] + error_rows(typ)
        head = [
            (
                f"# generator: tools/oracle/gen_freezing2.py; python {platform.python_version()};"
                f" mpmath {mp.__version__}; numpy {np.__version__}; gsw {gsw.__version__};"
                f" date {args.date}"
            ),
            (
                f"# file: {typ} values of the second freezing row; {len(lines)} rows; precision 60"
                " digits"
            ),
            (
                "# rules as the header of tests/fixtures/values.tsv: route O |y - o| <= k eps scale"
                " (scale: |o| + sum |a do/da| + sum over Gibbs evaluations, by perturbation 1e-20);"
                " route X |y - x| <= k eps scale + |x - o|;"
                " error rows: NoValue or InvalidInput:<name>"
            ),
            (
                "# t_freezing_dp is per Pa (the gsw value is per Pa too); k = 32 (root);"
                " the inputs of the f32 file are rounded to f32 first;"
                " sa_freezing_from_t has a1 = t,"
                " a2 = p; other rows a1 = sa, a2 = p"
            ),
            "\t".join(COLUMNS),
        ]
        (OUT / fname).write_text("\n".join([*head, *lines]) + "\n", encoding="utf-8")
        print(f"{fname}: {len(lines)} rows")


if __name__ == "__main__":
    sys.exit(main())
