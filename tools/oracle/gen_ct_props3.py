"""Generate the exact CT property rows; reuse the ct_props2 scale machinery read-only.

Route O uses mpmath at 60 digits; route X calls the unmodified gsw value oracle.
Run with the oracle Python and --date YYYY-MM-DD. No crate code is called.
"""

from __future__ import annotations

import argparse
import importlib.util
import platform
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import gsw
import mpmath as mp
import numpy as np

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("ct2", HERE / "gen_ct_props2.py")
if SPEC is None or SPEC.loader is None:
    msg = "cannot load ct_props2 generator helpers"
    raise ImportError(msg)
G = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(G)
F = G.F
NAMES = ("specvol_anom_standard", "dynamic_enthalpy", "sa_from_rho", "ct_maxdensity")


def route_o(name: str, a: list) -> mp.mpf:
    """Evaluate the mathematical definitions at high precision."""
    if name == "ct_maxdensity":
        sa, p = a
        return mp.findroot(lambda ct: F.ct_props_fn("alpha", sa, ct, p), (0, 1))
    first, ct, p = a
    if name == "sa_from_rho":
        # Positive log coordinate keeps the salinity derivatives in their domain.
        estimate = (first - F.ct_props_fn("rho", mp.mpf(0), ct, p)) / mp.mpf("0.8")
        z0 = mp.log(estimate)
        return mp.exp(
            mp.findroot(
                lambda z: F.ct_props_fn("rho", mp.exp(z), ct, p) - first,
                (z0, z0 + mp.mpf("0.1")),
                maxsteps=150,
            )
        )
    if name == "specvol_anom_standard":
        return F.ct_props_fn("specvol", first, ct, p) - reference_volume(p)
    return F.energy_fn("enthalpy_t", first, F.t_from_ct(first, ct, p), p) - F.const("CP0") * ct


def reference_volume(p: mp.mpf) -> mp.mpf:
    """Keep reference and parcel Gibbs rounding sites independent (PLAN C9)."""
    gibbs = F.gibbs

    def at_reference(order: tuple, sa: mp.mpf, t: mp.mpf, p: mp.mpf, site: str = "") -> mp.mpf:
        return gibbs(order, sa, t, p, f"reference:{site}")

    F.gibbs = at_reference
    try:
        return F.ct_props_fn("specvol", F.const("SSO"), mp.mpf(0), p)
    finally:
        F.gibbs = gibbs


def route_x(name: str, a: tuple) -> float:
    """Compare exact gsw values, or solve their independent scalar residual."""
    if name == "ct_maxdensity":
        sa, p = a
        lo, hi = -5.0, 10.0

        def residual(ct: float) -> float:
            return float(gsw.alpha_wrt_t_exact(sa, gsw.t_from_CT(sa, ct, p), p))
    elif name == "sa_from_rho":
        density, ct, p = a
        lo, hi = 0.0, 50.0

        def residual(sa: float) -> float:
            return G.gsw_rho(sa, ct, p) - density
    else:
        sa, ct, p = a
        if name == "dynamic_enthalpy":
            return float(gsw.enthalpy_CT_exact(sa, ct, p) - float(F.const("CP0")) * ct)
        return float(
            gsw.specvol_t_exact(sa, gsw.t_from_CT(sa, ct, p), p)
            - gsw.specvol_t_exact(
                float(F.const("SSO")), gsw.t_from_CT(float(F.const("SSO")), 0, p), p
            )
        )
    for _ in range(60):
        mid = (lo + hi) / 2
        if residual(mid) > 0:
            hi = mid
        else:
            lo = mid
    return (lo + hi) / 2


G.route_o, G.route_x = route_o, route_x


def cases(typ: str) -> tuple[list, list]:
    """Build independently rounded grid cases and missing-bracket cases."""
    mp.mp.dps = G.DPS
    tasks, errors = [], []
    for sa in (0.0, 10.0, 35.16504, 40.0):
        for ct in (-1.0, 5.0, 20.0):
            for p in (0.0, 1000.0, 4000.0):
                a = tuple(G.rounded(v, typ) for v in (sa, ct, p))
                tasks.extend((name, a) for name in NAMES[:2])
                density = G.rounded(float(F.ct_props_fn("rho", *map(mp.mpf, a))), typ)
                # Round upward at pure water: a rounded density below the boundary has no root.
                if sa == 0:
                    dtype = np.float32 if typ == "f32" else np.float64
                    density = float(np.nextafter(dtype(density), dtype(np.inf)))
                tasks.append(("sa_from_rho", (density, a[1], a[2])))
    for sa in (0.0, 20.0, 35.0):
        for p in (0.0, 1000.0, 4000.0):
            a = (sa, p)
            if F.ct_props_fn("alpha", sa, -5, p) * F.ct_props_fn("alpha", sa, 10, p) > 0:
                errors.append(("ct_maxdensity", a, "NoValue"))
            else:
                tasks.append(("ct_maxdensity", a))
    return tasks, errors


def evaluate(task: tuple) -> tuple:
    """Evaluate a row with the shared perturbation machinery."""
    return G.evaluate(task)


def build(typ: str) -> list[str]:
    """Build value and error rows."""
    tasks, errors = cases(typ)
    with ProcessPoolExecutor(max_workers=2) as pool:
        results = list(pool.map(evaluate, tasks))
    lines = []
    for (name, a), (o, scale, x) in zip(tasks, results, strict=True):
        if not mp.isfinite(o) or abs(x - float(o)) > 1e-12 * float(scale):
            msg = f"oracle disagreement: {name} {a}: {o} {x} scale {scale}"
            raise ArithmeticError(msg)
        lines.append(
            "\t".join(
                [
                    name,
                    "-",
                    *G.columns(a),
                    "-",
                    repr(float(o)),
                    mp.nstr(o, 30),
                    repr(float(scale)),
                    "32",
                    repr(x),
                ]
            )
        )
    for name, a, error in errors + error_cases():
        lines.append("\t".join([name, "-", *G.columns(a), error, *["-"] * 5]))
    return lines


def error_cases() -> list[tuple]:
    """Return argument validation cases and an impossible density."""
    errors = []
    for name in NAMES:
        base = (
            [35.0, 1000.0]
            if name == "ct_maxdensity"
            else [1030.0 if name == "sa_from_rho" else 35.0, 5.0, 1000.0]
        )
        labels = (
            ["sa", "p"] if len(base) == 2 else ["rho" if name == "sa_from_rho" else "sa", "ct", "p"]
        )
        for i, label in enumerate(labels):
            for bad in (float("nan"), float("inf"), -1.0):
                if label == "ct" and bad == -1:
                    continue
                a = list(base)
                a[i] = bad
                errors.append((name, tuple(a), f"InvalidInput:{label}"))
    errors.append(("sa_from_rho", (900.0, 5.0, 0.0), "NoValue"))
    return errors


def main() -> None:
    """Write both data files with provenance and replay rules."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    versions = (
        f"Python {platform.python_version()}; mpmath {mp.__version__}; "
        f"numpy {np.__version__}; gsw {gsw.__version__}"
    )
    for typ, suffix in (("f64", ""), ("f32", "_f32")):
        lines = build(typ)
        header = [
            f"# generator: tools/oracle/gen_ct_props3.py v1; {versions}; date {date}",
            f"# {typ}; route O: mpmath 60 digits; k = 32; inputs rounded to {typ}",
            "# O: |y-o| <= k eps scale; eps = 2^-52 (f64), 2^-23 (f32)",
            "# X: |y-x| <= k eps scale + |x-o|; exact gsw values or scalar roots",
            "function\tvariant\ta1\ta2\ta3\terror\to\to_dec\tscale\tk\tx",
        ]
        (G.DATA / f"ct_props3{suffix}.tsv").write_text("\n".join(header + lines) + "\n")
        print(f"{typ}: {len(lines)} rows")


if __name__ == "__main__":
    main()
