"""Generate ice_props2 data: independent 60-digit Gibbs formulas and gsw value oracles."""

import argparse
import importlib.util
import itertools
import pathlib
import platform

import gsw
import mpmath as mp
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("ice_base", HERE / "gen_ice_props.py")
assert SPEC is not None and SPEC.loader is not None
BASE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BASE)
F, fmt = BASE.F, BASE.fmt
NAMES = ("kappa_ice", "sound_speed_ice", "adiabatic_lapse_rate_ice",
         "pressure_coefficient_ice", "helmholtz_energy_ice", "chem_potential_water_ice",
         "pt_from_t_ice", "t_from_pt0_ice")
ROOTS = NAMES[-2:]


def oracle(name: str, a: list) -> mp.mpf:
    """Evaluate the mathematics without the Rust implementation."""
    t, p, pr = a
    gi = F.gibbs_ice
    if name in ROOTS:
        source, dest = (p, pr) if name == ROOTS[0] else (mp.mpf(0), p)
        target = gi(1, 0, t, source, "a")
        return F.newton(lambda x: gi(1, 0, x, dest, "r") - target,
                        lambda x: gi(2, 0, x, dest, "s"), t)

    def d(nt: int, np_: int) -> mp.mpf:
        return gi(nt, np_, t, p, "v")

    return {
        "kappa_ice": lambda: (d(1, 1)**2 - d(2, 0)*d(0, 2)) / (d(0, 1)*d(2, 0)),
        "sound_speed_ice": lambda: d(0, 1)*mp.sqrt(d(2, 0)/(d(1, 1)**2-d(2, 0)*d(0, 2))),
        "adiabatic_lapse_rate_ice": lambda: -d(1, 1)/d(2, 0),
        "pressure_coefficient_ice": lambda: -d(1, 1)/d(0, 2),
        "helmholtz_energy_ice": lambda: d(0, 0)-(101325+10000*p)*d(0, 1),
        "chem_potential_water_ice": lambda: d(0, 0),
    }[name]()


def row(name: str, args: tuple) -> str:
    """Generate the C9 sensitivity scale and reject disagreement with route X."""
    a = list(map(mp.mpf, args))
    F.PERT.clear()
    F.SITES.clear()
    o = oracle(name, a)
    sites, scale, h = sorted(F.SITES), abs(o), mp.mpf("1e-20")
    for i, v in enumerate(a):
        b = list(a)
        b[i] = v * (1 + h)
        scale += abs((oracle(name, b) - o) / h)
    for site in sites:
        F.PERT.clear()
        F.PERT[site] = h
        scale += abs((oracle(name, a) - o) / h)
    F.PERT.clear()
    xname = "Helmholtz_energy_ice" if name == "helmholtz_energy_ice" else name
    x = float(getattr(gsw, xname)(*args[:3 if name == ROOTS[0] else 2]))
    if not mp.isfinite(x) or abs(mp.mpf(x) - o) > mp.mpf("1e-12") * scale:
        msg = f"route X disagrees: {name} {args}"
        raise ArithmeticError(msg)
    return "\t".join([name, *map(fmt, args), "-", fmt(o), fmt(scale),
                      str(32 if name in ROOTS else 16), fmt(x)])


def main() -> None:
    """Write both precisions from definitions, never from typed reference values."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = 60
    for typ, suffix in (("f64", ""), ("f32", "_f32")):
        lines = []
        for name in NAMES:
            for t, p, pr in itertools.product((-40, -30, -20, -10, -2, 0),
                                              (0, 1000, 5000, 10000),
                                              (0, 2000) if name == ROOTS[0] else (0,)):
                lines.append(row(name, tuple(BASE.rounded(v, typ) for v in (t, p, pr))))
            cases = [(float("nan"), 0, 0, "t"), (float("inf"), -1, -1, "t"),
                     (-2, -1, -1, "p"), (-2, float("nan"), 0, "p"),
                     (-2, float("inf"), 0, "p")]
            if name == ROOTS[0]:
                cases += [(-2, 0, v, "p_ref") for v in (-1, float("nan"), float("inf"))]
            lines += ["\t".join([name, *map(fmt, (t, p, pr)), f"InvalidInput:{bad}",
                                "-", "-", "-", "-"]) for t, p, pr, bad in cases]
        header = [
            f"# generator: tools/oracle/gen_ice_props2.py v1; python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; gsw {gsw.__version__}; date {date}",
            f"# {typ}; precision 60 digits; inputs rounded to {typ}; {len(lines)} rows",
            "# C9: scale = |o| + sum |a do/da| + Gibbs term-sum sensitivities (1e-20 perturbations).",
            "# O: |y-o| <= k eps scale; X: |y-x| <= k eps scale + |x-o|; eps = 2^-52 or 2^-23.",
            "# k=16 (roots 32); a1=t (pt0 for t_from_pt0_ice), a2=p, a3=p_ref (else unused 0).",
            "# Errors: InvalidInput:<argument>, checked in argument order.",
            "function\ta1\ta2\ta3\terror\to\tscale\tk\tx",
        ]
        (BASE.OUT / f"ice_props2{suffix}.tsv").write_text("\n".join(header + lines) + "\n")
        print(f"{typ}: {len(lines)} rows")


if __name__ == "__main__":
    main()
