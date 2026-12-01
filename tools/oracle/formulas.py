"""Route O and route S of the oracle: the TEOS-10 relations in mpmath.

The generator sets the precision (mp.mp.dps). No text of this file is in the crate, and no
function here calls the crate. Units are the units of the crate: SA in g/kg, t, pt and CT in
degrees C (ITS-90), p and p_ref sea pressure in dbar; a derivative with respect to p is per Pa.

Route O is the direct form of each relation: the term sums of the Gibbs functions and their
exact derivatives, and the formulas of the stub module docs built on them; a root (pt, CT
inverse, freezing) is found by Newton steps at the working precision. Route S is a second
calculation that does not use the same derivative code: numerical differentiation of the Gibbs
function value (mp.diff), the Horner form of the value, and the secant method of mpmath from
another start for the roots.

PERT holds the perturbation of the generator: a call of a Gibbs function with a site label in
PERT gets the term sum of its call times the factor added. The generator measures the
sensitivity of a result to the rounding of each Gibbs evaluation with it (the scale column).
"""

from __future__ import annotations

import importlib.util
import pathlib
from typing import TYPE_CHECKING

import mpmath as mp

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

HERE = pathlib.Path(__file__).resolve().parent


def load(name: str) -> ModuleType:
    """Load a module of this folder by its path (python3 -I does not add the folder)."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}"
        raise ImportError(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


C = load("coefficients")
mpf = mp.mpf
Num = mp.mpf

PERT: dict[str, mp.mpf] = {}
SITES: set[str] = set()


def const(name: str) -> mp.mpf:
    """Return a constant of coefficients.py at the working precision."""
    return mpf(getattr(C, name))


def sfac() -> mp.mpf:
    """Return 1 / Su: x^2 = SA / Su, Su = 40 SSO / 35 g/kg."""
    return 35 / (40 * const("SSO"))


def falling(j: int, n: int) -> int:
    """Return j (j - 1) ... (j - n + 1), the factor of the n-th derivative of v^j."""
    out = 1
    for m in range(n):
        out *= j - m
    return out


def dpow(v: mp.mpf, j: int, n: int) -> mp.mpf:
    """Return the n-th derivative of v^j."""
    if n > j:
        return mpf(0)
    return falling(j, n) * v ** (j - n)


def dbasis(i: int, xx: mp.mpf, n: int) -> mp.mpf:
    """Return the n-th derivative with respect to X = x^2 of the saline basis term B_i.

    B_1 = x^2 ln x = X ln(X) / 2; B_i = X^(i / 2) for i >= 2.
    """
    if i == 1:
        if n == 0:
            return mpf(0) if xx == 0 else xx * mp.log(xx) / 2
        if n == 1:
            return mp.log(xx) / 2 + mpf(1) / 2
        return 1 / (2 * xx)
    e = mpf(i) / 2
    f = mpf(1)
    for m in range(n):
        f *= e - m
    if f == 0:
        return mpf(0)
    return f * xx ** (e - n)


CACHE: dict[int, dict] = {}


def tables() -> dict:
    """Return the coefficient tables as mpf values at the working precision (cached)."""
    prec = mp.mp.prec
    if prec not in CACHE:
        CACHE[prec] = {
            "w": [(j, k, mpf(c)) for j, k, c in C.PURE_WATER],
            "s": [(i, j, k, mpf(c)) for i, j, k, c in C.SALINE],
            "sfac": sfac(),
        }
    return CACHE[prec]


def powers(v: mp.mpf, n: int, top: int) -> list:
    """Return [d^n/dv^n v^j for j in 0..top]."""
    plain = [mpf(1)]
    for _ in range(top):
        plain.append(plain[-1] * v)
    return [falling(j, n) * plain[j - n] if j >= n else mpf(0) for j in range(top + 1)]


def gibbs_terms(order: tuple, sa: mp.mpf, t: mp.mpf, p: mp.mpf) -> tuple:
    """Return (value, term sum) of the derivative (ns, nt, npr) of the seawater Gibbs function.

    The term sum is the sum of the absolute values of the terms (after the chain factors).
    """
    ns, nt, npr = order
    tab = tables()
    fac = tab["sfac"]
    yp = powers(mpf(t) / 40, nt, 7)
    zp = powers(mpf(p) / 10000, npr, 6)
    xx = mpf(sa) * fac
    basis = [mpf(0)] + [dbasis(i, xx, ns) for i in range(1, 8)]
    chain = fac**ns * (mpf(1) / 40) ** nt * mpf(10) ** (-8 * npr)
    total = mpf(0)
    size = mpf(0)
    if ns == 0:
        for j, k, c in tab["w"]:
            term = c * yp[j] * zp[k]
            total += term
            size += abs(term)
    for i, j, k, c in tab["s"]:
        term = c * basis[i] * yp[j] * zp[k]
        total += term
        size += abs(term)
    return total * chain, size * abs(chain)


def gibbs(order: tuple, sa: mp.mpf, t: mp.mpf, p: mp.mpf, site: str = "") -> mp.mpf:
    """Return the derivative (ns, nt, npr) of the seawater Gibbs function (route O)."""
    value, size = gibbs_terms(order, sa, t, p)
    label = "g{}{}{}@".format(*order) + site
    SITES.add(label)
    return value + PERT.get(label, 0) * size


def gibbs_value_horner(sa: mp.mpf, t: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return the Gibbs function value by a nested (Horner) sum over z, y, x (route S)."""
    y = mpf(t) / 40
    z = mpf(p) / 10000
    x = mp.sqrt(mpf(sa) * sfac())
    total = mpf(0)
    for k in range(6, -1, -1):
        row = mpf(0)
        for j in range(7, -1, -1):
            cell = mpf(0)
            for i in range(7, 1, -1):
                cell = cell * x + sum(
                    (mpf(c) for ii, jj, kk, c in C.SALINE if (ii, jj, kk) == (i, j, k)),
                    mpf(0),
                )
            cell *= x * x
            if x != 0:
                cell += sum(
                    (mpf(c) for ii, jj, kk, c in C.SALINE if (ii, jj, kk) == (1, j, k)),
                    mpf(0),
                ) * (x * x * mp.log(x))
            cell += sum((mpf(c) for jj, kk, c in C.PURE_WATER if (jj, kk) == (j, k)), mpf(0))
            row = row * y + cell
        total = total * z + row
    return total


def gibbs_numeric(order: tuple, sa: mp.mpf, t: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return a derivative of the Gibbs function by numerical differentiation (route S)."""
    if sum(order) == 0:
        return gibbs_value_horner(sa, t, p)

    def value(a: mp.mpf, b: mp.mpf, c: mp.mpf) -> mp.mpf:
        return gibbs_terms((0, 0, 0), a, b, c)[0]

    d = mp.diff(value, (mpf(sa), mpf(t), mpf(p)), order)
    return d / mpf(10000) ** order[2]


# ---- ice Ih ---------------------------------------------------------------------------------


def ice_parts(t: mp.mpf, p: mp.mpf) -> dict:
    """Return the pieces of the ice Gibbs function at (t, p)."""
    tt = const("TT")
    big_t = const("T0") + mpf(t)
    tau = big_t / tt
    pt = const("PT")
    dpi = mpf(p) * 10000 / pt
    return {"tau": tau, "dpi": dpi, "tt": tt, "pt": pt}


def ice_f(tk: mp.mpc, tau: mp.mpf, n: int) -> mp.mpc:
    """Return the n-th derivative with respect to tau of the complex kernel F of IAPWS-06."""
    if n == 0:
        return (
            (tk - tau) * mp.log(tk - tau)
            + (tk + tau) * mp.log(tk + tau)
            - 2 * tk * mp.log(tk)
            - tau**2 / tk
        )
    if n == 1:
        return -mp.log(tk - tau) + mp.log(tk + tau) - 2 * tau / tk
    return 1 / (tk - tau) + 1 / (tk + tau) - 2 / tk


def cpx(pair: tuple) -> mp.mpc:
    """Return a complex constant from a pair of decimal strings."""
    return mp.mpc(mpf(pair[0]), mpf(pair[1]))


def ice_terms(nt: int, npr: int, t: mp.mpf, p: mp.mpf) -> tuple:
    """Return (value, term sum) of the derivative (nt, npr) of the ice Gibbs function.

    nt: derivative order in t (per K), npr: in p (per Pa); nt + npr <= 2.
    """
    q = ice_parts(t, p)
    tau, dpi, tt, pt = q["tau"], q["dpi"], q["tt"], q["pt"]
    g0 = [mpf(c) for c in C.ICE_G0]
    r2c = [cpx(c) for c in C.ICE_R2]
    t1, r1, t2 = cpx(C.ICE_T1), cpx(C.ICE_R1), cpx(C.ICE_T2)
    terms: list = []
    pchain = pt**-npr
    if nt == 0:
        terms += [c * dpow(dpi, k, npr) * pchain for k, c in enumerate(g0)]
    if npr == 0 and nt <= 1:
        terms.append(-const("ICE_S0") * (tt * tau if nt == 0 else mpf(1)))
    r2 = sum((c * dpow(dpi, k, npr) for k, c in enumerate(r2c)), mp.mpc(0)) * pchain
    tchain = tt ** (1 - nt)
    parts = [r2 * ice_f(t2, tau, nt) * tchain]
    if npr == 0:
        parts.append(r1 * ice_f(t1, tau, nt) * tchain)
    total = sum(terms, mpf(0)) + sum((mp.re(v) for v in parts), mpf(0))
    size = sum((abs(v) for v in terms), mpf(0)) + sum((abs(v) for v in parts), mpf(0))
    return total, size


def gibbs_ice(nt: int, npr: int, t: mp.mpf, p: mp.mpf, site: str = "") -> mp.mpf:
    """Return the derivative (nt, npr) of the ice Gibbs function (route O)."""
    value, size = ice_terms(nt, npr, t, p)
    label = f"i{nt}{npr}@{site}"
    SITES.add(label)
    return value + PERT.get(label, 0) * size


def gibbs_ice_numeric(nt: int, npr: int, t: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return a derivative of the ice Gibbs function by numerical differentiation (route S)."""
    if nt + npr == 0:
        return ice_terms(0, 0, t, p)[0]

    def value(a: mp.mpf, b: mp.mpf) -> mp.mpf:
        return ice_terms(0, 0, a, b)[0]

    return mp.diff(value, (mpf(t), mpf(p)), (nt, npr)) / mpf(10000) ** npr


# ---- roots ----------------------------------------------------------------------------------


def newton(f: Callable, df: Callable, x0: mp.mpf) -> mp.mpf:
    """Return the root of f by Newton steps from x0 at the working precision.

    The iteration stops when a step is below 10^(15 - dps) max(1, |x|), or when a step below
    10^(30 - dps) max(1, |x|) is not smaller than half of the step before (the rounding of f
    at the working precision).
    """
    x = mpf(x0)
    tol = mpf(10) ** (-mp.mp.dps + 15)
    near = mpf(10) ** (-mp.mp.dps + 30)
    last = mp.inf
    for _ in range(200):
        dx = f(x) / df(x)
        x -= dx
        unit = max(1, abs(x))
        if abs(dx) <= tol * unit or (abs(dx) <= near * unit and abs(dx) > last / 2):
            return x
        last = abs(dx)
    msg = "newton: no convergence"
    raise ArithmeticError(msg)


def secant(f: Callable, x0: mp.mpf) -> mp.mpf:
    """Return the root of f by the secant method of mpmath from x0 and x0 + 1 (route S)."""
    return mp.findroot(f, (mpf(x0), mpf(x0) + 1), solver="secant", tol=mpf(10) ** (-mp.mp.dps + 8))


# ---- the functions of the crate (route O) ---------------------------------------------------


def g_derivative(order: tuple, sa: mp.mpf, t: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return the function `gibbs` of the crate: order = (ns, nt, np)."""
    return gibbs(order, sa, t, p, "a")


def entropy(sa: mp.mpf, t: mp.mpf, p: mp.mpf, site: str) -> mp.mpf:
    """Return the specific entropy -g_T."""
    return -gibbs((0, 1, 0), sa, t, p, site)


def pt_from_t(sa: mp.mpf, t: mp.mpf, p: mp.mpf, p_ref: mp.mpf) -> mp.mpf:
    """Return the potential temperature: entropy(SA, pt, p_ref) = entropy(SA, t, p)."""
    target = entropy(sa, t, p, "in")
    return newton(
        lambda x: entropy(sa, x, p_ref, "ref") - target,
        lambda x: -gibbs((0, 2, 0), sa, x, p_ref, "dref"),
        t,
    )


def pt0_from_t(sa: mp.mpf, t: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return the potential temperature at the reference pressure 0."""
    return pt_from_t(sa, t, p, mpf(0))


def pt_from_t_s(sa: mp.mpf, t: mp.mpf, p: mp.mpf, p_ref: mp.mpf) -> mp.mpf:
    """Route S of pt_from_t: the secant method on the numerical entropy (mp.diff of the value)."""
    target = -gibbs_numeric((0, 1, 0), sa, t, p)
    return secant(lambda x: -gibbs_numeric((0, 1, 0), sa, x, p_ref) - target, mpf(t) + mpf(1) / 7)


def density_fn(name: str, sa: mp.mpf, t: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return a function of the module `density` (in-situ temperature)."""
    gp = gibbs((0, 0, 1), sa, t, p, "p")
    if name == "beta_const_t":
        return -gibbs((1, 0, 1), sa, t, p, "sp") / gp
    gtt = gibbs((0, 2, 0), sa, t, p, "tt")
    gtp = gibbs((0, 1, 1), sa, t, p, "tp")
    gpp = gibbs((0, 0, 2), sa, t, p, "pp")
    table = {
        "rho_t": lambda: 1 / gp,
        "specvol_t": lambda: gp,
        "alpha_wrt_t": lambda: gtp / gp,
        "kappa_const_t": lambda: -gpp / gp,
        "kappa_t": lambda: (gtp * gtp - gtt * gpp) / (gp * gtt),
        "sound_speed_t": lambda: gp * mp.sqrt(gtt / (gtp * gtp - gtt * gpp)),
    }
    return table[name]()


def density_fn_s(name: str, sa: mp.mpf, t: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Route S of `density`: numerical derivatives and other algebraic forms."""
    gp = gibbs_numeric((0, 0, 1), sa, t, p)
    gtp = gibbs_numeric((0, 1, 1), sa, t, p)
    gtt = gibbs_numeric((0, 2, 0), sa, t, p)
    gpp = gibbs_numeric((0, 0, 2), sa, t, p)
    big_t = const("T0") + t
    rho = 1 / gp
    alpha = gtp / gp
    kappa_t = -gpp / gp
    cp = -big_t * gtt
    kappa_s = kappa_t - big_t * alpha**2 / (rho * cp)
    table = {
        "rho_t": rho,
        "specvol_t": gp,
        "alpha_wrt_t": alpha,
        "kappa_const_t": kappa_t,
        "kappa_t": kappa_s,
        "sound_speed_t": 1 / mp.sqrt(rho * kappa_s),
    }
    if name == "beta_const_t":
        return -gibbs_numeric((1, 0, 1), sa, t, p) / gp
    return table[name]


def energy_fn(name: str, sa: mp.mpf, t: mp.mpf, p: mp.mpf, *, numeric: bool = False) -> mp.mpf:
    """Return a function of the module `energy` (route O, or route S with numeric=True)."""

    def g(ns: int, nt: int, npr: int, site: str) -> mp.mpf:
        if numeric:
            return gibbs_numeric((ns, nt, npr), sa, t, p)
        return gibbs((ns, nt, npr), sa, t, p, site)

    big_t = const("T0") + t
    if name == "entropy_t":
        return -g(0, 1, 0, "t")
    if name == "cp_t":
        return -big_t * g(0, 2, 0, "tt")
    h = g(0, 0, 0, "v") - big_t * g(0, 1, 0, "t")
    if name == "enthalpy_t":
        return h
    if name == "internal_energy_t":
        return h - (const("P0") + p * 10000) * g(0, 0, 1, "p")
    raise KeyError(name)


def pot_enthalpy_from_pt(sa: mp.mpf, pt: mp.mpf, site: str = "h") -> mp.mpf:
    """Return the potential enthalpy h(SA, pt, 0) = g - (T0 + pt) g_T at p = 0."""
    return gibbs((0, 0, 0), sa, pt, 0, site + "v") - (const("T0") + pt) * gibbs((
        0, 1, 0), sa, pt, 0, site + "t"
    )


def ct_from_pt(sa: mp.mpf, pt: mp.mpf, site: str = "h") -> mp.mpf:
    """Return the Conservative Temperature h(SA, pt, 0) / cp0."""
    return pot_enthalpy_from_pt(sa, pt, site) / const("CP0")


def pt_from_ct(sa: mp.mpf, ct: mp.mpf) -> mp.mpf:
    """Return pt with ct_from_pt(SA, pt) = CT (Newton; d CT / d pt = -(T0 + pt) g_TT / cp0)."""
    return newton(
        lambda x: ct_from_pt(sa, x, "r") - ct,
        lambda x: -(const("T0") + x) * gibbs((0, 2, 0), sa, x, 0, "rd") / const("CP0"),
        ct,
    )


def ct_from_t(sa: mp.mpf, t: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return CT from in-situ t: ct_from_pt(SA, pt0_from_t(SA, t, p))."""
    return ct_from_pt(sa, pt0_from_t(sa, t, p))


def t_from_ct(sa: mp.mpf, ct: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return in-situ t from CT: pt_from_t(SA, pt_from_ct(SA, CT), 0, p)."""
    return pt_from_t(sa, pt_from_ct(sa, ct), mpf(0), p)


def conservative_fn(name: str, args: tuple) -> mp.mpf:
    """Return a function of the module `conservative` (route O)."""
    table = {
        "pot_enthalpy_from_pt": pot_enthalpy_from_pt,
        "ct_from_pt": ct_from_pt,
        "pt_from_ct": pt_from_ct,
        "ct_from_t": ct_from_t,
        "t_from_ct": t_from_ct,
    }
    return table[name](*args)


def conservative_fn_s(name: str, args: tuple) -> mp.mpf:
    """Route S of `conservative`: the Horner value, numerical g_T and the secant method."""
    def h_s(sa: mp.mpf, pt: mp.mpf) -> mp.mpf:
        g_t = gibbs_numeric((0, 1, 0), sa, pt, 0)
        return gibbs_value_horner(sa, pt, 0) - (const("T0") + pt) * g_t

    if name == "pot_enthalpy_from_pt":
        return h_s(*args)
    if name == "ct_from_pt":
        return h_s(*args) / const("CP0")
    if name == "pt_from_ct":
        sa, ct = args
        return secant(lambda x: h_s(sa, x) / const("CP0") - ct, ct + mpf(1) / 3)
    if name == "ct_from_t":
        sa, t, p = args
        return h_s(sa, pt_from_t_s(sa, t, p, mpf(0))) / const("CP0")
    if name == "t_from_ct":
        sa, ct, p = args
        pt = secant(lambda x: h_s(sa, x) / const("CP0") - ct, ct + mpf(1) / 3)
        return pt_from_t_s(sa, pt, mpf(0), p)
    raise KeyError(name)


def ups() -> mp.mpf:
    """Return uPS = SSO / 35 (g/kg): SR = uPS SP."""
    return const("SSO") / 35


def salinity_fn(name: str, args: tuple) -> mp.mpf:
    """Return a function of the module `salinity` (route O; route S is the same exact form)."""
    if name == "sr_from_sp":
        return args[0] * ups()
    if name == "sp_from_sr":
        return args[0] / ups()
    if name == "sa_from_sp":
        return args[0] * ups() + args[1]
    if name == "sp_from_sa":
        return (args[0] - args[1]) / ups()
    raise KeyError(name)


def chemical_fn(name: str, sa: mp.mpf, t: mp.mpf, p: mp.mpf, *, numeric: bool = False) -> mp.mpf:
    """Return a function of the module `chemical` in J/g (route O, or route S)."""
    def g(ns: int, site: str) -> mp.mpf:
        if numeric:
            return gibbs_numeric((ns, 0, 0), sa, t, p)
        return gibbs((ns, 0, 0), sa, t, p, site)

    if name == "chem_potential_water_t":
        if sa == 0:
            return g(0, "v") / 1000
        return (g(0, "v") - sa * g(1, "s")) / 1000
    if name == "chem_potential_relative_t":
        return g(1, "s")
    if name == "dilution_coefficient_t":
        return sa * g(2, "ss")
    raise KeyError(name)


def ice_fn(name: str, args: tuple, *, numeric: bool = False) -> mp.mpf:
    """Return a function of the module `ice` (route O, or route S)."""
    if name == "gibbs_ice":
        order, t, p = args
        if numeric:
            return gibbs_ice_numeric(order[0], order[1], t, p)
        return gibbs_ice(order[0], order[1], t, p, "a")
    if name == "rho_ice":
        t, p = args
        if numeric:
            return 1 / gibbs_ice_numeric(0, 1, t, p)
        return 1 / gibbs_ice(0, 1, t, p, "p")
    raise KeyError(name)


def ct_props_fn(name: str, sa: mp.mpf, ct: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return a function of the module `ct_props` (route O): properties from (SA, CT, p)."""
    if name == "sigma0":
        return ct_props_fn("rho", sa, ct, mpf(0)) - 1000
    pt = pt_from_ct(sa, ct)
    t = pt_from_t(sa, pt, mpf(0), p)
    gp = gibbs((0, 0, 1), sa, t, p, "p")
    if name == "rho":
        return 1 / gp
    if name == "specvol":
        return gp
    if name == "sound_speed":
        gtt = gibbs((0, 2, 0), sa, t, p, "tt")
        gtp = gibbs((0, 1, 1), sa, t, p, "tp")
        gpp = gibbs((0, 0, 2), sa, t, p, "pp")
        return gp * mp.sqrt(gtt / (gtp * gtp - gtt * gpp))
    gtt = gibbs((0, 2, 0), sa, t, p, "tt")
    gtp = gibbs((0, 1, 1), sa, t, p, "tp")
    big_pt = const("T0") + pt
    if name == "alpha":
        return -gtp * const("CP0") / (gp * big_pt * gtt)
    if name == "beta":
        gsp = gibbs((1, 0, 1), sa, t, p, "sp")
        gst = gibbs((1, 1, 0), sa, t, p, "st")
        gs0 = gibbs((1, 0, 0), sa, pt, 0, "s0")
        dt_dsa = (gs0 / big_pt - gst) / gtt
        return -(gsp + gtp * dt_dsa) / gp
    raise KeyError(name)


def ct_props_fn_s(name: str, sa: mp.mpf, ct: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Route S of `ct_props`: numerical derivatives of rho(SA, CT, p) with respect to CT, SA."""
    def rho(a: mp.mpf, b: mp.mpf) -> mp.mpf:
        t = pt_from_t_s(a, pt_from_ct_s(a, b), mpf(0), p)
        return 1 / gibbs_numeric((0, 0, 1), a, t, p)

    if name == "rho":
        return rho(sa, ct)
    if name == "specvol":
        return 1 / rho(sa, ct)
    if name == "sigma0":
        t0 = pt_from_ct_s(sa, ct)
        return 1 / gibbs_numeric((0, 0, 1), sa, t0, 0) - 1000
    if name == "alpha":
        return -mp.diff(lambda b: rho(sa, b), ct) / rho(sa, ct)
    if name == "beta":
        return mp.diff(lambda a: rho(a, ct), sa) / rho(sa, ct)
    if name == "sound_speed":
        t = pt_from_t_s(sa, pt_from_ct_s(sa, ct), mpf(0), p)
        return density_fn_s("sound_speed_t", sa, t, p)
    raise KeyError(name)


def pt_from_ct_s(sa: mp.mpf, ct: mp.mpf) -> mp.mpf:
    """Route S of pt_from_ct (secant method on the Horner value and the numerical g_T)."""
    return conservative_fn_s("pt_from_ct", (sa, ct))


def t_freezing(sa: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return the freezing temperature (air-free): g - SA g_SA = g_Ih at (t, p)."""
    def residual(x: mp.mpf) -> mp.mpf:
        mu_w = gibbs((0, 0, 0), sa, x, p, "v")
        if sa != 0:
            mu_w -= sa * gibbs((1, 0, 0), sa, x, p, "s")
        return mu_w - gibbs_ice(0, 0, x, p, "v")

    def slope(x: mp.mpf) -> mp.mpf:
        d = gibbs((0, 1, 0), sa, x, p, "dt")
        if sa != 0:
            d -= sa * gibbs((1, 1, 0), sa, x, p, "dst")
        return d - gibbs_ice(1, 0, x, p, "dt")

    return newton(residual, slope, mpf(0))


def ct_freezing(sa: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return the Conservative Temperature at the freezing temperature."""
    return ct_from_t(sa, t_freezing(sa, p), p)


def t_freezing_s(sa: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Route S of t_freezing: the secant method on numerical chemical potentials."""
    def residual(x: mp.mpf) -> mp.mpf:
        mu_w = gibbs_value_horner(sa, x, p)
        if sa != 0:
            mu_w -= sa * gibbs_numeric((1, 0, 0), sa, x, p)
        return mu_w - ice_terms(0, 0, x, p)[0]

    return secant(residual, mpf(-2))


def freezing_fn(name: str, sa: mp.mpf, p: mp.mpf, *, numeric: bool = False) -> mp.mpf:
    """Return a function of the module `freezing` (route O, or route S)."""
    if name == "t_freezing":
        return t_freezing_s(sa, p) if numeric else t_freezing(sa, p)
    if name == "ct_freezing":
        if numeric:
            return conservative_fn_s("ct_from_t", (sa, t_freezing_s(sa, p), p))
        return ct_freezing(sa, p)
    raise KeyError(name)


def n_squared(args: tuple, *, numeric: bool = False) -> mp.mpf:
    """Return N^2 of two bottles (1 / s^2): g^2 rho (beta dSA - alpha dCT) / dp at the mid point.

    args = (sa1, ct1, p1, sa2, ct2, p2, grav); the mid point is the mean of each pair; dp in Pa.
    """
    sa1, ct1, p1, sa2, ct2, p2, grav = args
    sa, ct, p = (sa1 + sa2) / 2, (ct1 + ct2) / 2, (p1 + p2) / 2
    fn = ct_props_fn_s if numeric else ct_props_fn
    rho = fn("rho", sa, ct, p)
    alpha = fn("alpha", sa, ct, p)
    beta = fn("beta", sa, ct, p)
    return grav**2 * rho * (beta * (sa2 - sa1) - alpha * (ct2 - ct1)) / ((p2 - p1) * 10000)
