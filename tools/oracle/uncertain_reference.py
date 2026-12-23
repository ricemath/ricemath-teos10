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

import importlib.util
import pathlib
from collections.abc import Callable
from typing import TYPE_CHECKING

import mpmath as mp

if TYPE_CHECKING:
    from types import ModuleType

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parent.parent / "tests" / "data" / "uncertain_reference.tsv"
DPS = 50
T0 = mp.mpf("273.15")
P0 = mp.mpf("101325")
PA = mp.mpf(10) ** 4
POINTS = [(-10, 1000), (-30, 0), (-0.5, 9000), (-20, 5000), (-5, 250)]
PREFS = [0, 2000]
Fn = Callable[[mp.mpf, mp.mpf], mp.mpf]
Fn4 = Callable[[int, int, mp.mpf, mp.mpf], mp.mpf]


def load(name: str) -> ModuleType:
    """Load a module of this folder by its path (python3 -I does not add the folder)."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def build(formulas: ModuleType) -> tuple[dict[str, Fn], Fn4]:
    """Return the table of the functions of (t, p)."""

    def g(a: int, b: int, t: mp.mpf, p: mp.mpf) -> mp.mpf:
        return formulas.gibbs_ice(a, b, t, p)

    def rho(t: mp.mpf, p: mp.mpf) -> mp.mpf:
        return 1 / g(0, 1, t, p)

    def enthalpy(t: mp.mpf, p: mp.mpf) -> mp.mpf:
        return g(0, 0, t, p) - (T0 + t) * g(1, 0, t, p)

    def kappa(t: mp.mpf, p: mp.mpf) -> mp.mpf:
        top = g(1, 1, t, p) ** 2 - g(2, 0, t, p) * g(0, 2, t, p)
        return top / (g(0, 1, t, p) * g(2, 0, t, p))

    def sound(t: mp.mpf, p: mp.mpf) -> mp.mpf:
        top = g(1, 1, t, p) ** 2 - g(2, 0, t, p) * g(0, 2, t, p)
        return g(0, 1, t, p) * mp.sqrt(g(2, 0, t, p) / top)

    return {
        "rho_ice": rho,
        "entropy_ice": lambda t, p: -g(1, 0, t, p),
        "enthalpy_ice": enthalpy,
        "internal_energy_ice": lambda t, p: enthalpy(t, p) - (P0 + PA * p) * g(0, 1, t, p),
        "cp_ice": lambda t, p: -(T0 + t) * g(2, 0, t, p),
        "specvol_ice": lambda t, p: g(0, 1, t, p),
        "alpha_wrt_t_ice": lambda t, p: g(1, 1, t, p) / g(0, 1, t, p),
        "kappa_t_ice": lambda t, p: -g(0, 2, t, p) / g(0, 1, t, p),
        "kappa_ice": kappa,
        "sound_speed_ice": sound,
        "adiabatic_lapse_rate_ice": lambda t, p: -g(1, 1, t, p) / g(2, 0, t, p),
        "pressure_coefficient_ice": lambda t, p: -g(1, 1, t, p) / g(0, 2, t, p),
        "helmholtz_energy_ice": lambda t, p: g(0, 0, t, p) - (P0 + PA * p) * g(0, 1, t, p),
        "chem_potential_water_ice": lambda t, p: g(0, 0, t, p),
    }, g


def fmt(x: mp.mpf) -> str:
    """Format a number with 30 digits."""
    return mp.nstr(x, 30)


def main() -> None:
    """Write the reference table."""
    mp.mp.dps = DPS
    formulas = load("formulas")
    table, g = build(formulas)
    rows = []

    def root(t: mp.mpf, p: mp.mpf, pref: mp.mpf) -> mp.mpf:
        target = g(1, 0, t, p)
        return mp.findroot(lambda x: g(1, 0, x, pref) - target, t)

    def derivs(fn: Fn, t: mp.mpf, p: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
        return mp.diff(lambda x: fn(x, p), t), mp.diff(lambda x: fn(t, x), p)

    for name, fn in table.items():
        for t0, p0 in POINTS:
            t, p = mp.mpf(t0), mp.mpf(p0)
            dt, dp = derivs(fn, t, p)
            rows.append((name, t, p, 0, fn(t, p), dt, dp, 0))
    for t0, p0 in POINTS:
        t, p = mp.mpf(t0), mp.mpf(p0)
        dt, dp = derivs(lambda a, b: root(a, b, 0), t, p)
        rows.append(("pt0_from_t_ice", t, p, 0, root(t, p, 0), dt, dp, 0))
        for pr in PREFS:
            pref = mp.mpf(pr)
            dt, dp = derivs(lambda a, b, r=pref: root(a, b, r), t, p)
            dr = mp.diff(lambda x, a=t, b=p: root(a, b, x), pref)
            rows.append(("pt_from_t_ice", t, p, pref, root(t, p, pref), dt, dp, dr))
    with OUT.open("w", encoding="utf-8") as handle:
        handle.write("# generator: tools/oracle/uncertain_reference.py, mpmath at 50 digits\n")
        handle.write("function\tt\tp\tp_ref\tvalue\td_t\td_p\td_p_ref\n")
        for row in rows:
            handle.write("\t".join([row[0], *(fmt(x) for x in row[1:])]) + "\n")


if __name__ == "__main__":
    main()
