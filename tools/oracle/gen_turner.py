"""Write tests/data/turner.tsv and turner_f32.tsv: Turner angle, stability ratio and gravity.

Run from the repository root with the oracle Python (mpmath, numpy and gsw):

    nice -n 10 <oracle python> -I tools/oracle/gen_turner.py --date YYYY-MM-DD

Route O is mpmath at 60 digits with alpha and beta of formulas.py (read only); the scale and
k = 32 are those of PLAN.md C9. Route X is the gsw package (exact-route alpha and beta; gravity
from gsw.grav at gsw.p_from_z). The columns and check rules are those of tests/fixtures/values.tsv
with the arguments a1 .. a6. Before it writes, the run checks the sign of route X once against
gsw.Turner_Rsubrho (75-term) at 1e-6 relative.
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
H = mp.mpf(10) ** -20
X_EXACT_TOL = 1e-9
X_DROP = 1e-6
K_ROOT = 32
NARGS = 6
STATES = ((10.0, 4.0, 0.0), (35.16504, 4.0, 1000.0), (35.16504, 15.0, 0.0),
          (42.0, 15.0, 4000.0), (20.0, 8.0, 2000.0))
# R_rho = alpha dCT / (beta dSA) with dSA = 0.03 and alpha / beta about 1 / 3.8
CLASSES = {
    "fingering": (1.5, 3.0, 6.0, 12.0),
    "diffusive": (0.15, 0.4, 0.7, 0.9),
    "unstable": (-0.5, -1.5, -4.0, -9.0),
}
DSA = 0.03
DP_DBAR = (10.0, 100.0)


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
    if name == "grav":
        lat, z = a
        s = mp.sin(lat * mp.pi / 180) ** 2
        return (mp.mpf("9.780327") * (1 + (mp.mpf("5.2792e-3") + mp.mpf("2.32e-5") * s) * s)
                * (1 - mp.mpf("2.26e-7") * z))
    sa1, ct1, p1, sa2, ct2, p2 = a
    sa, ct, p = (sa1 + sa2) / 2, (ct1 + ct2) / 2, (p1 + p2) / 2
    al = F.ct_props_fn("alpha", sa, ct, p)
    be = F.ct_props_fn("beta", sa, ct, p)
    d_sa, d_ct = sa1 - sa2, ct1 - ct2
    if name == "stability_ratio":
        return al * d_ct / (be * d_sa)
    return mp.atan2(al * d_ct + be * d_sa, al * d_ct - be * d_sa) * 180 / mp.pi


def gsw_ab(args: tuple) -> tuple[float, float]:
    """Return alpha and beta of the exact route of gsw at the midpoint."""
    sa1, ct1, p1, sa2, ct2, p2 = args
    sa, ct, p = (sa1 + sa2) / 2, (ct1 + ct2) / 2, (p1 + p2) / 2
    t = gsw.t_from_CT(sa, ct, p)
    pt = gsw.pt_from_CT(sa, ct)
    gp = gsw.gibbs(0, 0, 1, sa, t, p)
    gtt = gsw.gibbs(0, 2, 0, sa, t, p)
    gtp = gsw.gibbs(0, 1, 1, sa, t, p)
    big_pt = 273.15 + pt
    al = -gtp * 3991.86795711963 / (gp * big_pt * gtt)
    dt_dsa = (gsw.gibbs(1, 0, 0, sa, pt, 0) / big_pt - gsw.gibbs(1, 1, 0, sa, t, p)) / gtt
    be = -(gsw.gibbs(1, 0, 1, sa, t, p) + gtp * dt_dsa) / gp
    return float(al), float(be)


def route_x(name: str, a: tuple) -> float:
    """Return the gsw value of a function at float arguments (route X)."""
    if name == "grav":
        lat, z = a
        return float(gsw.grav(lat, gsw.p_from_z(z, lat)))
    al, be = gsw_ab(a)
    d_sa, d_ct = a[0] - a[3], a[1] - a[4]
    if name == "stability_ratio":
        return al * d_ct / (be * d_sa)
    return math.degrees(math.atan2(al * d_ct + be * d_sa, al * d_ct - be * d_sa))


def check_sign(args: tuple) -> None:
    """Stop when route X differs from gsw.Turner_Rsubrho (75-term) by more than 1e-6 relative."""
    tu, rr, _ = gsw.Turner_Rsubrho(np.array([args[0], args[3]]), np.array([args[1], args[4]]),
                                   np.array([args[2], args[5]]))
    for want, got in ((float(tu[0]), route_x("turner_angle", args)),
                      (float(rr[0]), route_x("stability_ratio", args))):
        if abs(want - got) > 1e-6 * abs(want):
            msg = f"route X differs from gsw.Turner_Rsubrho: {want} {got}"
            raise ArithmeticError(msg)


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


def pair_cases() -> list[tuple]:
    """Return the bottle pairs (six floats): the n_squared kind and the three classes."""
    pairs = []
    for sa, ct, p in STATES:
        pairs.extend((sa, ct, p, round(sa + 0.02, 6), round(ct - dct, 6), p + 10.0)
                     for dct in (0.1, -0.1))
        for ratios in CLASSES.values():
            for r in ratios:
                d_ct = round(r * 3.8 * DSA, 5)
                pairs.extend((sa, ct, p, round(sa - DSA, 6), round(ct - d_ct, 6), p + dp)
                             for dp in DP_DBAR)
    return pairs


def grav_cases() -> list[tuple]:
    """Return (lat, z) pairs: lat -90 .. 90 in 21 steps, z 0 .. -6000 in 21 steps."""
    return [(-90.0 + 9.0 * i, -300.0 * i) for i in range(21)]


def error_cases() -> list[tuple]:
    """Return the error cases (function, args, error text)."""
    nan, inf = float("nan"), float("inf")
    out = []
    for name in ("turner_angle", "stability_ratio"):
        base = (35.0, 10.0, 1000.0, 35.02, 9.9, 1010.0)
        for index, value, label in ((0, nan, "sa1"), (0, 0.0, "sa1"), (1, nan, "ct1"),
                                    (2, -1.0, "p1"), (3, nan, "sa2"), (3, -1.0, "sa2"),
                                    (4, inf, "ct2"), (5, nan, "p2"), (5, 1000.0, "p2"),
                                    (5, 900.0, "p2")):
            args = list(base)
            args[index] = value
            out.append((name, tuple(args), f"InvalidInput:{label}"))
    out.append(("stability_ratio", (35.0, 10.0, 1000.0, 35.0, 9.9, 1010.0), "NoValue"))
    for lat, z, label in ((nan, 0.0, "lat"), (91.0, 0.0, "lat"), (-90.5, 0.0, "lat"),
                          (inf, 0.0, "lat"), (10.0, nan, "z"), (10.0, 1.0, "z"),
                          (10.0, -inf, "z")):
        out.append(("grav", (lat, z), f"InvalidInput:{label}"))
    return out


def rounded(v: float, typ: str) -> float:
    """Return v rounded to the type (f32: the nearest binary32 value)."""
    return float(np.float32(v)) if typ == "f32" else float(v)


def columns(args: tuple) -> list[str]:
    """Return the argument columns of a row."""
    return [repr(float(v)) for v in args] + ["-"] * (NARGS - len(args))


def build(typ: str) -> list[str]:
    """Return the data lines of one file."""
    pairs = [tuple(rounded(v, typ) for v in a) for a in pair_cases()]
    tasks = [(n, a) for n in ("turner_angle", "stability_ratio") for a in pairs]
    tasks += [("grav", tuple(rounded(v, typ) for v in a)) for a in grav_cases()]
    with ProcessPoolExecutor(max_workers=2) as pool:
        results = list(pool.map(evaluate, tasks))
    lines = []
    for (name, args), (o, scale, x) in zip(tasks, results, strict=True):
        where = f"{typ} {name} {args}"
        if not mp.isfinite(o) or not math.isfinite(x):
            msg = f"no finite value: {where}"
            raise ArithmeticError(msg)
        far = abs(x - float(o)) / float(scale)
        xt = repr(x)
        if name == "grav":
            xt = "-" if far > X_DROP else xt
        elif far > X_EXACT_TOL:
            msg = f"gsw differs from route O by {far:.3e} scale: {where}"
            raise ArithmeticError(msg)
        lines.append("\t".join([name, "-", *columns(args), "-", repr(float(o)), mp.nstr(o, 30),
                                repr(float(scale)), str(K_ROOT), xt]))
    for name, args, label in error_cases():
        cols = columns(tuple(rounded(v, typ) for v in args))
        lines.append("\t".join([name, "-", *cols, label, *["-"] * 5]))
    return lines


def main() -> None:
    """Write the two data files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    check_sign((10.0, 5.0, 2600.0, 10.0 - DSA, 4.9, 2610.0))
    versions = (
        f"python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__};"
        f" gsw {gsw.__version__}"
    )
    DATA.mkdir(exist_ok=True)
    names = ["function", "variant", "a1", "a2", "a3", "a4", "a5", "a6", "error", "o", "o_dec",
             "scale", "k", "x"]
    for typ, fname, eps in (("f64", "turner.tsv", "2^-52"), ("f32", "turner_f32.tsv", "2^-23")):
        lines = build(typ)
        head = [
            f"# generator: tools/oracle/gen_turner.py; {versions}; date {date}",
            f"# file: {typ} values; {len(lines)} rows; eps = {eps}; route O: mpmath {DPS} digits",
            ("# columns: function variant a1 .. a6; turner_angle and stability_ratio take"
            " (sa1, ct1, p1, sa2, ct2, p2); grav takes (lat, z); error: '-', NoValue or"
             " InvalidInput:<name>"),
            "# route O check: |y - o| <= k * eps * scale (PLAN.md C9, k = 32)",
            "# route X check: |y - x| <= k * eps * scale + |x - o|; '-': none or dropped",
        ]
        body = [*head, "\t".join(names), *lines]
        (DATA / fname).write_text("\n".join(body) + "\n", encoding="utf-8")
        print(f"{fname}: {len(lines)} rows")


if __name__ == "__main__":
    main()
