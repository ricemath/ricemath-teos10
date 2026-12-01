"""Write the fixtures of ricemath-teos10, their MANIFEST, and check the Rust coefficient file.

Run from the repository root with the oracle Python (mpmath, numpy and gsw), 1 to 3 minutes:

    nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
With --write-rust it also writes src/generated/coefficients.rs and src/generated/ice.rs; without
it, it stops when a file differs from the text that tools/oracle/coefficients.py gives. It stops
(exit 1) when routes O and S differ, when an exact route X value of gsw differs from route O, or
when a row cannot be computed.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import math
import os
import pathlib
import platform
import sys
from concurrent.futures import ProcessPoolExecutor
from typing import TYPE_CHECKING

import gsw
import mpmath as mp
import numpy as np

if TYPE_CHECKING:
    from types import ModuleType

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
RUST = {
    "coefficients": ROOT / "src" / "generated" / "coefficients.rs",
    "ice": ROOT / "src" / "generated" / "ice.rs",
}
VERSION = "1.0"
DPS = 60
H = mp.mpf(10) ** -20  # the relative size of the perturbations that measure the scale
S_TOL = mp.mpf(10) ** -40  # largest difference of routes O and S, in units of the scale
X_EXACT_TOL = 1e-12  # largest difference of an exact gsw value and route O, units of the scale
X_DROP = 1e-6  # a coarse route X value farther than this times the scale is dropped
K_FORWARD = 16
K_ROOT = 32
NARGS = 7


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
C = F.C
mpf = mp.mpf

# name: (argument names, k); the routes are in route_o, route_s and route_x.
FUNCS: dict[str, tuple[tuple[str, ...], int]] = {
    "gibbs": (("sa", "t", "p"), K_FORWARD),
    "pt_from_t": (("sa", "t", "p", "p_ref"), K_ROOT),
    "pt0_from_t": (("sa", "t", "p"), K_ROOT),
    "rho_t": (("sa", "t", "p"), K_FORWARD),
    "specvol_t": (("sa", "t", "p"), K_FORWARD),
    "alpha_wrt_t": (("sa", "t", "p"), K_FORWARD),
    "beta_const_t": (("sa", "t", "p"), K_FORWARD),
    "kappa_t": (("sa", "t", "p"), K_FORWARD),
    "kappa_const_t": (("sa", "t", "p"), K_FORWARD),
    "sound_speed_t": (("sa", "t", "p"), K_FORWARD),
    "entropy_t": (("sa", "t", "p"), K_FORWARD),
    "enthalpy_t": (("sa", "t", "p"), K_FORWARD),
    "internal_energy_t": (("sa", "t", "p"), K_FORWARD),
    "cp_t": (("sa", "t", "p"), K_FORWARD),
    "pot_enthalpy_from_pt": (("sa", "pt"), K_FORWARD),
    "ct_from_pt": (("sa", "pt"), K_FORWARD),
    "pt_from_ct": (("sa", "ct"), K_ROOT),
    "ct_from_t": (("sa", "t", "p"), K_ROOT),
    "t_from_ct": (("sa", "ct", "p"), K_ROOT),
    "sr_from_sp": (("sp",), K_FORWARD),
    "sp_from_sr": (("sr",), K_FORWARD),
    "sa_from_sp": (("sp", "delta_sa"), K_FORWARD),
    "sp_from_sa": (("sa", "delta_sa"), K_FORWARD),
    "chem_potential_water_t": (("sa", "t", "p"), K_FORWARD),
    "chem_potential_relative_t": (("sa", "t", "p"), K_FORWARD),
    "dilution_coefficient_t": (("sa", "t", "p"), K_FORWARD),
    "gibbs_ice": (("t", "p"), K_FORWARD),
    "rho_ice": (("t", "p"), K_FORWARD),
    "rho": (("sa", "ct", "p"), K_ROOT),
    "specvol": (("sa", "ct", "p"), K_ROOT),
    "alpha": (("sa", "ct", "p"), K_ROOT),
    "beta": (("sa", "ct", "p"), K_ROOT),
    "sound_speed": (("sa", "ct", "p"), K_ROOT),
    "sigma0": (("sa", "ct"), K_ROOT),
    "t_freezing": (("sa", "p"), K_ROOT),
    "ct_freezing": (("sa", "p"), K_ROOT),
    "n_squared": (("sa1", "ct1", "p1", "sa2", "ct2", "p2", "grav"), K_ROOT),
}
DENSITY = ("rho_t", "specvol_t", "alpha_wrt_t", "beta_const_t", "kappa_t", "kappa_const_t",
           "sound_speed_t")
ENERGY = ("entropy_t", "enthalpy_t", "internal_energy_t", "cp_t")
CONSERVATIVE = ("pot_enthalpy_from_pt", "ct_from_pt", "pt_from_ct", "ct_from_t", "t_from_ct")
SALINITY = ("sr_from_sp", "sp_from_sr", "sa_from_sp", "sp_from_sa")
CHEMICAL = ("chem_potential_water_t", "chem_potential_relative_t", "dilution_coefficient_t")
CT_PROPS = ("rho", "specvol", "alpha", "beta", "sound_speed", "sigma0")
FREEZING = ("t_freezing", "ct_freezing")
COARSE_X = {"alpha", "beta", "n_squared"}  # route X by finite differences of gsw values
SA_POSITIVE = {"beta_const_t", "chem_potential_relative_t", "dilution_coefficient_t", "beta"}


def order_of(variant: str) -> tuple[int, ...]:
    """Return the derivative order of a variant text such as '0,1,0'."""
    return tuple(int(v) for v in variant.split(","))


def route_o(name: str, variant: str, a: list) -> mp.mpf:
    """Return route O of a function at mpf arguments."""
    if name == "gibbs":
        return F.g_derivative(order_of(variant), *a)
    if name == "gibbs_ice":
        return F.ice_fn(name, (order_of(variant), *a))
    table = {
        "pt_from_t": lambda: F.pt_from_t(*a),
        "pt0_from_t": lambda: F.pt0_from_t(*a),
        "rho_ice": lambda: F.ice_fn(name, tuple(a)),
        "n_squared": lambda: F.n_squared(tuple(a)),
    }
    if name in table:
        return table[name]()
    return dispatch(name, a, numeric=False)


def dispatch(name: str, a: list, *, numeric: bool) -> mp.mpf:
    """Return route O (numeric=False) or route S of the functions of the stub modules."""
    pick = {
        DENSITY: lambda: (F.density_fn_s if numeric else F.density_fn)(name, *a),
        ENERGY: lambda: F.energy_fn(name, *a, numeric=numeric),
        CONSERVATIVE: lambda: (F.conservative_fn_s if numeric else F.conservative_fn)(
            name, tuple(a)
        ),
        SALINITY: lambda: F.salinity_fn(name, tuple(a)),
        CHEMICAL: lambda: F.chemical_fn(name, *a, numeric=numeric),
        CT_PROPS: lambda: (F.ct_props_fn_s if numeric else F.ct_props_fn)(
            name, a[0], a[1], a[2] if len(a) > 2 else mpf(0)
        ),
        FREEZING: lambda: F.freezing_fn(name, *a, numeric=numeric),
    }
    for group, fn in pick.items():
        if name in group:
            return fn()
    raise KeyError(name)


def route_s(name: str, variant: str, a: list) -> mp.mpf:
    """Return route S of a function at mpf arguments."""
    if name == "gibbs":
        return F.gibbs_numeric(order_of(variant), *a)
    if name == "gibbs_ice":
        return F.ice_fn(name, (order_of(variant), *a), numeric=True)
    table = {
        "pt_from_t": lambda: F.pt_from_t_s(*a),
        "pt0_from_t": lambda: F.pt_from_t_s(*a, mpf(0)),
        "rho_ice": lambda: F.ice_fn(name, tuple(a), numeric=True),
        "n_squared": lambda: F.n_squared(tuple(a), numeric=True),
    }
    if name in table:
        return table[name]()
    return dispatch(name, a, numeric=True)


def gsw_rho_ct(sa: float, ct: float, p: float) -> float:
    """Return the exact-route density of gsw from (SA, CT, p)."""
    return float(gsw.rho_t_exact(sa, gsw.t_from_CT(sa, ct, p), p))


def gsw_alpha_beta(sa: float, ct: float, p: float) -> tuple[float, float]:
    """Return alpha and beta from central differences of the exact gsw density (coarse)."""
    h_ct, h_sa = 1e-3, 1e-3
    rho = gsw_rho_ct(sa, ct, p)
    d_ct = (gsw_rho_ct(sa, ct + h_ct, p) - gsw_rho_ct(sa, ct - h_ct, p)) / (2 * h_ct)
    d_sa = (gsw_rho_ct(sa + h_sa, ct, p) - gsw_rho_ct(sa - h_sa, ct, p)) / (2 * h_sa)
    return -d_ct / rho, d_sa / rho


def gsw_n_squared(a: tuple) -> float:
    """Return N^2 from the exact gsw pieces at the mid point (coarse)."""
    sa1, ct1, p1, sa2, ct2, p2, grav = a
    sa, ct, p = (sa1 + sa2) / 2, (ct1 + ct2) / 2, (p1 + p2) / 2
    alpha, beta = gsw_alpha_beta(sa, ct, p)
    rho = gsw_rho_ct(sa, ct, p)
    return grav**2 * rho * (beta * (sa2 - sa1) - alpha * (ct2 - ct1)) / ((p2 - p1) * 1e4)


def gsw_gibbs_based(name: str, sa: float, t: float, p: float) -> float:
    """Return a value of gsw built from gsw.gibbs where gsw has no function of its own."""
    g = gsw.gibbs
    if name == "kappa_const_t":
        return float(-g(0, 0, 2, sa, t, p) / g(0, 0, 1, sa, t, p))
    if name == "internal_energy_t":
        big_t = 273.15 + t
        return float(
            g(0, 0, 0, sa, t, p)
            - big_t * g(0, 1, 0, sa, t, p)
            - (101325.0 + p * 1e4) * g(0, 0, 1, sa, t, p)
        )
    if name == "chem_potential_relative_t":
        return float(g(1, 0, 0, sa, t, p))
    raise KeyError(name)


def route_x(name: str, variant: str, a: tuple) -> float:
    """Return the gsw value of a function at float arguments (route X)."""
    plain = {
        "pt_from_t": gsw.pt_from_t,
        "pt0_from_t": gsw.pt0_from_t,
        "rho_t": gsw.rho_t_exact,
        "specvol_t": gsw.specvol_t_exact,
        "alpha_wrt_t": gsw.alpha_wrt_t_exact,
        "beta_const_t": gsw.beta_const_t_exact,
        "kappa_t": gsw.kappa_t_exact,
        "sound_speed_t": gsw.sound_speed_t_exact,
        "entropy_t": gsw.entropy_from_t,
        "enthalpy_t": gsw.enthalpy_t_exact,
        "cp_t": gsw.cp_t_exact,
        "ct_from_pt": gsw.CT_from_pt,
        "pt_from_ct": gsw.pt_from_CT,
        "ct_from_t": gsw.CT_from_t,
        "t_from_ct": gsw.t_from_CT,
        "sr_from_sp": gsw.SR_from_SP,
        "sp_from_sr": gsw.SP_from_SR,
        "chem_potential_water_t": gsw.chem_potential_water_t_exact,
        "dilution_coefficient_t": gsw.dilution_coefficient_t_exact,
        "rho_ice": gsw.rho_ice,
        "sound_speed": lambda sa, ct, p: gsw.sound_speed_t_exact(sa, gsw.t_from_CT(sa, ct, p), p),
        "rho": gsw_rho_ct,
        "specvol": lambda sa, ct, p: 1 / gsw_rho_ct(sa, ct, p),
        "sigma0": lambda sa, ct: gsw_rho_ct(sa, ct, 0.0) - 1000,
        "t_freezing": lambda sa, p: gsw.t_freezing(sa, p, 0.0),
        "ct_freezing": lambda sa, p: gsw.CT_freezing(sa, p, 0.0),
        "pot_enthalpy_from_pt": lambda sa, pt: gsw.CT_from_pt(sa, pt) * float(C.CP0),
        "sa_from_sp": lambda sp, d: gsw.SR_from_SP(sp) + d,
        "sp_from_sa": lambda sa, d: gsw.SP_from_SR(sa - d),
        "alpha": lambda sa, ct, p: gsw_alpha_beta(sa, ct, p)[0],
        "beta": lambda sa, ct, p: gsw_alpha_beta(sa, ct, p)[1],
        "n_squared": lambda *v: gsw_n_squared(v),
    }
    if name in {"gibbs", "gibbs_ice"}:
        return float(getattr(gsw, name)(*order_of(variant), *a))
    if name in plain:
        return float(plain[name](*a))
    return gsw_gibbs_based(name, *a)


def evaluate(task: tuple) -> tuple:
    """Return (o, scale, s, x) of one value row (runs in a worker process)."""
    name, variant, args, want_s = task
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
    s = route_s(name, variant, a) if want_s else None
    x = route_x(name, variant, tuple(args))
    return o, scale, s, (x if math.isfinite(x) else None)


def rounded(v: float, typ: str) -> float:
    """Return v rounded to the type (f32: the nearest binary32 value)."""
    return float(np.float32(v)) if typ == "f32" else float(v)


STATES = [
    (sa, t, p)
    for sa in (0.0, 0.01, 10.0, 35.16504, 42.0)
    for t in (-2.0, 0.0, 4.0, 15.0, 30.0, 40.0)
    for p in (0.0, 1000.0, 4000.0, 10000.0)
] + [(1e-6, 10.0, 0.0), (120.0, 25.0, 0.0), (50.0, 70.0, 0.0), (35.16504, -5.0, 0.0)]
SMALL_STATES = [
    (sa, t, p)
    for sa in (0.0, 10.0, 35.16504, 42.0)
    for t in (-1.5, 4.0, 15.0, 30.0)
    for p in (0.0, 1000.0, 4000.0, 10000.0)
]
GIBBS_ORDERS = ["0,0,0", "1,0,0", "0,1,0", "0,0,1", "2,0,0", "1,1,0", "1,0,1", "0,2,0", "0,1,1",
                "0,0,2"]
ICE_ORDERS = ["0,0", "1,0", "0,1", "2,0", "1,1", "0,2"]


def value_cases() -> list[tuple]:
    """Return the value cases (function, variant, args, every-th row with route S)."""
    cases: list[tuple] = []
    for v in GIBBS_ORDERS:
        ns = order_of(v)[0]
        cases += [("gibbs", v, s, 1) for s in STATES if ns == 0 or s[0] > 0]
    cases += [("pt0_from_t", "-", s, 4) for s in STATES]
    cases += [("pt_from_t", "-", (*s, pr), 4) for s in STATES for pr in (1000.0, 10000.0)]
    for name in DENSITY + ENERGY + CHEMICAL:
        need_positive = name in SA_POSITIVE
        cases += [(name, "-", s, 2) for s in STATES if not need_positive or s[0] > 0]
    pairs = [(sa, x) for sa in (0.0, 0.01, 10.0, 35.16504, 42.0) for x in (-2.0, 0.0, 10.0, 25.0,
                                                                            40.0)]
    cases += [("pot_enthalpy_from_pt", "-", s, 1) for s in pairs]
    cases += [("ct_from_pt", "-", s, 1) for s in pairs]
    cases += [("pt_from_ct", "-", s, 2) for s in pairs]
    cases += [("ct_from_t", "-", s, 4) for s in SMALL_STATES]
    cases += [("t_from_ct", "-", s, 4) for s in SMALL_STATES]
    sps = (0.0, 1e-3, 10.0, 35.0, 42.0)
    cases += [("sr_from_sp", "-", (sp,), 1) for sp in sps]
    cases += [("sp_from_sr", "-", (sp,), 1) for sp in (0.0, 1e-3, 10.0, 35.16504, 42.0)]
    cases += [("sa_from_sp", "-", (sp, d), 1) for sp in sps[1:] for d in (0.0, 0.01, -0.0005)]
    cases += [("sp_from_sa", "-", (sp, d), 1) for sp in sps[2:] for d in (0.0, 0.01, -0.0005)]
    cases += [("gibbs_ice", v, (t, p), 1) for v in ICE_ORDERS for t in (-30.0, -10.0, -2.0, 0.0)
              for p in (0.0, 1000.0, 5000.0, 10000.0)]
    cases += [("rho_ice", "-", (t, p), 1) for t in (-30.0, -10.0, -2.0, 0.0)
              for p in (0.0, 1000.0, 5000.0, 10000.0)]
    for name in CT_PROPS:
        rows = [s for s in SMALL_STATES if name != "beta" or s[0] > 0]
        if name == "sigma0":
            rows = [s for s in SMALL_STATES if s[2] == 0.0]
            cases += [(name, "-", (s[0], s[1]), 4) for s in rows]
        else:
            cases += [(name, "-", s, 8) for s in rows]
    cases += [(name, "-", (sa, p), 2) for name in FREEZING for sa in (0.0, 10.0, 35.16504, 42.0)
              for p in (0.0, 1000.0, 4000.0, 10000.0)]
    for sa, ct, p in SMALL_STATES:
        if sa > 0 and p < 10000.0 and ct in {4.0, 15.0}:
            cases.append(("n_squared", "-", (sa, ct, p, sa + 0.02, ct - 0.1, p + 10.0, 9.81), 4))
    cases.append(("n_squared", "-", (35.0, 2.0, 2000.0, 35.0001, 1.9999, 2000.5, 9.7963), 1))
    return cases


def bad(name: str, base: tuple, index: int, value: float, label: str | None = None) -> tuple:
    """Return an input error case: argument `index` of `base` set to `value`."""
    args = list(base)
    args[index] = value
    argname = FUNCS[name][0][index]
    return (name, "-", tuple(args), "InvalidInput:" + (label or argname))


def generic_error_cases(name: str) -> list[tuple]:
    """Return the NaN, sign and infinity error cases of one function with a fixed base."""
    nan = float("nan")
    argnames = FUNCS[name][0]
    bases = {"pt_from_t": (35.0, 10.0, 1000.0, 0.0), "t_freezing": (35.0, 1000.0),
             "ct_freezing": (35.0, 1000.0), "rho_ice": (-5.0, 1000.0)}
    b = bases.get(name, (35.0, 10.0, 1000.0)[: len(argnames)])
    out = []
    for i, an in enumerate(argnames):
        out.append(bad(name, b, i, nan))
        if an in {"sa", "p", "p_ref"}:
            out.append(bad(name, b, i, -1.0))
        if an in {"t", "pt", "ct"}:
            out.append(bad(name, b, i, float("inf")))
    if name in SA_POSITIVE:
        out.append(bad(name, b, 0, 0.0))
    return out


def error_cases() -> list[tuple]:
    """Return the input error cases (function, variant, args, error)."""
    nan = float("nan")
    out: list[tuple] = []
    for name in FUNCS:
        if name not in {"gibbs", "gibbs_ice", "n_squared"} and name not in SALINITY:
            out += generic_error_cases(name)
    for v in GIBBS_ORDERS:
        out += [("gibbs", v, (nan, 10.0, 1000.0), "InvalidInput:sa"),
                ("gibbs", v, (35.0, nan, 1000.0), "InvalidInput:t"),
                ("gibbs", v, (35.0, 10.0, -1.0), "InvalidInput:p")]
        if order_of(v)[0] > 0:
            out.append(("gibbs", v, (0.0, 10.0, 1000.0), "InvalidInput:sa"))
    out += [("gibbs", v, (35.0, 10.0, 1000.0), "InvalidInput:order") for v in ("1,1,1", "3,0,0")]
    out += [("gibbs_ice", v, (nan, 1000.0), "InvalidInput:t") for v in ICE_ORDERS[:2]]
    out += [("gibbs_ice", v, (-5.0, -1.0), "InvalidInput:p") for v in ICE_ORDERS[:2]]
    out += [("gibbs_ice", v, (-5.0, 1000.0), "InvalidInput:order") for v in ("2,1", "3,0")]
    out += [("sr_from_sp", "-", (nan,), "InvalidInput:sp"),
            ("sr_from_sp", "-", (-1.0,), "InvalidInput:sp"),
            ("sp_from_sr", "-", (nan,), "InvalidInput:sr"),
            ("sp_from_sr", "-", (-1.0,), "InvalidInput:sr"),
            ("sa_from_sp", "-", (nan, 0.0), "InvalidInput:sp"),
            ("sa_from_sp", "-", (35.0, nan), "InvalidInput:delta_sa"),
            ("sa_from_sp", "-", (0.0, -0.01), "NoValue"),
            ("sp_from_sa", "-", (-1.0, 0.0), "InvalidInput:sa"),
            ("sp_from_sa", "-", (35.0, float("inf")), "InvalidInput:delta_sa"),
            ("sp_from_sa", "-", (0.0, 0.01), "NoValue")]
    nb = (35.0, 10.0, 1000.0, 35.02, 9.9, 1010.0, 9.81)
    out += [bad("n_squared", nb, i, nan) for i in range(NARGS)]
    out += [bad("n_squared", nb, 0, 0.0), bad("n_squared", nb, 3, 0.0),
            bad("n_squared", nb, 5, 1000.0), bad("n_squared", nb, 5, 900.0),
            bad("n_squared", nb, 6, 0.0), bad("n_squared", nb, 2, -1.0)]
    return out


def fmt(v: float) -> str:
    """Return the shortest round-trip text of a float."""
    return repr(float(v))


def build(typ: str, workers: int) -> tuple[list[str], dict]:
    """Return the data lines of one fixture file and its statistics."""
    vcases = value_cases()
    tasks = [(n, v, tuple(rounded(x, typ) for x in a), typ == "f64" and i % every == 0)
             for i, (n, v, a, every) in enumerate(vcases)]
    with ProcessPoolExecutor(max_workers=workers) as pool:
        results = list(pool.map(evaluate, tasks, chunksize=4))
    stats = {"rows": 0, "s_rows": 0, "s_worst": mp.mpf(0), "x_rows": 0, "x_dropped": 0,
             "x_worst": 0.0}
    lines = []
    for (name, variant, args, _), (o, scale, s, x) in zip(tasks, results, strict=True):
        k = FUNCS[name][1]
        where = f"{typ} {name} {variant} {args}"
        if not mp.isfinite(o):
            msg = f"no finite oracle value: {where}"
            raise ArithmeticError(msg)
        if s is not None:
            d = abs(s - o) / scale if scale else abs(s - o)
            stats["s_rows"] += 1
            stats["s_worst"] = max(stats["s_worst"], d)
            if d > S_TOL:
                msg = f"routes O and S differ by {mp.nstr(d, 5)} scale: {where}"
                raise ArithmeticError(msg)
        xt = "-"
        if x is not None:
            dx = abs(x - float(o)) / float(scale) if scale else abs(x - float(o))
            if name in COARSE_X:
                if dx > X_DROP:
                    stats["x_dropped"] += 1
                else:
                    xt = fmt(x)
            elif dx > X_EXACT_TOL:
                msg = f"gsw differs from route O by {dx:.3e} scale: {where}"
                raise ArithmeticError(msg)
            else:
                xt = fmt(x)
                stats["x_worst"] = max(stats["x_worst"], dx)
            stats["x_rows"] += xt != "-"
        cols = [fmt(v) for v in args] + ["-"] * (NARGS - len(args))
        lines.append("\t".join([name, variant, *cols, "-", fmt(float(o)), mp.nstr(o, 30),
                                fmt(float(scale)), str(k), xt]))
        stats["rows"] += 1
    for name, variant, args, error in error_cases():
        cols = [fmt(rounded(v, typ)) for v in args] + ["-"] * (NARGS - len(args))
        lines.append("\t".join([name, variant, *cols, error, "-", "-", "-", "-", "-"]))
    return lines, stats


def header(typ: str, n_rows: int, stats: dict, date: str) -> list[str]:
    """Return the header lines of one fixture file."""
    eps = "2^-52" if typ == "f64" else "2^-23"
    versions = (
        f"python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__};"
        f" gsw {gsw.__version__}"
    )
    return [
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; {versions}; date {date}",
        f"# file: {typ} values of every function of the plan; {n_rows} rows",
        (
            f"# eps = {eps}; the inputs of the f32 file are rounded to f32 and the oracle is"
            " computed at the rounded inputs; o is the nearest binary64 value of the oracle;"
            f" route O: mpmath at {DPS} digits"
        ),
        (
            "# columns: function variant a1 .. a7: variant is '-' or the derivative order"
            " ('ns,nt,np' of gibbs, 'nt,np' of gibbs_ice); a1 .. a7 are the numeric arguments in"
            " the order of the signature ('-': none)"
        ),
        (
            "# error: '-' (a value), NoValue (Error::NoValue) or InvalidInput:<name>"
            " (Error::InvalidInput with that name); o: the oracle value; o_dec: 30 digits"
        ),
        (
            "# route O check: |y - o| <= k * eps * scale. scale = |o| + sum over the arguments a"
            " of |a * do/da| + sum over the Gibbs function evaluations of the method of |do/dg|"
            " times the sum of the absolute values of the terms of that evaluation (measured by"
            " perturbations in the oracle)"
        ),
        (
            f"# k: {K_FORWARD} for a function without a root, {K_ROOT} for a function with a"
            " root (pt, CT inverse, freezing)"
        ),
        (
            "# x (route X): the gsw package (float64) at the same inputs; '-': none or dropped;"
            " check |y - x| <= k * eps * scale + |x - o|; exact gsw functions differ from o by"
            f" at most {stats['x_worst']:.2e} scale here (the generator stops above"
            f" {X_EXACT_TOL:.0e}); alpha, beta and n_squared use central differences of the gsw"
            f" density (dropped when farther than {X_DROP:.0e} scale: {stats['x_dropped']} rows)"
        ),
        (
            f"# route S (f64 file only): {stats['s_rows']} rows; largest difference of routes O"
            " and S"
            f" {mp.nstr(stats['s_worst'], 3)} scale (the generator stops above"
            f" {mp.nstr(S_TOL, 3)})"
        ),
    ]


COLUMNS = ["function", "variant", *[f"a{i}" for i in range(1, NARGS + 1)], "error", "o", "o_dec",
           "scale", "k", "x"]


def rust_literal(text: str) -> str:
    """Return a Rust f64 literal of a decimal text with digit groups of 3."""
    sign = "-" if text.startswith("-") else ""
    body = text.lstrip("-")
    mant, _, exp = body.partition("e")
    whole, _, frac = mant.partition(".")
    whole = f"{int(whole):_}"
    frac = "_".join(frac[i:i + 3] for i in range(0, len(frac), 3)) if frac else "0"
    out = f"{sign}{whole}.{frac}"
    return out + (f"e{int(exp)}" if exp else "")


def pair_line(name: str, pair: tuple) -> str:
    """Return the Rust line of a complex constant."""
    re_part, im_part = rust_literal(pair[0]), rust_literal(pair[1])
    return f"pub(crate) const {name}: (f64, f64) = ({re_part}, {im_part});"


def rust_text() -> dict[str, str]:
    """Return the texts of src/generated/coefficients.rs and src/generated/ice.rs."""
    sfac = float(mp.mpf(35) / (40 * mp.mpf(C.SSO)))
    lines = [
        "//! The coefficients of the TEOS-10 Gibbs functions. Generated by",
        "//! `tools/oracle/gen_fixtures.py --write-rust` from `tools/oracle/coefficients.py`;",
        "//! do not edit. The generator checks this file on every run, and",
        "//! `tests/fixtures/MANIFEST` holds its sha256.",
        "",
        "/// `(j, k, g_jk)` of the pure water part: `g_W = sum g_jk y^j z^k`.",
        f"pub(crate) const PURE_WATER: [(u32, u32, f64); {len(C.PURE_WATER)}] = [",
        *[f"    ({j}, {k}, {rust_literal(c)})," for j, k, c in C.PURE_WATER],
        "];",
        "",
        "/// `(i, j, k, g_ijk)` of the saline part: `g_S = sum g_ijk B_i y^j z^k`,",
        "/// `B_1 = x^2 ln x`, `B_i = x^i` for `i >= 2`.",
        f"pub(crate) const SALINE: [(u32, u32, u32, f64); {len(C.SALINE)}] = [",
        *[f"    ({i}, {j}, {k}, {rust_literal(c)})," for i, j, k, c in C.SALINE],
        "];",
        "",
        "/// `1 / Su = 35 / (40 SSO)` per (g/kg): `x^2 = SA / Su`.",
        f"pub(crate) const SFAC: f64 = {rust_literal(repr(sfac))};",
        "",
    ]
    ice = [
        "//! The constants of the Gibbs function of ice Ih. Generated by",
        "//! `tools/oracle/gen_fixtures.py --write-rust` from `tools/oracle/coefficients.py`;",
        "//! do not edit. The generator checks this file on every run, and",
        "//! `tests/fixtures/MANIFEST` holds its sha256. The row ICE-GIBBS declares this module",
        "//! in `src/generated.rs` (the seed does not use it).",
        "",
        "/// `g0k` of the ice Gibbs function, J/kg, `k = 0 .. 4`.",
        "pub(crate) const ICE_G0: [f64; 5] = [",
        *[f"    {rust_literal(c)}," for c in C.ICE_G0],
        "];",
        "/// `s0` of the ice Gibbs function, J/(kg K).",
        f"pub(crate) const ICE_S0: f64 = {rust_literal(C.ICE_S0)};",
        "/// `t1` (real part, imaginary part).",
        pair_line("ICE_T1", C.ICE_T1),
        "/// `r1`, J/kg (real part, imaginary part).",
        pair_line("ICE_R1", C.ICE_R1),
        "/// `t2` (real part, imaginary part).",
        pair_line("ICE_T2", C.ICE_T2),
        "/// `r2k`, J/kg, `k = 0 .. 2` (real part, imaginary part).",
        "pub(crate) const ICE_R2: [(f64, f64); 3] = [",
        *[f"    ({rust_literal(a)}, {rust_literal(b)})," for a, b in C.ICE_R2],
        "];",
        "",
    ]
    return {"coefficients": "\n".join(lines), "ice": "\n".join(ice)}


def sha(path: pathlib.Path) -> str:
    """Return the sha256 of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> None:
    """Write the fixture files and the MANIFEST."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    parser.add_argument("--write-rust", action="store_true")
    parser.add_argument("--workers", type=int, default=min(12, max(1, (os.cpu_count() or 2) - 4)))
    args = parser.parse_args()
    for key, text in rust_text().items():
        if args.write_rust:
            RUST[key].write_text(text, encoding="utf-8")
        elif RUST[key].read_text(encoding="utf-8") != text:
            sys.exit(f"src/generated/{key}.rs differs from tools/oracle/coefficients.py")
    manifest = [
        (
            "# sha256 of each fixture file and of the generator sources; rows = data rows (0 for"
            " a source file). Written by tools/oracle/gen_fixtures.py; checked by"
            " tools/check_fixtures.py."
        ),
    ]
    for typ, fname in (("f64", "values.tsv"), ("f32", "values_f32.tsv")):
        lines, stats = build(typ, args.workers)
        path = FIX / fname
        body = [*header(typ, len(lines), stats, args.date), "\t".join(COLUMNS), *lines]
        path.write_text("\n".join(body) + "\n", encoding="utf-8")
        manifest.append(f"{sha(path)}  {len(lines)}  tests/fixtures/{fname}")
        print(f"{fname}: {len(lines)} rows, {stats}")
    sources = ("tools/oracle/coefficients.py", "tools/oracle/formulas.py",
               "tools/oracle/gen_fixtures.py", "src/generated/coefficients.rs",
               "src/generated/ice.rs")
    manifest += [f"{sha(ROOT / rel)}  0  {rel}" for rel in sources]
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
