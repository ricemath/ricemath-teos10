"""Reference derivatives of the ice functions: tests/data/uncertain_reference.tsv.

Part 2 of the uncertain forms. mpmath at 50 digits. Each property is written here from its
definition in terms of the ice Gibbs function (`formulas.gibbs_ice`, read only: route O) and
differentiated with mpmath numerical differentiation; the Rust derivatives were not read. The
roots (`pt0_from_t_ice`, `pt_from_t_ice`) are found by mpmath `findroot` and differentiated
through the whole solve, so they check the implicit derivative of the crate.
Columns: function, t, p, p_ref, value, d_t, d_p, d_p_ref (the derivative per dbar for p).
Run: python3 -I tools/oracle/uncertain_reference.py
"""

from __future__ import annotations

import importlib
import pathlib
import sys
from collections.abc import Callable
from typing import TYPE_CHECKING, Any

import mpmath as mp

if TYPE_CHECKING:
    from types import ModuleType

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parent.parent / "tests" / "data" / "uncertain_reference.tsv"
DPS = 50
Num = Any  # an mpmath number (mp.mpf is a factory, not a type)
MPF = mp.mpf
T0 = MPF("273.15")
P0 = MPF("101325")
PA = MPF(10) ** 4
POINTS = [(-10, 1000), (-30, 0), (-0.5, 9000), (-20, 5000), (-5, 250)]
PREFS = [0, 2000]
Fn = Callable[[Num, Num], Num]
Fn4 = Callable[[int, int, Num, Num], Num]


def formulas_module() -> ModuleType:
    """Return the oracle formulas module (python3 -I does not add this folder)."""
    sys.path.insert(0, str(HERE))
    return importlib.import_module("formulas")


def build(formulas: ModuleType) -> tuple[dict[str, Fn], Fn4]:
    """Return the table of the functions of (t, p)."""

    def g(a: int, b: int, t: Num, p: Num) -> Num:
        return formulas.gibbs_ice(a, b, t, p)

    def rho(t: Num, p: Num) -> Num:
        return 1 / g(0, 1, t, p)

    def enthalpy(t: Num, p: Num) -> Num:
        return g(0, 0, t, p) - (T0 + t) * g(1, 0, t, p)

    def kappa(t: Num, p: Num) -> Num:
        top = g(1, 1, t, p) ** 2 - g(2, 0, t, p) * g(0, 2, t, p)
        return top / (g(0, 1, t, p) * g(2, 0, t, p))

    def sound(t: Num, p: Num) -> Num:
        top = g(1, 1, t, p) ** 2 - g(2, 0, t, p) * g(0, 2, t, p)
        return g(0, 1, t, p) * mp.sqrt(g(2, 0, t, p) / top)

    return {
        "rho_ice": rho,
        "entropy_ice": lambda t, p: -g(1, 0, t, p),
        "enthalpy_ice": enthalpy,
        "internal_energy_ice": lambda t, p: (
            enthalpy(t, p) - (P0 + PA * p) * g(0, 1, t, p)
        ),
        "cp_ice": lambda t, p: -(T0 + t) * g(2, 0, t, p),
        "specvol_ice": lambda t, p: g(0, 1, t, p),
        "alpha_wrt_t_ice": lambda t, p: g(1, 1, t, p) / g(0, 1, t, p),
        "kappa_t_ice": lambda t, p: -g(0, 2, t, p) / g(0, 1, t, p),
        "kappa_ice": kappa,
        "sound_speed_ice": sound,
        "adiabatic_lapse_rate_ice": lambda t, p: -g(1, 1, t, p) / g(2, 0, t, p),
        "pressure_coefficient_ice": lambda t, p: -g(1, 1, t, p) / g(0, 2, t, p),
        "helmholtz_energy_ice": lambda t, p: (
            g(0, 0, t, p) - (P0 + PA * p) * g(0, 1, t, p)
        ),
        "chem_potential_water_ice": lambda t, p: g(0, 0, t, p),
        "gibbs_ice_0_0": lambda t, p: g(0, 0, t, p),
        "gibbs_ice_1_0": lambda t, p: g(1, 0, t, p),
        "gibbs_ice_0_1": lambda t, p: g(0, 1, t, p),
        "gibbs_ice_2_0": lambda t, p: g(2, 0, t, p),
        "gibbs_ice_1_1": lambda t, p: g(1, 1, t, p),
        "gibbs_ice_0_2": lambda t, p: g(0, 2, t, p),
    }, g


def fmt(x: Num) -> str:
    """Format a number with 30 digits."""
    return str(mp.nstr(x, 30))


def main() -> None:
    """Write the reference table."""
    mp.mp.dps = DPS
    formulas = formulas_module()
    table, g = build(formulas)
    rows = []

    def root(t: Num, p: Num, pref: Num) -> Num:
        target = g(1, 0, t, p)
        return mp.findroot(lambda x: g(1, 0, x, pref) - target, t)

    def derivs(fn: Fn, t: Num, p: Num) -> tuple[Num, Num]:
        return mp.diff(lambda x: fn(x, p), t), mp.diff(lambda x: fn(t, x), p)

    for name, fn in table.items():
        for t0, p0 in POINTS:
            t, p = MPF(t0), MPF(p0)
            dt, dp = derivs(fn, t, p)
            rows.append((name, t, p, 0, fn(t, p), dt, dp, 0))
    for t0, p0 in POINTS:
        t, p = MPF(t0), MPF(p0)
        dt, dp = derivs(lambda a, b: root(a, b, 0), t, p)
        rows.append(("pt0_from_t_ice", t, p, 0, root(t, p, 0), dt, dp, 0))
        for pr in PREFS:
            pref = MPF(pr)
            dt, dp = derivs(lambda a, b, r=pref: root(a, b, r), t, p)
            dr = mp.diff(lambda x, a=t, b=p: root(a, b, x), pref)
            rows.append(("pt_from_t_ice", t, p, pref, root(t, p, pref), dt, dp, dr))
    with OUT.open("w", encoding="utf-8") as handle:
        handle.write(
            "# generator: tools/oracle/uncertain_reference.py, mpmath at 50 digits\n"
        )
        handle.write("function\tt\tp\tp_ref\tvalue\td_t\td_p\td_p_ref\n")
        for row in rows:
            handle.write("\t".join([row[0], *(fmt(x) for x in row[1:])]) + "\n")
        # Seawater rows of the in-situ temperature functions: the name starts with "sw:" and
        # the columns are function, sa, t, p, value, d_sa, d_t, d_p (the derivative per dbar).
        for name, sa, t, p, value, grad in seawater_rows(formulas):
            cells = [f"sw:{name}", *(fmt(x) for x in (sa, t, p, value, *grad))]
            handle.write("\t".join(cells) + "\n")


SW_POINTS = [(35, 10, 1000), (10, -1, 0), (38, 25, 5000), (5, 2, 200), (20, 15, 3000)]
SW_NAMES = {
    "density": [
        "rho_t",
        "specvol_t",
        "alpha_wrt_t",
        "beta_const_t",
        "kappa_t",
        "kappa_const_t",
        "sound_speed_t",
    ],
    "energy": ["entropy_t", "enthalpy_t", "internal_energy_t", "cp_t"],
    "chemical": [
        "chem_potential_water_t",
        "chem_potential_relative_t",
        "dilution_coefficient_t",
    ],
}


def seawater_rows(
    formulas: ModuleType,
) -> list[tuple[str, Num, Num, Num, Num, list[Num]]]:
    """Return (name, sa, t, p, value, [d_sa, d_t, d_p]) for the 14 functions of (sa, t, p)."""
    rows = []
    for group, names in SW_NAMES.items():
        fn = getattr(formulas, f"{group}_fn")
        for name in names:

            def f(
                sa: Num, t: Num, p: Num, n: str = name, fun: Callable[..., Num] = fn
            ) -> Num:
                return fun(n, sa, t, p)

            for sa0, t0, p0 in SW_POINTS:
                sa, t, p = MPF(sa0), MPF(t0), MPF(p0)
                grad = [
                    mp.diff(lambda x, t=t, p=p, f=f: f(x, t, p), sa),
                    mp.diff(lambda x, sa=sa, p=p, f=f: f(sa, x, p), t),
                    mp.diff(lambda x, sa=sa, t=t, f=f: f(sa, t, x), p),
                ]
                rows.append((name, sa, t, p, f(sa, t, p), grad))
    return rows


if __name__ == "__main__":
    main()
