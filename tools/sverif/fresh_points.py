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
import types
from typing import TYPE_CHECKING, Any

import mpmath as mp

if TYPE_CHECKING:
    from collections.abc import Callable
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


def words(text: str) -> list:
    """Split a name list."""
    return text.split()


def f32(x: float) -> float:
    """Round to the nearest f32 and return it as a float."""
    return struct.unpack("f", struct.pack("f", x))[0]


def fixture_keys() -> set:
    """Collect function, variant and rounded argument keys from both fixture files."""
    keys = set()
    for name in ("values.tsv", "values_f32.tsv"):
        rows = (FIXTURES / name).read_text().splitlines()
        for f in (x.split("\t") for x in rows if not x.startswith("#")):
            if f[0] == "function":
                continue
            args = tuple(float(v) for v in f[2:9] if v != "-")
            keys |= {(f[0], f[1], args), (f[0], f[1], tuple(f32(v) for v in args))}
    return keys


# range ends of the specs: SA 0 to 42 g/kg, p 0 to 1e4 dbar, t -5 to 40 C
SAPT = [("sa", 0.5, 42.0), ("t", -2.0, 40.0), ("p", 0.0, 10000.0)]


def draw(rng: secrets.SystemRandom, spec: list) -> list:
    """Return three argument tuples: main range, then both range ends with a jitter."""

    def frac(i: int) -> float:
        r = rng.random()
        return (r, 0.001 * r, 1 - 0.001 * r)[i]

    return [
        tuple(f32(lo + (hi - lo) * frac(i)) for _, lo, hi in spec) for i in range(3)
    ]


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
        F.density_fn: "rho_t specvol_t alpha_wrt_t beta_const_t kappa_t kappa_const_t "
        "sound_speed_t",
        F.energy_fn: "entropy_t enthalpy_t internal_energy_t cp_t",
        F.chemical_fn: "chem_potential_water_t chem_potential_relative_t "
        "dilution_coefficient_t",
        F.ct_props_fn: "rho specvol alpha beta sound_speed",
        F.freezing_fn: "t_freezing ct_freezing",
    }
    for evaluate, names in families.items():
        if fn in names.split():
            return evaluate(fn, *m)
    simple = {
        "pt_from_t": F.pt_from_t,
        "pt0_from_t": F.pt0_from_t,
        "n_squared": lambda *x: F.n_squared(tuple(x)),
        "sigma0": lambda sa, ct: F.ct_props_fn("sigma0", sa, ct, mp.mpf(0)),
    }
    if fn in simple:
        return simple[fn](*m)
    for evaluate, names in (
        (
            F.conservative_fn,
            "pot_enthalpy_from_pt ct_from_pt pt_from_ct ct_from_t t_from_ct",
        ),
        (F.salinity_fn, "sr_from_sp sp_from_sr sa_from_sp sp_from_sa"),
    ):
        if fn in names.split():
            return evaluate(fn, tuple(m))
    raise KeyError(fn)


def original_names() -> set:
    """Name the 37 original functions whose saved rows are kept."""
    return set(
        words(
            "gibbs gibbs_ice rho_ice rho_t specvol_t alpha_wrt_t beta_const_t kappa_t "
            "kappa_const_t sound_speed_t entropy_t enthalpy_t internal_energy_t cp_t "
            "chem_potential_water_t chem_potential_relative_t dilution_coefficient_t "
            "pt0_from_t ct_from_t pt_from_t rho specvol alpha beta sound_speed t_from_ct "
            "sigma0 pt_from_ct ct_from_pt pot_enthalpy_from_pt sr_from_sp sp_from_sr "
            "sa_from_sp sp_from_sa t_freezing ct_freezing n_squared"
        )
    )


def freezing_arguments(
    module: ModuleType, name: str, sa: float, _t: float, p: float
) -> tuple:
    """Adapt fresh states to the existing oracle domain."""
    a, variants, F2 = (sa, p), ("-",), module.F
    if name == "sa_freezing_from_t":
        a = (f32(F2.t_freezing(*map(mp.mpf, a))), p)
    elif name in ("sa_freezing_from_ct", "pressure_freezing_ct"):
        ct = f32(F2.ct_freezing(*map(mp.mpf, a)))
        a = (ct, p) if name == "sa_freezing_from_ct" else (sa, ct)
    elif name == "ct_freezing_first_derivatives":
        variants = ("0", "1")
    return a, variants


ADAPTERS = {
    "entropy_conv": lambda m, n, sa, t, _p: (
        (sa, f32(m.FORWARD[n](mp.mpf(sa), mp.mpf(t))) if n in m.FORWARD else t),
        ("-",),
    ),
    "ct_props2": lambda m, n, sa, t, p: (
        (sa, t) if n in m.SIGMAS else (sa, t, p),
        ("-",),
    ),
    "ct_props3": lambda m, n, sa, t, p: (
        (f32(sa / 10), p)
        if n == "ct_maxdensity"
        else (f32(m.F.ct_props_fn("rho", *map(mp.mpf, (sa, t, p)))), t, p)
        if n == "sa_from_rho"
        else (sa, t, p),
        ("-",),
    ),
    "ice_props": lambda _m, _n, _sa, t, p: ((f32(-10 - t), p), ("-",)),
    "ice_props2": lambda _m, _n, _sa, t, p: ((f32(-10 - t), p, f32(p / 2)), ("-",)),
    "freezing2": freezing_arguments,
    "freezing3": freezing_arguments,
    "melting": lambda _m, n, sa, t, p: (
        ((sa, t, p, f32(0.01), -15.0), ("sa", "ct"))
        if n == "melting_ice_into_seawater"
        else (((sa, p) if "equilibrium" in n else (sa, t, p, -15.0)), ("-",))
    ),
    "turner": lambda _m, n, sa, t, p: (
        (f32(sa), f32(-p))
        if n == "grav"
        else (sa, t, p, f32(sa + 0.125), f32(t - 0.25), f32(p + 125)),
        ("-",),
    ),
    "ct_derivs": lambda m, n, sa, t, p: (
        (
            (
                sa,
                f32(
                    m.F.energy_fn(
                        "enthalpy_t",
                        mp.mpf(sa),
                        m.F.t_from_ct(*map(mp.mpf, (sa, t, p))),
                        mp.mpf(p),
                    )
                ),
                p,
            ),
            ("-",),
        )
        if n == "ct_from_enthalpy"
        else (
            ((sa, t, p), ("0", "1", "2"))
            if n == "ct_first_derivatives_wrt_t"
            else ((sa, t), ("0", "1"))
        )
    ),
}


def extra_points() -> list:
    """Draw fresh extra-module inputs, evaluating forward oracles for inverse inputs."""
    names = words(
        "entropy_conv ct_props2 ct_props3 ice_props ice_props2 freezing2 freezing3 "
        "melting turner ct_derivs"
    )
    modules = {name: load("gen_" + name) for name in names}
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
            for raw_sa, raw_t, raw_p in draw(rng, SAPT):
                # Keep inversions inside their brackets and melting above freezing.
                sa, t, p = f32(5 + raw_sa / 2), f32(8 + raw_t / 4), f32(raw_p / 3)
                a, variants = ADAPTERS[family](module, name, sa, t, p)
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
        b = a.copy()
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
    if name in words(
        "alpha_on_beta grav melting_ice_sa_ct_ratio melting_ice_equilibrium_sa_ct_ratio"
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
    ice = family.startswith("ice_props") and name not in words(
        "pt0_from_t_ice pt_from_t_ice t_from_pt0_ice"
    )
    return 16 if ice or name == "entropy_from_pt" else 32


class _GswStub(types.ModuleType):
    """Stand-in for gsw when it is not installed; its functions are never called."""

    __version__ = "none"

    def __getattr__(self, name: str) -> Callable[..., None]:
        if name.startswith("__"):
            raise AttributeError(name)
        return lambda *_a: None


def main() -> None:
    """Regenerate saved input rows and add missing spec functions with fresh independent values."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument(
        "--no-upstream",
        action="store_true",
        help="gsw is not installed: every route X value is written as SKIPPED",
    )
    opt = ap.parse_args()
    if opt.no_upstream:
        # gen_fixtures imports gsw at load time; a stub lets it load. No gsw call is made.
        sys.modules["gsw"] = _GswStub("gsw")
    if opt.upstream_src:
        sys.path.insert(0, opt.upstream_src)
    gsw = importlib.import_module("gsw")
    np = importlib.import_module("numpy")
    skip_x = opt.no_upstream
    base = load("gen_fixtures")
    turner = load("gen_turner")
    vars(base)["gsw_alpha_beta"] = lambda *x: turner.gsw_ab((*x, *x))
    lines = (FIXTURES.parent / "sverif/generated/fresh_points.tsv").read_text()
    old = [x.split("\t") for x in lines.splitlines() if not x.startswith("#")][1:]
    keys, rows = fixture_keys(), []
    for r in (r for r in old if r[0] in original_names()):
        a = tuple(f32(float(x)) for x in r[2:9] if x != "-")
        assert (r[0], r[1], a) not in keys
        o = oracle(r[0], r[1], a)
        x = None if skip_x else base.route_x(r[0], r[1], a)
        # Preserve the original SVERIF bounds and F1 reproducer inputs.
        rows.append([r[0], r[1], a, o, float(r[10]), int(r[11]), x])
    for family, module, name, v, a in extra_points():
        assert (name, v, a) not in keys
        o, scale = sensitivity(family, module, name, v, a)
        x = None if skip_x else extra_upstream(family, module, name, v, a)
        rows.append([name, v, a, o, scale, extra_k(family, name), x])
    print(
        f"# generator: tools/sverif/fresh_points.py 2.0; date {dt.datetime.now(dt.UTC).date()}; "
        f"python {sys.version.split()[0]}; mpmath {mp.__version__}; numpy "
        f"{np.__version__}; gsw {gsw.__version__}\n"
        "# precision 60 digits; f32-exact inputs shared by f64 and f32; checked against "
        "both fixture files\n"
        "# O: |y-o| <= k eps scale; X: |y-x| <= k eps scale + |x-o|; |x-o| <= 1e-12 scale\n"
        "# original 37 functions retain SVERIF magnitude scales; extras use PLAN C9 "
        "sensitivities and the module fixture k\n"
        "# SKIPPED X: alpha_on_beta (finite difference), grav (approximate gravity), "
        "melting ratios (finite difference)\n"
        "# NONSCALAR n_squared_profile: slice inputs and output buffers; pair values "
        "checked by profile_lengths_and_values\n"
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
        shown = "SKIPPED" if x is None else repr(float(x))
        tail = [str(mp.nstr(o, 17)), repr(float(scale)), str(k), shown]
        print("\t".join([name, v, *cols, *tail]))


if __name__ == "__main__":
    main()
