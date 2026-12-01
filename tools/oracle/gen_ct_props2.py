"""Write tests/data/ct_props2.tsv and ct_props2_f32.tsv: more properties of (SA, CT, p).

Run from the repository root with the oracle Python (mpmath, numpy and gsw):

    nice -n 10 <oracle python> -I tools/oracle/gen_ct_props2.py --date YYYY-MM-DD

Route O is the direct form of formulas.py (read only) at 60 digits, the scale and k = 32 are
those of PLAN.md C9, and route X is the gsw package. The columns and check rules are those of
tests/fixtures/values.tsv with the arguments a1 .. a3. The run stops when an exact gsw value
differs from route O or when route O is not finite.
"""

from __future__ import annotations

import argparse
import importlib.util
import math
import pathlib
import platform
from concurrent.futures import ProcessPoolExecutor
from typing import TYPE_CHECKING

import gsw
import mpmath as mp
import numpy as np

if TYPE_CHECKING:
    from types import ModuleType

HERE = pathlib.Path(__file__).resolve().parent
DATA = HERE.parent.parent / "tests" / "data"
DPS = 60
H = mp.mpf(10) ** -20  # the relative size of the perturbations that measure the scale
X_EXACT_TOL = 1e-12
X_DROP = 1e-6
K_ROOT = 32
NARGS = 3
SIGMAS = {"sigma1": 1000.0, "sigma2": 2000.0, "sigma3": 3000.0, "sigma4": 4000.0}
WITH_P = ("enthalpy", "internal_energy", "kappa", "alpha_on_beta")
SA_STATES = (0.0, 10.0, 35.16504, 42.0)
CT_STATES = (-1.5, 4.0, 15.0, 30.0)
P_STATES = (0.0, 1000.0, 4000.0, 10000.0)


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


def route_o(name: str, a: list) -> mp.mpf:
    """Return route O of a function at mpf arguments."""
    if name in SIGMAS:
        return F.ct_props_fn("rho", a[0], a[1], mp.mpf(SIGMAS[name])) - 1000
    sa, ct, p = a
    if name == "alpha_on_beta":
        return F.ct_props_fn("alpha", sa, ct, p) / F.ct_props_fn("beta", sa, ct, p)
    t = F.t_from_ct(sa, ct, p)
    if name == "kappa":
        return F.density_fn("kappa_t", sa, t, p)
    return F.energy_fn(f"{name}_t", sa, t, p)


def gsw_rho(sa: float, ct: float, p: float) -> float:
    """Return the exact-route density of gsw from (SA, CT, p)."""
    return float(gsw.rho_t_exact(sa, gsw.t_from_CT(sa, ct, p), p))


def route_x(name: str, a: tuple) -> float:
    """Return the gsw value of a function at float arguments (route X)."""
    if name in SIGMAS:
        return gsw_rho(a[0], a[1], SIGMAS[name]) - 1000
    sa, ct, p = a
    if name == "enthalpy":
        return float(gsw.enthalpy_CT_exact(sa, ct, p))
    if name == "alpha_on_beta":
        h = 1e-3
        d_ct = (gsw_rho(sa, ct + h, p) - gsw_rho(sa, ct - h, p)) / (2 * h)
        d_sa = (gsw_rho(sa + h, ct, p) - gsw_rho(sa - h, ct, p)) / (2 * h)
        return -d_ct / d_sa
    t = gsw.t_from_CT(sa, ct, p)
    if name == "kappa":
        return float(gsw.kappa_t_exact(sa, t, p))
    pa = 101325.0 + 1e4 * p
    return float(gsw.enthalpy_t_exact(sa, t, p) - pa * gsw.specvol_t_exact(sa, t, p))


def evaluate(task: tuple) -> tuple:
    """Return (o, scale, x) of one value row (runs in a worker process)."""
    name, args = task
    mp.mp.dps = DPS
    a = [mp.mpf(v) for v in args]
    F.PERT.clear()
    F.SITES.clear()
    o = route_o(name, a)
    sites = sorted(F.SITES)
    scale = abs(o)
    for i, v in enumerate(a):
        if v == 0:
            continue
        b = list(a)
        b[i] = v * (1 + H)
        scale += abs((route_o(name, b) - o) / H)
    for site in sites:
        F.PERT.clear()
        F.PERT[site] = H
        scale += abs((route_o(name, a) - o) / H)
    F.PERT.clear()
    return o, scale, route_x(name, args)


def value_cases() -> list[tuple]:
    """Return the value cases (function, args) on the CT grid of the ct_props rows."""
    pairs = [(sa, ct) for sa in SA_STATES for ct in CT_STATES]
    states = [(sa, ct, p) for sa, ct in pairs for p in P_STATES]
    cases = [(name, s) for name in SIGMAS for s in pairs]
    for name in WITH_P:
        if name == "alpha_on_beta":
            cases += [(name, s) for s in [s for s in states if s[0] > 0][::2]]
        else:
            cases += [(name, s) for s in states[::3]]
    return cases


def error_cases() -> list[tuple]:
    """Return the input error cases (function, args, argument name)."""
    nan, inf = float("nan"), float("inf")
    out = []
    for name in (*SIGMAS, *WITH_P):
        base = (35.0, 10.0) if name in SIGMAS else (35.0, 10.0, 1000.0)
        bad = [(0, nan, "sa"), (0, -1.0, "sa"), (1, nan, "ct"), (1, inf, "ct")]
        if name not in SIGMAS:
            bad += [(2, nan, "p"), (2, -1.0, "p")]
        if name == "alpha_on_beta":
            bad.append((0, 0.0, "sa"))
        for index, value, label in bad:
            args = list(base)
            args[index] = value
            out.append((name, tuple(args), label))
    return out


def rounded(v: float, typ: str) -> float:
    """Return v rounded to the type (f32: the nearest binary32 value)."""
    return float(np.float32(v)) if typ == "f32" else float(v)


def columns(args: tuple) -> list[str]:
    """Return the argument columns of a row."""
    return [repr(float(v)) for v in args] + ["-"] * (NARGS - len(args))


def build(typ: str) -> list[str]:
    """Return the data lines of one file."""
    tasks = [(n, tuple(rounded(v, typ) for v in a)) for n, a in value_cases()]
    with ProcessPoolExecutor(max_workers=8) as pool:
        results = list(pool.map(evaluate, tasks))
    lines = []
    for (name, args), (o, scale, x) in zip(tasks, results, strict=True):
        where = f"{typ} {name} {args}"
        if not mp.isfinite(o) or not math.isfinite(x):
            msg = f"no finite value: {where}"
            raise ArithmeticError(msg)
        far = abs(x - float(o)) / float(scale)
        xt = repr(x)
        if name == "alpha_on_beta":
            xt = "-" if far > X_DROP else xt
        elif far > X_EXACT_TOL:
            msg = f"gsw differs from route O by {far:.3e} scale: {where}"
            raise ArithmeticError(msg)
        lines.append("\t".join([name, "-", *columns(args), "-", repr(float(o)), mp.nstr(o, 30),
                                repr(float(scale)), str(K_ROOT), xt]))
    for name, args, label in error_cases():
        cols = columns(tuple(rounded(v, typ) for v in args))
        lines.append("\t".join([name, "-", *cols, f"InvalidInput:{label}", *["-"] * 5]))
    return lines


def main() -> None:
    """Write the two data files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    versions = (
        f"python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__};"
        f" gsw {gsw.__version__}"
    )
    DATA.mkdir(exist_ok=True)
    names = ["function", "variant", "a1", "a2", "a3", "error", "o", "o_dec", "scale", "k", "x"]
    for typ, fname, eps in (("f64", "ct_props2.tsv", "2^-52"),
                            ("f32", "ct_props2_f32.tsv", "2^-23")):
        lines = build(typ)
        head = [
            f"# generator: tools/oracle/gen_ct_props2.py; {versions}; date {date}",
            f"# file: {typ} values; {len(lines)} rows; eps = {eps}; route O: mpmath {DPS} digits",
            "# route O check: |y - o| <= k * eps * scale (PLAN.md C9, k = 32)",
            "# route X check: |y - x| <= k * eps * scale + |x - o|; '-': none or dropped",
        ]
        body = [*head, "\t".join(names), *lines]
        (DATA / fname).write_text("\n".join(body) + "\n", encoding="utf-8")
        print(f"{fname}: {len(lines)} rows")


if __name__ == "__main__":
    main()
