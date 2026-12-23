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

import mpmath as mp

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parent.parent / "tests" / "data" / "uncertain_reference.tsv"
DPS = 50
T0 = mp.mpf("273.15")
P0 = mp.mpf("101325")
PA = mp.mpf(10) ** 4
POINTS = [(-10, 1000), (-30, 0), (-0.5, 9000), (-20, 5000), (-5, 250)]
PREFS = [0, 2000]


def load(name: str):
    """Load a module of this folder by its path (python3 -I does not add the folder)."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def build(formulas):
    """Return the table of the functions of (t, p)."""

    def g(a, b, t, p):
        return formulas.gibbs_ice(a, b, t, p)

    def rho(t, p):
        return 1 / g(0, 1, t, p)

    def enthalpy(t, p):
        return g(0, 0, t, p) - (T0 + t) * g(1, 0, t, p)

    def kappa(t, p):
        return (g(1, 1, t, p) ** 2 - g(2, 0, t, p) * g(0, 2, t, p)) / (g(0, 1, t, p) * g(2, 0, t, p))

    def sound(t, p):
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


def fmt(x) -> str:
    return mp.nstr(x, 30)


def main() -> None:
    mp.mp.dps = DPS
    formulas = load("formulas")
    table, g = build(formulas)
    rows = []
    for name, fn in table.items():
        for t, p in POINTS:
            t, p = mp.mpf(t), mp.mpf(p)
            value = fn(t, p)
            dt = mp.diff(lambda x: fn(x, p), t)
            dp = mp.diff(lambda x: fn(t, x), p)
            rows.append((name, t, p, 0, value, dt, dp, 0))

    def root(t, p, pref):
        target = g(1, 0, t, p)
        return mp.findroot(lambda x: g(1, 0, x, pref) - target, t)

    for t, p in POINTS:
        t, p = mp.mpf(t), mp.mpf(p)
        value = root(t, p, 0)
        dt = mp.diff(lambda x: root(x, p, 0), t)
        dp = mp.diff(lambda x: root(t, x, 0), p)
        rows.append(("pt0_from_t_ice", t, p, 0, value, dt, dp, 0))
        for pref in PREFS:
            pref = mp.mpf(pref)
            value = root(t, p, pref)
            dt = mp.diff(lambda x: root(x, p, pref), t)
            dp = mp.diff(lambda x: root(t, x, pref), p)
            dr = mp.diff(lambda x: root(t, p, x), pref)
            rows.append(("pt_from_t_ice", t, p, pref, value, dt, dp, dr))
    with OUT.open("w", encoding="utf-8") as handle:
        handle.write("# generator: tools/oracle/uncertain_reference.py, mpmath at 50 digits\n")
        handle.write("function\tt\tp\tp_ref\tvalue\td_t\td_p\td_p_ref\n")
        for row in rows:
            handle.write("\t".join([row[0], *(fmt(x) for x in row[1:])]) + "\n")


if __name__ == "__main__":
    main()
