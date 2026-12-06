"""Fresh oracle points for SVERIF-2: inputs that are not in tests/fixtures/.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH] > tests/sverif/generated/fresh_points.tsv

The values come from the oracle of tools/oracle (route O, mpmath), never typed by hand.
With --upstream-src PATH the gsw package under PATH gives the column x (route X); without
it x is `-`. Every input is exactly representable in f32, so the f64 and the f32 test use the
same number. A point whose input row equals a fixture row (after rounding to f32 or f64) is
dropped.
"""

from __future__ import annotations

import argparse
import datetime
import importlib.util
import pathlib
import random
import struct
import sys

import mpmath as mp

HERE = pathlib.Path(__file__).resolve().parent
ORACLE = HERE.parent / "oracle"
FIXTURES = HERE.parent.parent / "tests" / "fixtures"
mp.mp.dps = 60


def load(name: str):
    """Load a module of tools/oracle by path (python3 -I does not add the folder)."""
    spec = importlib.util.spec_from_file_location(name, ORACLE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F = load("formulas")


def f32(x: float) -> float:
    """Round to the nearest f32 and return it as a float."""
    return struct.unpack("f", struct.pack("f", x))[0]


def fixture_keys() -> set:
    """The (function, variant, args rounded to f32 and f64) rows of both fixture files."""
    keys = set()
    for name in ("values.tsv", "values_f32.tsv"):
        lines = [x for x in (FIXTURES / name).read_text().splitlines() if not x.startswith("#")]
        for line in lines[1:]:
            f = line.split("\t")
            args = tuple(float(v) for v in f[2:9] if v != "-")
            keys.add((f[0], f[1], args))
            keys.add((f[0], f[1], tuple(f32(v) for v in args)))
    return keys


# range ends of the specs (range_note): SA 0 to 42 g/kg, p 0 to 1e4 dbar, t -5 to 40 C
LOW_SA, HIGH_SA = 0.02, 41.97
LOW_P, HIGH_P = 0.5, 9999.0
KINDS = {  # kind: list of (name, low, high) per argument, edges at the ends
    "sapt": [("sa", 0.5, 42.0), ("t", -2.0, 40.0), ("p", 0.0, 10000.0)],
}
ROOT = {"pt_from_t", "pt0_from_t", "pt_from_ct", "ct_from_t", "t_from_ct", "rho", "specvol",
        "alpha", "beta", "sound_speed", "sigma0", "t_freezing", "ct_freezing", "n_squared"}
TEMP = {"pt_from_t", "pt0_from_t", "pt_from_ct", "ct_from_t", "ct_from_pt", "t_from_ct",
        "t_freezing", "ct_freezing"}


def draw(rng: random.Random, spec: list, count: int) -> list:
    """Return `count` argument tuples: main range, then both range ends, then a jitter."""
    rows = []
    for i in range(count):
        row = []
        for _, lo, hi in spec:
            if i == count - 2:
                v = lo + (hi - lo) * 0.001 * rng.random()
            elif i == count - 1:
                v = hi - (hi - lo) * 0.001 * rng.random()
            else:
                v = lo + (hi - lo) * rng.random()
            row.append(f32(v))
        rows.append(tuple(row))
    return rows


def oracle(fn: str, variant: str, a: tuple) -> mp.mpf:
    """The route O value of one function."""
    m = [mp.mpf(v) for v in a]
    if fn == "gibbs":
        return F.gibbs(tuple(int(c) for c in variant.split(",")), *m)
    if fn == "gibbs_ice":
        nt, npr = (int(c) for c in variant.split(","))
        return F.ice_fn("gibbs_ice", ((nt, npr), *m))
    if fn == "rho_ice":
        return F.ice_fn("rho_ice", tuple(m))
    if fn in ("rho_t", "specvol_t", "alpha_wrt_t", "beta_const_t", "kappa_t", "kappa_const_t",
              "sound_speed_t"):
        return F.density_fn(fn, *m)
    if fn in ("entropy_t", "enthalpy_t", "internal_energy_t", "cp_t"):
        return F.energy_fn(fn, *m)
    if fn in ("chem_potential_water_t", "chem_potential_relative_t", "dilution_coefficient_t"):
        return F.chemical_fn(fn, *m)
    if fn == "pt_from_t":
        return F.pt_from_t(*m)
    if fn == "pt0_from_t":
        return F.pt0_from_t(*m)
    if fn in ("pot_enthalpy_from_pt", "ct_from_pt", "pt_from_ct", "ct_from_t", "t_from_ct"):
        return F.conservative_fn(fn, tuple(m))
    if fn in ("rho", "specvol", "alpha", "beta", "sound_speed"):
        return F.ct_props_fn(fn, *m)
    if fn == "sigma0":
        return F.ct_props_fn("sigma0", m[0], m[1], mp.mpf(0))
    if fn in ("sr_from_sp", "sp_from_sr", "sa_from_sp", "sp_from_sa"):
        return F.salinity_fn(fn, tuple(m))
    if fn in ("t_freezing", "ct_freezing"):
        return F.freezing_fn(fn, *m)
    if fn == "n_squared":
        return F.n_squared(tuple(m))
    raise KeyError(fn)


def upstream(gsw, fn: str, variant: str, a: tuple) -> str:
    """The gsw value (route X) where gsw has the same function, else `-`."""
    names = {"rho_t": "rho_t_exact", "specvol_t": "specvol_t_exact", "alpha_wrt_t": "alpha_wrt_t_exact",
             "beta_const_t": "beta_const_t_exact", "kappa_t": "kappa_t_exact",
             "sound_speed_t": "sound_speed_t_exact", "cp_t": "cp_t_exact", "entropy_t": "entropy_t_exact",
             "enthalpy_t": "enthalpy_t_exact", "pt_from_t": "pt_from_t", "pt0_from_t": "pt0_from_t",
             "ct_from_t": "CT_from_t", "t_from_ct": "t_from_CT", "rho": "rho", "alpha": "alpha",
             "beta": "beta", "sound_speed": "sound_speed", "sigma0": "sigma0",
             "t_freezing": "t_freezing", "ct_freezing": "CT_freezing", "rho_ice": "rho_ice"}
    try:
        if fn == "gibbs":
            return repr(float(gsw.gibbs(*(int(c) for c in variant.split(",")), *a)))
        if fn == "gibbs_ice":
            return repr(float(gsw.gibbs_ice(*(int(c) for c in variant.split(",")), *a)))
        if fn in names:
            extra = (0.0,) if fn in ("t_freezing", "ct_freezing") else ()
            return repr(float(getattr(gsw, names[fn])(*a, *extra)))
    except (AttributeError, TypeError, ValueError):
        pass
    return "-"


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    opt = ap.parse_args()
    gsw, gsw_version = None, "none"
    if opt.upstream_src:
        sys.path.insert(0, opt.upstream_src)
        import gsw as gsw  # noqa: PLC0415

        gsw_version = getattr(gsw, "__version__", "unknown")
    rng = random.Random(20261206)
    s3 = [("sa", 0.5, 42.0), ("t", -2.0, 40.0), ("p", 0.0, 10000.0)]
    c3 = [("sa", 0.5, 42.0), ("ct", -2.0, 40.0), ("p", 0.0, 10000.0)]
    plan = []  # (function, variant, spec, count)
    for o in ("0,0,0", "1,0,0", "0,1,0", "0,0,1", "2,0,0", "1,1,0", "1,0,1", "0,2,0", "0,1,1", "0,0,2"):
        plan.append(("gibbs", o, s3, 3))
    for fn in ("rho_t", "specvol_t", "alpha_wrt_t", "beta_const_t", "kappa_t", "kappa_const_t",
               "sound_speed_t", "entropy_t", "enthalpy_t", "internal_energy_t", "cp_t",
               "chem_potential_water_t", "chem_potential_relative_t", "dilution_coefficient_t",
               "pt0_from_t", "ct_from_t"):
        plan.append((fn, "-", s3, 5))
    plan.append(("pt_from_t", "-", s3 + [("p_ref", 0.0, 10000.0)], 5))
    for fn in ("rho", "specvol", "alpha", "beta", "sound_speed", "t_from_ct"):
        plan.append((fn, "-", c3, 5))
    for fn in ("sigma0", "pt_from_ct", "ct_from_pt", "pot_enthalpy_from_pt"):
        plan.append((fn, "-", c3[:2], 5))
    plan += [("sr_from_sp", "-", [("sp", 0.01, 42.0)], 5), ("sp_from_sr", "-", [("sr", 0.01, 42.0)], 5),
             ("sa_from_sp", "-", [("sp", 0.01, 42.0), ("d", 0.0, 0.02)], 5),
             ("sp_from_sa", "-", [("sa", 0.5, 42.0), ("d", 0.0, 0.02)], 5),
             ("t_freezing", "-", [("sa", 0.5, 42.0), ("p", 0.0, 10000.0)], 5),
             ("ct_freezing", "-", [("sa", 0.5, 42.0), ("p", 0.0, 10000.0)], 5),
             ("rho_ice", "-", [("t", -30.0, -0.01), ("p", 0.0, 10000.0)], 5)]
    for o in ("0,0", "1,0", "0,1", "2,0", "1,1", "0,2"):
        plan.append(("gibbs_ice", o, [("t", -30.0, -0.01), ("p", 0.0, 10000.0)], 4))
    plan.append(("n_squared", "-", c3 + [("sa2", 0.5, 42.0), ("ct2", -2.0, 40.0)], 5))
    keys = fixture_keys()
    print(f"# generator: tools/sverif/fresh_points.py {datetime.date.today().isoformat()} "
          f"mpmath {mp.__version__} upstream {gsw_version}")
    print("function\tvariant\ta1\ta2\ta3\ta4\ta5\ta6\ta7\to\tscale\tk\tx")
    out: list = []
    for fn, variant, spec, count in plan:
        for a in draw(rng, spec, count):
            if fn == "n_squared":  # (sa1, ct1, p1, sa2, ct2) then p2 above p1 and gravity
                a = (*a[:3], a[3], a[4], f32(a[2] + 500.0), 9.81)
            if fn == "pt_from_t" and a[3] > 5000:
                a = (*a[:3], a[2])  # regime: p_ref equal to p
            if (fn, variant, a) in keys:
                continue
            o = oracle(fn, variant, a)
            x = upstream(gsw, fn, variant, a) if gsw else "-"
            out.append([fn, variant, a, o, x])
    # scale: the largest |o| of the function and variant (the terms of a sum are of that size,
    # so a result near zero is not held to a relative bound); sigma0 adds rho (1000 kg/m3)
    top: dict = {}
    for fn, variant, _, o, _ in out:
        top[fn, variant] = max(top.get((fn, variant), 1e-30), abs(float(o)))
    for fn, variant, a, o, x in out:
        scale = max(top[fn, variant], 1.0 if fn in TEMP else 0.0) + (1000.0 if fn == "sigma0" else 0.0)
        cols = [repr(v) for v in a] + ["-"] * (7 - len(a))
        k = 32 if fn in ROOT else 16
        print("\t".join([fn, variant, *cols, mp.nstr(o, 17), repr(scale), str(k), x]))


if __name__ == "__main__":
    main()
