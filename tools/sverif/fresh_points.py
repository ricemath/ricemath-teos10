"""Fresh oracle points for SVERIF-2: inputs that are not in tests/fixtures/.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]
Redirect stdout to tests/sverif/generated/fresh_points.tsv.

The values come from the oracle of tools/oracle (route O, mpmath), never typed by hand.
The unmodified gsw package supplies route X; --upstream-src selects its import path.
Unsupported exact comparisons are explicitly SKIPPED. Every input is exactly representable
in f32, so the f64 and the f32 test use the
same number. A point whose input row equals a fixture row (after rounding to f32 or f64) is
dropped.
"""

from __future__ import annotations

import argparse
import datetime as dt
import importlib.util
import pathlib
import secrets
import struct
import sys
from typing import TYPE_CHECKING, Any

import mpmath as mp

if TYPE_CHECKING:
    from types import ModuleType

HERE = pathlib.Path(__file__).resolve().parent
ORACLE = HERE.parent / "oracle"
FIXTURES = HERE.parent.parent / "tests" / "fixtures"
mp.mp.dps = 60
# mpmath creates its numeric classes dynamically; they are not static type aliases.
Num = Any


def load(name: str) -> ModuleType:
    """Load a module of tools/oracle by path (python3 -I does not add the folder)."""
    spec = importlib.util.spec_from_file_location(name, ORACLE / f"{name}.py")
    if spec is None or spec.loader is None:
        raise ImportError(name)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F = load("formulas")


def f32(x: float) -> float:
    """Round to the nearest f32 and return it as a float."""
    return struct.unpack("f", struct.pack("f", x))[0]


def fixture_keys() -> set:
    """Collect function, variant and rounded argument keys from both fixture files."""
    keys = set()
    for name in ("values.tsv", "values_f32.tsv"):
        lines = [
            x
            for x in (FIXTURES / name).read_text().splitlines()
            if not x.startswith("#")
        ]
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
ROOT = {
    "pt_from_t",
    "pt0_from_t",
    "pt_from_ct",
    "ct_from_t",
    "t_from_ct",
    "rho",
    "specvol",
    "alpha",
    "beta",
    "sound_speed",
    "sigma0",
    "t_freezing",
    "ct_freezing",
    "n_squared",
}
TEMP = {
    "pt_from_t",
    "pt0_from_t",
    "pt_from_ct",
    "ct_from_t",
    "ct_from_pt",
    "t_from_ct",
    "t_freezing",
    "ct_freezing",
}


def draw(rng: secrets.SystemRandom, spec: list, count: int) -> list:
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


def oracle(fn: str, variant: str, a: tuple) -> Num:
    """Evaluate the route O value of one function."""
    m = [mp.mpf(v) for v in a]
    if fn == "gibbs":
        return F.gibbs(tuple(int(c) for c in variant.split(",")), *m)
    if fn == "gibbs_ice":
        nt, npr = (int(c) for c in variant.split(","))
        return F.ice_fn("gibbs_ice", ((nt, npr), *m))
    if fn == "rho_ice":
        return F.ice_fn("rho_ice", tuple(m))
    families = {
        F.density_fn: (
            "rho_t",
            "specvol_t",
            "alpha_wrt_t",
            "beta_const_t",
            "kappa_t",
            "kappa_const_t",
            "sound_speed_t",
        ),
        F.energy_fn: ("entropy_t", "enthalpy_t", "internal_energy_t", "cp_t"),
        F.chemical_fn: (
            "chem_potential_water_t",
            "chem_potential_relative_t",
            "dilution_coefficient_t",
        ),
        F.ct_props_fn: ("rho", "specvol", "alpha", "beta", "sound_speed"),
        F.freezing_fn: ("t_freezing", "ct_freezing"),
    }
    for evaluate, names in families.items():
        if fn in names:
            return evaluate(fn, *m)
    direct = {"pt_from_t": F.pt_from_t, "pt0_from_t": F.pt0_from_t}
    if fn in direct:
        return direct[fn](*m)
    return oracle_tuple(fn, m)


def oracle_tuple(fn: str, m: list) -> Num:
    """Evaluate oracle functions taking tuple arguments and the sigma0 special case."""
    if fn in (
        "pot_enthalpy_from_pt",
        "ct_from_pt",
        "pt_from_ct",
        "ct_from_t",
        "t_from_ct",
    ):
        return F.conservative_fn(fn, tuple(m))
    if fn == "sigma0":
        return F.ct_props_fn("sigma0", m[0], m[1], mp.mpf(0))
    if fn in ("sr_from_sp", "sp_from_sr", "sa_from_sp", "sp_from_sa"):
        return F.salinity_fn(fn, tuple(m))
    if fn == "n_squared":
        return F.n_squared(tuple(m))
    raise KeyError(fn)


def point_plan() -> list:
    """Build the function, variant, argument ranges and point counts."""
    s3 = [("sa", 0.5, 42.0), ("t", -2.0, 40.0), ("p", 0.0, 10000.0)]
    c3 = [("sa", 0.5, 42.0), ("ct", -2.0, 40.0), ("p", 0.0, 10000.0)]
    plan = [
        ("gibbs", o, s3, 3)
        for o in (
            "0,0,0",
            "1,0,0",
            "0,1,0",
            "0,0,1",
            "2,0,0",
            "1,1,0",
            "1,0,1",
            "0,2,0",
            "0,1,1",
            "0,0,2",
        )
    ]
    plan.extend(
        (fn, "-", s3, 5)
        for fn in (
            "rho_t",
            "specvol_t",
            "alpha_wrt_t",
            "beta_const_t",
            "kappa_t",
            "kappa_const_t",
            "sound_speed_t",
            "entropy_t",
            "enthalpy_t",
            "internal_energy_t",
            "cp_t",
            "chem_potential_water_t",
            "chem_potential_relative_t",
            "dilution_coefficient_t",
            "pt0_from_t",
            "ct_from_t",
        )
    )
    plan.append(("pt_from_t", "-", [*s3, ("p_ref", 0.0, 10000.0)], 5))
    plan.extend(
        (fn, "-", c3, 5)
        for fn in ("rho", "specvol", "alpha", "beta", "sound_speed", "t_from_ct")
    )
    plan.extend(
        (fn, "-", c3[:2], 5)
        for fn in ("sigma0", "pt_from_ct", "ct_from_pt", "pot_enthalpy_from_pt")
    )
    plan += [
        ("sr_from_sp", "-", [("sp", 0.01, 42.0)], 5),
        ("sp_from_sr", "-", [("sr", 0.01, 42.0)], 5),
        ("sa_from_sp", "-", [("sp", 0.01, 42.0), ("d", 0.0, 0.02)], 5),
        ("sp_from_sa", "-", [("sa", 0.5, 42.0), ("d", 0.0, 0.02)], 5),
        ("t_freezing", "-", [("sa", 0.5, 42.0), ("p", 0.0, 10000.0)], 5),
        ("ct_freezing", "-", [("sa", 0.5, 42.0), ("p", 0.0, 10000.0)], 5),
        ("rho_ice", "-", [("t", -30.0, -0.01), ("p", 0.0, 10000.0)], 5),
    ]
    for o in ("0,0", "1,0", "0,1", "2,0", "1,1", "0,2"):
        plan.append(("gibbs_ice", o, [("t", -30.0, -0.01), ("p", 0.0, 10000.0)], 4))
    plan.append(("n_squared", "-", [*c3, ("sa2", 0.5, 42.0), ("ct2", -2.0, 40.0)], 5))
    return plan


def entropy_arguments(
    module: ModuleType, name: str, sa: float, t: float, p: float
) -> tuple:
    """Adapt fresh states to the existing oracle domain."""
    a, variants = (sa, t, p), ("-",)
    a = (sa, t)
    if name in module.FORWARD:
        a = (sa, f32(module.FORWARD[name](mp.mpf(sa), mp.mpf(t))))
    return a, variants


def ct_property_arguments(
    module: ModuleType, name: str, sa: float, t: float, p: float
) -> tuple:
    """Adapt fresh states to the existing oracle domain."""
    a, variants = (sa, t, p), ("-",)
    if name in module.SIGMAS:
        a = (sa, t)
    return a, variants


def ct_inverse_arguments(
    module: ModuleType, name: str, sa: float, t: float, p: float
) -> tuple:
    """Adapt fresh states to the existing oracle domain."""
    a, variants = (sa, t, p), ("-",)
    if name == "ct_maxdensity":
        a = (f32(sa / 10), p)
    elif name == "sa_from_rho":
        a = (f32(module.F.ct_props_fn("rho", *map(mp.mpf, a))), t, p)
    return a, variants


def ice_arguments(
    _module: ModuleType, _name: str, sa: float, t: float, p: float
) -> tuple:
    """Adapt fresh states to the existing oracle domain."""
    a, variants = (sa, t, p), ("-",)
    a = (f32(-10 - t), p)
    a = (*a, f32(p / 2))
    return a, variants


def freezing_arguments(
    module: ModuleType, name: str, sa: float, t: float, p: float
) -> tuple:
    """Adapt fresh states to the existing oracle domain."""
    a, variants = (sa, t, p), ("-",)
    a = (sa, p)
    if name == "sa_freezing_from_t":
        a = (f32(module.F.t_freezing(*map(mp.mpf, a))), p)
    elif name in ("sa_freezing_from_ct", "pressure_freezing_ct"):
        ct = f32(module.F.ct_freezing(*map(mp.mpf, a)))
        a = (ct, p) if name == "sa_freezing_from_ct" else (sa, ct)
    elif name == "ct_freezing_first_derivatives":
        variants = ("0", "1")
    return a, variants


def melting_arguments(
    _module: ModuleType, name: str, sa: float, t: float, p: float
) -> tuple:
    """Adapt fresh states to the existing oracle domain."""
    a, variants = (sa, t, p), ("-",)
    a = (sa, t, p, -15.0)
    if name == "melting_ice_equilibrium_sa_ct_ratio":
        a = (sa, p)
    elif name == "melting_ice_into_seawater":
        a = (sa, t, p, f32(0.01), -15.0)
        variants = ("sa", "ct")
    return a, variants


def turner_arguments(
    _module: ModuleType, name: str, sa: float, t: float, p: float
) -> tuple:
    """Adapt fresh states to the existing oracle domain."""
    a, variants = (sa, t, p), ("-",)
    a = (sa, t, p, f32(sa + 0.125), f32(t - 0.25), f32(p + 125))
    if name == "grav":
        a = (f32(sa), f32(-p))
    return a, variants


def ct_derivative_arguments(
    module: ModuleType, name: str, sa: float, t: float, p: float
) -> tuple:
    """Adapt fresh states to the existing oracle domain."""
    a, variants = (sa, t, p), ("-",)
    if name == "ct_from_enthalpy":
        a = (
            sa,
            f32(
                module.F.energy_fn(
                    "enthalpy_t",
                    mp.mpf(sa),
                    module.F.t_from_ct(mp.mpf(sa), mp.mpf(t), mp.mpf(p)),
                    mp.mpf(p),
                )
            ),
            p,
        )
    else:
        variants = tuple(
            str(i) for i in range(3 if name == "ct_first_derivatives_wrt_t" else 2)
        )
        if name != "ct_first_derivatives_wrt_t":
            a = (sa, t)
    return a, variants


def extra_points() -> list:
    """Draw fresh extra-module inputs, evaluating forward oracles for inverse inputs."""
    modules = {
        name: load("gen_" + name)
        for name in (
            "entropy_conv",
            "ct_props2",
            "ct_props3",
            "ice_props",
            "ice_props2",
            "freezing2",
            "freezing3",
            "melting",
            "turner",
            "ct_derivs",
        )
    }
    points = []
    rng = secrets.SystemRandom()
    for family, module in modules.items():
        spec = HERE.parent.parent / "spec" / (family + ".yaml")
        names = next(
            line
            for line in spec.read_text().splitlines()
            if line.startswith("functions: [")
        )[12:-1].split(", ")
        for name in names:
            if name.endswith("_profile"):
                continue
            for raw_sa, raw_t, raw_p in draw(rng, KINDS["sapt"], 3):
                # Keep inversions inside their brackets and melting above freezing.
                sa, t, p = f32(5 + raw_sa / 2), f32(8 + raw_t / 4), f32(raw_p / 3)
                a = (sa, t, p)
                variants = ("-",)
                adapter = {
                    "entropy_conv": entropy_arguments,
                    "ct_props2": ct_property_arguments,
                    "ct_props3": ct_inverse_arguments,
                    "ice_props": ice_arguments,
                    "ice_props2": ice_arguments,
                    "freezing2": freezing_arguments,
                    "freezing3": freezing_arguments,
                    "melting": melting_arguments,
                    "turner": turner_arguments,
                    "ct_derivs": ct_derivative_arguments,
                }[family]
                a, variants = adapter(module, name, sa, t, p)
                if family == "ice_props":
                    a = a[:2]
                points.extend((family, module, name, v, a) for v in variants)
    return points


def extra_oracle(family: str, module: ModuleType, name: str, v: str, a: list) -> Num:
    """Adapt the existing independent oracle definitions without copying their equations."""
    if family == "entropy_conv":
        return module.FUNCS[name][2](*a)
    if family in ("ct_props2", "ct_props3", "turner"):
        return module.route_o(name, a)
    if family == "ct_derivs":
        return module.oracle(
            name, int(v) if v != "-" else 0, *a, *([mp.mpf(0)] if len(a) == 2 else [])
        )
    if family == "melting":
        return module.route_o(name, v, a)
    if name == "ct_freezing_first_derivatives":
        name = "ct_freezing_dsa" if v == "0" else "ct_freezing_dp"
    return module.oracle(name, a[:2] if family == "ice_props" else a)


def sensitivity(
    family: str, module: ModuleType, name: str, v: str, args: tuple
) -> tuple:
    """Use C9 input and Gibbs-site sensitivities; clear root caches for every perturbation."""
    f = module.F

    def evaluate(a: list) -> Num:
        for value in vars(f).values():
            if hasattr(value, "cache_clear"):
                value.cache_clear()
        return extra_oracle(family, module, name, v, a)

    a, h = list(map(mp.mpf, args)), mp.mpf("1e-20")
    f.PERT.clear()
    f.SITES.clear()
    o = evaluate(a)
    sites, scale = sorted(f.SITES), abs(o)
    for i, value in enumerate(a):
        b = list(a)
        b[i] = value * (1 + h)
        scale += abs((evaluate(b) - o) / h)
    for site in sites:
        f.PERT.clear()
        f.PERT[site] = h
        scale += abs((evaluate(a) - o) / h)
    f.PERT.clear()
    return o, scale


def extra_upstream(
    family: str, module: ModuleType, name: str, v: str, a: tuple
) -> float | None:
    """Call exact unmodified gsw values; explicitly skip non-equivalent approximations."""
    if name in (
        "alpha_on_beta",
        "grav",
        "melting_ice_sa_ct_ratio",
        "melting_ice_equilibrium_sa_ct_ratio",
    ):
        return None  # finite differences, gravity approximation, or polynomial route
    if family == "entropy_conv":
        return float(module.FUNCS[name][3](*a))
    if family in ("ct_props2", "ct_props3", "turner"):
        return float(module.route_x(name, a))
    if family == "melting":
        return float(module.route_x(name, v, a))
    if family == "freezing2":
        return float(module.route_x(name, a))
    return component_upstream(family, module, name, v, a)


def component_upstream(
    family: str, module: ModuleType, name: str, v: str, a: tuple
) -> float:
    """Evaluate array components, freezing values and ice properties from gsw."""
    gsw = importlib.import_module("gsw")
    if family == "ct_derivs":
        x = module.FUNCTIONS[name][1](*a)
        return float(x if v == "-" else x[int(v)])
    if family == "freezing3":
        if name == "ct_freezing_first_derivatives":
            return float(gsw.CT_freezing_first_derivatives(*a, 0)[int(v)])
        fn = {
            "sa_freezing_from_ct": gsw.SA_freezing_from_CT,
            "pressure_freezing_ct": gsw.pressure_freezing_CT,
            "pot_enthalpy_ice_freezing": gsw.pot_enthalpy_ice_freezing,
        }[name]
        return float(fn(*a) if name == "pot_enthalpy_ice_freezing" else fn(*a, 0))
    xname = {
        "helmholtz_energy_ice": "Helmholtz_energy_ice",
        "kappa_t_ice": "kappa_const_t_ice",
    }.get(name, name)
    return float(getattr(gsw, xname)(*a[: 3 if name == "pt_from_t_ice" else 2]))


def extra_k(family: str, name: str) -> int:
    """Keep each existing module oracle's rounding bound."""
    if family == "entropy_conv" and name == "entropy_from_pt":
        return 16
    if family.startswith("ice_props") and name not in (
        "pt0_from_t_ice",
        "pt_from_t_ice",
        "t_from_pt0_ice",
    ):
        return 16
    return 32


def main() -> None:
    """Regenerate saved input rows and add missing spec functions with fresh independent values."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    opt = ap.parse_args()
    if opt.upstream_src:
        sys.path.insert(0, opt.upstream_src)
    gsw = importlib.import_module("gsw")
    np = importlib.import_module("numpy")
    base = load("gen_fixtures")
    turner = load("gen_turner")
    base.gsw_alpha_beta = lambda sa, ct, p: turner.gsw_ab((sa, ct, p, sa, ct, p))
    path = FIXTURES.parent / "sverif/generated/fresh_points.tsv"
    old = [
        line.split("\t")
        for line in path.read_text().splitlines()
        if not line.startswith("#")
    ][1:]
    original = {name for name, _, _, _ in point_plan()}
    keys = fixture_keys()
    rows = []
    for r in old:
        if r[0] not in original:
            continue
        a = tuple(f32(float(x)) for x in r[2:9] if x != "-")
        assert (r[0], r[1], a) not in keys
        o = oracle(r[0], r[1], a)
        x = base.route_x(r[0], r[1], a)
        # Preserve the original SVERIF bounds and F1 reproducer inputs.
        rows.append([r[0], r[1], a, o, float(r[10]), int(r[11]), x])
    for family, module, name, v, a in extra_points():
        assert (name, v, a) not in keys
        o, scale = sensitivity(family, module, name, v, a)
        rows.append(
            [
                name,
                v,
                a,
                o,
                scale,
                extra_k(family, name),
                extra_upstream(family, module, name, v, a),
            ]
        )
    print(
        f"# generator: tools/sverif/fresh_points.py 2.0; date {dt.datetime.now(dt.UTC).date()}; "
        f"python {sys.version.split()[0]}; mpmath {mp.__version__}; numpy "
        f"{np.__version__}; gsw {gsw.__version__}"
    )
    print(
        "# precision 60 digits; f32-exact inputs shared by f64 and f32; checked against "
        "both fixture files"
    )
    print(
        "# O: |y-o| <= k eps scale; X: |y-x| <= k eps scale + |x-o|; |x-o| <= 1e-12 scale"
    )
    print(
        "# original 37 functions retain SVERIF magnitude scales; extras use PLAN C9 "
        "sensitivities and the module fixture k"
    )
    print(
        "# SKIPPED X: alpha_on_beta (finite difference), grav (approximate gravity), "
        "melting ratios (finite difference)"
    )
    print(
        "# NONSCALAR n_squared_profile: slice inputs and output buffers; pair values "
        "checked by profile_lengths_and_values"
    )
    print(
        "# NONSCALAR turner_profile: slice inputs and output buffers; pair checks in "
        "tests/turner.rs"
    )
    print("function\tvariant\ta1\ta2\ta3\ta4\ta5\ta6\ta7\to\tscale\tk\tx")
    for name, v, a, o, scale, k, x in rows:
        assert mp.isfinite(o)
        assert mp.isfinite(scale)
        assert scale > 0
        if x is not None:
            assert mp.isfinite(x)
            assert abs(x - o) <= mp.mpf("1e-12") * scale, (name, a, x, o, scale)
        cols = [repr(value) for value in a] + ["-"] * (7 - len(a))
        print(
            "\t".join(
                [
                    name,
                    v,
                    *cols,
                    str(mp.nstr(o, 17)),
                    repr(float(scale)),
                    str(k),
                    "SKIPPED" if x is None else repr(float(x)),
                ]
            )
        )


if __name__ == "__main__":
    main()
