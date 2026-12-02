"""Write tests/data/melting.tsv and melting_f32.tsv: melting ice into seawater.

Run from the repository root with the oracle Python (mpmath, numpy and gsw):

    nice -n 10 <oracle python> -I tools/oracle/gen_melting.py --date YYYY-MM-DD

Route O is mpmath at 60 digits from formulas.py (read only); scale and k are those of PLAN.md C9
(k 32, a root). Route X is built from the exact-route functions of gsw (enthalpy_CT_exact,
enthalpy_ice, CT_from_enthalpy_exact), not from the series melting functions of gsw. Columns:
function variant a1 .. a5 error o scale k x. The ratio rows have x from a small melted fraction
and drop it ('-') when it is far from route O. The run stops when an exact gsw value differs from
route O or when route O is not finite.
"""

from __future__ import annotations

import argparse
import importlib.util
import math
import pathlib
import platform
import random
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
H = mp.mpf(10) ** -20
X_EXACT_TOL = 1e-12
X_RATIO_TOL = 1e-4
W_SMALL = 1e-6
K_ROOT = 32
NARGS = 5
NAN = float("nan")
INF = float("inf")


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


def enthalpy_ice(t: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return the enthalpy of ice Ih, g - (T0 + t) g_t."""
    return F.gibbs_ice(0, 0, t, p, "ia") - (F.const("T0") + t) * F.gibbs_ice(1, 0, t, p, "ib")


def enthalpy_ct(sa: mp.mpf, ct: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return the enthalpy of seawater from (SA, CT, p)."""
    return F.energy_fn("enthalpy_t", sa, F.t_from_ct(sa, ct, p), p)


def ratio(sa: mp.mpf, ct: mp.mpf, p: mp.mpf, t_ih: mp.mpf) -> mp.mpf:
    """Return dSA/dCT of melting ice: sa h_ct / (h - h_ih - sa h_sa)."""
    t = F.t_from_ct(sa, ct, p)
    pt = F.pt_from_ct(sa, ct)
    big_t, big_pt = F.const("T0") + t, F.const("T0") + pt
    h_ct = F.const("CP0") * big_t / big_pt
    g_s_pt = F.gibbs((1, 0, 0), sa, pt, mpf(0), "gp")
    h_sa = F.gibbs((1, 0, 0), sa, t, p, "gs") - big_t * g_s_pt / big_pt
    h = F.energy_fn("enthalpy_t", sa, t, p)
    return sa * h_ct / (h - enthalpy_ice(t_ih, p) - sa * h_sa)


def into(sa: mp.mpf, ct: mp.mpf, p: mp.mpf, w: mp.mpf, t_ih: mp.mpf) -> tuple:
    """Return (sa_f, ct_f) after melting the mass fraction w of ice."""
    sa_f = (1 - w) * sa
    h_f = (1 - w) * enthalpy_ct(sa, ct, p) + w * enthalpy_ice(t_ih, p)

    def res(x: mp.mpf) -> mp.mpf:
        return enthalpy_ct(sa_f, x, p) - h_f

    def slope(x: mp.mpf) -> mp.mpf:
        t = F.t_from_ct(sa_f, x, p)
        return F.const("CP0") * (F.const("T0") + t) / (F.const("T0") + F.pt_from_ct(sa_f, x))

    return sa_f, F.newton(res, slope, ct)


def route_o(name: str, variant: str, a: list) -> mp.mpf:
    """Return route O of a row at mpf arguments."""
    if name == "melting_ice_sa_ct_ratio":
        return ratio(*a[:4])
    if name == "melting_ice_equilibrium_sa_ct_ratio":
        sa, p = a[:2]
        return ratio(sa, F.ct_freezing(sa, p), p, F.t_freezing(sa, p))
    sa_f, ct_f = into(*a[:5])
    return sa_f if variant == "sa" else ct_f


def gsw_into(sa: float, ct: float, p: float, w: float, t_ih: float) -> tuple:
    """Return (sa_f, ct_f) from the exact-route functions of gsw."""
    sa_f = (1 - w) * sa
    h_f = (1 - w) * float(gsw.enthalpy_CT_exact(sa, ct, p)) + w * float(gsw.enthalpy_ice(t_ih, p))
    return sa_f, float(gsw.CT_from_enthalpy_exact(sa_f, h_f, p))


def route_x(name: str, variant: str, a: tuple) -> float:
    """Return the gsw-built value of a row (route X)."""
    if name == "melting_ice_equilibrium_sa_ct_ratio":
        sa, p = a[:2]
        t_f = float(gsw.t_freezing(sa, p, 0.0))
        ct_f = float(gsw.CT_freezing(sa, p, 0.0))
        return route_x("melting_ice_sa_ct_ratio", "-", (sa, ct_f, p, t_f))
    if name == "melting_ice_sa_ct_ratio":
        sa, ct, p, t_ih = a[:4]
        sa_f, ct_f = gsw_into(sa, ct, p, W_SMALL, t_ih)
        return (sa_f - sa) / (ct_f - ct)
    sa_f, ct_f = gsw_into(*a[:5])
    return sa_f if variant == "sa" else ct_f


def evaluate(task: tuple) -> tuple:
    """Return (o, scale, x) of one value row (runs in a worker process)."""
    name, variant, args = task
    mp.mp.dps = DPS
    a = [mpf(v) for v in args]
    F.PERT.clear()
    F.SITES.clear()
    o = route_o(name, variant, a)
    sites = sorted(F.SITES)
    scale = abs(o)
    for i, v in enumerate(a):
        if v == 0:
            continue
        b = list(a)
        b[i] = v * (1 + H)
        scale += abs((route_o(name, variant, b) - o) / H)
    for site in sites:
        F.PERT.clear()
        F.PERT[site] = H
        scale += abs((route_o(name, variant, a) - o) / H)
    F.PERT.clear()
    return o, scale, route_x(name, variant, args)


def rounded(v: float, typ: str) -> float:
    """Return v rounded to the type (f32: the nearest binary32 value)."""
    return float(np.float32(v)) if typ == "f32" else float(v)


def value_cases(typ: str) -> list[tuple]:
    """Return the value cases (function, variant, args), states chosen by a fixed seed."""
    mp.mp.dps = DPS
    rng = vars(random)["Random"](10)  # a seeded generator for fixed states, not for secrets
    cases = []
    for i in range(36):
        sa = round(rng.uniform(5, 40), 3)
        p = round(rng.uniform(0, 4000), 1) if i % 4 else 0.0
        sa, p = rounded(sa, typ), rounded(p, typ)
        t_f = float(F.t_freezing(mpf(sa), mpf(p)))
        ct_f = float(F.ct_freezing(mpf(sa), mpf(p)))
        ct = rounded(round(ct_f + rng.uniform(0.05, 20 - ct_f), 3), typ)
        t_ih = rounded(round(rng.uniform(-20, t_f), 3), typ)
        ct_in = rounded(round(ct_f + rng.uniform(3, 20 - ct_f + 3), 3), typ)
        w_max = min(0.1, (ct_in - ct_f - 1.0) / 90)  # the final CT stays above freezing
        w = rounded(round(rng.uniform(0, w_max), 4), typ)
        if i < 16:
            cases.append(("melting_ice_equilibrium_sa_ct_ratio", "-", (sa, p)))
        if i < 16:
            cases.append(("melting_ice_sa_ct_ratio", "-", (sa, ct, p, t_ih)))
        if i >= 16:
            cases.append(("melting_ice_into_seawater", "sa", (sa, ct_in, p, w, t_ih)))
            cases.append(("melting_ice_into_seawater", "ct", (sa, ct_in, p, w, t_ih)))
    cold = (35.0, rounded(-1.9, typ), 0.0, rounded(-2.0, typ))
    cases.append(("melting_ice_sa_ct_ratio", "-", cold))
    cases.append(("melting_ice_into_seawater", "ct", (35.0, 5.0, 0.0, 0.0, -10.0)))
    return cases


def error_cases() -> list[tuple]:
    """Return the input error cases (function, variant, args, argument name)."""
    ratio_name, eq_name, into_name = (
        "melting_ice_sa_ct_ratio",
        "melting_ice_equilibrium_sa_ct_ratio",
        "melting_ice_into_seawater",
    )
    out = []
    for index, value, label in ((0, NAN, "sa"), (0, 0.0, "sa"), (0, -1.0, "sa"), (1, NAN, "ct"),
                                (1, INF, "ct"), (2, -1.0, "p"), (2, NAN, "p"), (3, NAN, "t_ih"),
                                (3, INF, "t_ih")):
        args = [35.0, 5.0, 100.0, -10.0]
        args[index] = value
        out.append((ratio_name, "-", tuple(args), label))
    for index, value, label in ((0, NAN, "sa"), (0, 0.0, "sa"), (1, -1.0, "p"), (1, NAN, "p")):
        args = [35.0, 100.0]
        args[index] = value
        out.append((eq_name, "-", tuple(args), label))
    for index, value, label in ((0, 0.0, "sa"), (1, NAN, "ct"), (2, -1.0, "p"), (3, -0.5, "w_ih"),
                                (3, 1.0, "w_ih"), (3, NAN, "w_ih"), (4, NAN, "t_ih")):
        args = [35.0, 5.0, 100.0, 0.05, -10.0]
        args[index] = value
        out.append((into_name, "sa", tuple(args), label))
    return out


def columns(args: tuple) -> list[str]:
    """Return the argument columns of a row."""
    return [repr(float(v)) for v in args] + ["-"] * (NARGS - len(args))


def build(typ: str, tasks: list, results: list) -> list[str]:
    """Return the data lines of one file."""
    lines = []
    for (name, variant, args), (o, scale, x) in zip(tasks, results, strict=True):
        where = f"{typ} {name} {variant} {args}"
        if not mp.isfinite(o) or not math.isfinite(x):
            msg = f"no finite value: {where}"
            raise ArithmeticError(msg)
        far = abs(x - float(o)) / float(scale)
        xt = repr(x)
        if name == "melting_ice_into_seawater":
            if far > X_EXACT_TOL:
                msg = f"gsw differs from route O by {far:.3e} scale: {where}"
                raise ArithmeticError(msg)
        elif abs(x - float(o)) > X_RATIO_TOL * abs(float(o)):
            xt = "-"
        lines.append("\t".join([name, variant, *columns(args), "-", repr(float(o)),
                                repr(float(scale)), str(K_ROOT), xt]))
    for name, variant, args, label in error_cases():
        cols = columns(tuple(rounded(v, typ) for v in args))
        lines.append("\t".join([name, variant, *cols, f"InvalidInput:{label}", *["-"] * 4]))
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
    names = ["function", "variant", "a1", "a2", "a3", "a4", "a5", "error", "o", "scale", "k", "x"]
    tasks = {t: value_cases(t) for t in ("f64", "f32")}
    with ProcessPoolExecutor(max_workers=8) as pool:
        flat = list(pool.map(evaluate, tasks["f64"] + tasks["f32"], chunksize=1))
    n64 = len(tasks["f64"])
    results = {"f64": flat[:n64], "f32": flat[n64:]}
    for typ, fname, eps in (("f64", "melting.tsv", "2^-52"), ("f32", "melting_f32.tsv", "2^-23")):
        lines = build(typ, tasks[typ], results[typ])
        head = [
            f"# generator: tools/oracle/gen_melting.py; {versions}; date {date}",
            f"# file: {typ} values; {len(lines)} rows; eps = {eps}; route O: mpmath {DPS} digits",
            (
                "# rules as the header of tests/fixtures/values.tsv: route O |y - o| <= k eps"
                " scale (scale by perturbation 1e-20, PLAN.md C9, k = 32)"
            ),
            (
                "# route X |y - x| <= k eps scale + |x - o|; '-': none or dropped. Arguments:"
                " ratio sa ct p t_ih; equilibrium sa p; into sa ct p w_ih t_ih (variant sa or ct"
                " = the first or second result); error rows: InvalidInput:<name>"
            ),
        ]
        body = [*head, "\t".join(names), *lines]
        (DATA / fname).write_text("\n".join(body) + "\n", encoding="utf-8")
        print(f"{fname}: {len(lines)} rows")


if __name__ == "__main__":
    main()
