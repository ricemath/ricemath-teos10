"""Write tests/data/entropy_conv.tsv and entropy_conv_f32.tsv (routes O and X).

Run from the repository root with the oracle Python (mpmath, numpy and gsw):

    nice -n 10 <oracle python> -I tools/oracle/gen_entropy_conv.py --date YYYY-MM-DD

Route O is mpmath at 60 digits on the definitions of formulas.py (imported, not changed); the
scale is that of PLAN.md C9. Route X is the gsw package in float64. The generator stops (exit 1)
when a gsw value differs from route O by more than 1e-12 times the scale.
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
    from collections.abc import Callable
    from types import ModuleType

HERE = pathlib.Path(__file__).resolve().parent
DATA = HERE.parent.parent / "tests" / "data"
DPS = 60
H = mp.mpf(10) ** -20  # the relative size of the perturbations that measure the scale
X_TOL = 1e-12  # largest difference of a gsw value and route O, units of the scale
mpf = mp.mpf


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


def entropy_from_pt(sa: mp.mpf, pt: mp.mpf) -> mp.mpf:
    """Return the entropy -g_t(SA, pt, 0)."""
    return -F.gibbs((0, 1, 0), sa, pt, 0, "eta")


def pt_from_entropy(sa: mp.mpf, entropy: mp.mpf) -> mp.mpf:
    """Return pt with entropy_from_pt(SA, pt) = entropy (Newton; slope -g_tt)."""
    return F.newton(
        lambda x: -F.gibbs((0, 1, 0), sa, x, 0, "r") - entropy,
        lambda x: -F.gibbs((0, 2, 0), sa, x, 0, "rd"),
        F.const("T0") * mp.expm1(entropy / F.const("CP0")),
    )


def entropy_from_ct(sa: mp.mpf, ct: mp.mpf) -> mp.mpf:
    """Return entropy_from_pt(SA, pt_from_ct(SA, CT))."""
    return entropy_from_pt(sa, F.pt_from_ct(sa, ct))


def ct_from_entropy(sa: mp.mpf, entropy: mp.mpf) -> mp.mpf:
    """Return ct_from_pt(SA, pt_from_entropy(SA, entropy))."""
    return F.ct_from_pt(sa, pt_from_entropy(sa, entropy), "out")


# name: (second argument name, k, route O, route X)
FUNCS: dict[str, tuple[str, int, Callable, Callable]] = {
    "entropy_from_pt": ("pt", 16, entropy_from_pt, gsw.entropy_from_pt),
    "pt_from_entropy": ("entropy", 32, pt_from_entropy, gsw.pt_from_entropy),
    "entropy_from_ct": ("ct", 32, entropy_from_ct, gsw.entropy_from_CT),
    "ct_from_entropy": ("entropy", 32, ct_from_entropy, gsw.CT_from_entropy),
}
# The entropy inputs of an inverse are the values of its forward function at the states.
FORWARD = {"pt_from_entropy": entropy_from_pt, "ct_from_entropy": entropy_from_ct}
SALINITIES = (0.0, 10.0, 35.16504, 42.0)
TEMPERATURES = (-2.0, 0.0, 10.0, 25.0, 40.0)


def oracle(fn: Callable, args: tuple) -> tuple[mp.mpf, mp.mpf]:
    """Return route O and its scale (arguments and Gibbs sites perturbed)."""
    a = [mpf(v) for v in args]
    F.PERT.clear()
    F.SITES.clear()
    o = fn(*a)
    sites = sorted(F.SITES)
    scale = abs(o)
    for i, v in enumerate(a):
        if v == 0:
            continue
        b = list(a)
        b[i] = v * (1 + H)
        scale += abs((fn(*b) - o) / H)
    for site in sites:
        F.PERT.clear()
        F.PERT[site] = H
        scale += abs((fn(*a) - o) / H)
    F.PERT.clear()
    return o, scale


def fmt(v: float) -> str:
    """Return the shortest round-trip text of a float."""
    return repr(float(v))


def value_row(name: str, args: tuple) -> tuple[str, float]:
    """Return one value row and the distance of route X from route O in units of the scale."""
    _, k, route_o, route_x = FUNCS[name]
    o, scale = oracle(route_o, args)
    x = float(route_x(*args))
    dx = float(abs(x - o) / scale)
    if not math.isfinite(x) or dx > X_TOL:
        msg = f"gsw differs from route O by {dx:.3e} scale: {name} {args}"
        raise ArithmeticError(msg)
    cols = [name, *map(fmt, args), "-", fmt(o), fmt(scale), str(k), fmt(x)]
    return "\t".join(cols), dx


def error_rows(name: str, rounded: Callable) -> list[str]:
    """Return the InvalidInput rows of both arguments of one function."""
    second = FUNCS[name][0]
    nan, inf = math.nan, math.inf
    cases = [((v, 10.0), "sa") for v in (nan, -1.0, inf)]
    cases += [((35.0, v), second) for v in (nan, inf, -inf)]
    return [
        "\t".join([name, *(fmt(rounded(v)) for v in args), f"InvalidInput:{arg}", *["-"] * 4])
        for args, arg in cases
    ]


def build(typ: str) -> tuple[list[str], float]:
    """Return the data lines of one file and the largest route X distance."""
    def rounded(v: float) -> float:
        return float(np.float32(v)) if typ == "f32" else float(v)

    lines: list[str] = []
    worst = 0.0
    for name in FUNCS:
        for sa in map(rounded, SALINITIES):
            for t in map(rounded, TEMPERATURES):
                forward = FORWARD.get(name)
                second = t if forward is None else rounded(forward(mpf(sa), mpf(t)))
                line, dx = value_row(name, (sa, second))
                lines.append(line)
                worst = max(worst, dx)
        lines += error_rows(name, rounded)
    return lines, worst


def main() -> None:
    """Write the two data files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = DPS
    versions = (
        f"python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__};"
        f" gsw {gsw.__version__}"
    )
    DATA.mkdir(exist_ok=True)
    for typ, fname in (("f64", "entropy_conv.tsv"), ("f32", "entropy_conv_f32.tsv")):
        lines, worst = build(typ)
        header = [
            f"# generator: tools/oracle/gen_entropy_conv.py 1.0; {versions}; date {args.date}",
            (
                f"# {typ} values; {len(lines)} rows; route O: mpmath at {DPS} digits; f32 inputs"
                " are rounded to f32 and the oracle is computed at the rounded inputs"
            ),
            "# route O check: |y - o| <= k * eps * scale (scale as PLAN.md C9)",
            (
                "# route X (gsw, float64): |y - x| <= k * eps * scale + |x - o|; largest |x - o|"
                f" here {worst:.2e} scale (the generator stops above {X_TOL:.0e})"
            ),
            "function\ta1\ta2\terror\to\tscale\tk\tx",
        ]
        (DATA / fname).write_text("\n".join(header + lines) + "\n", encoding="utf-8")
        sys.stdout.write(f"{fname}: {len(lines)} rows, worst x {worst:.3e}\n")


if __name__ == "__main__":
    main()
