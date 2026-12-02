"""Generate CT freezing fixtures: mpmath 60 digits and unmodified gsw value calls."""

from __future__ import annotations

import argparse

# Reuse the independent perturbation-bound machinery; formulas.py stays read-only.
import importlib.util
import math
import pathlib
import platform
from functools import partial
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("freezing2", HERE / "gen_freezing2.py")
if SPEC is None or SPEC.loader is None:
    msg = "cannot load the shared freezing generator"
    raise ImportError(msg)
E = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(E)
F = E.F
gsw, mp, np = E.gsw, E.mp, E.np
NAMES = (
    "ct_freezing_dsa",
    "ct_freezing_dp",
    "sa_freezing_from_ct",
    "pressure_freezing_ct",
    "pot_enthalpy_ice_freezing",
)


def memoized(function: Callable) -> Callable:
    """Cache oracle roots for identical arguments and Gibbs perturbations."""
    cache = {}

    def evaluate(*args: object) -> object:
        key = (args, tuple(sorted(F.PERT.items())), mp.mp.dps)
        if key not in cache:
            before = F.SITES.copy()
            F.SITES.clear()
            result = function(*args)
            cache[key] = (result, F.SITES.copy())
            F.SITES.update(before)
        result, sites = cache[key]
        F.SITES.update(sites)
        return result

    return evaluate


F.t_freezing = memoized(F.t_freezing)
F.pt0_from_t = memoized(F.pt0_from_t)
F.ct_freezing = memoized(F.ct_freezing)


def derivatives(sa: object, p: object) -> tuple:
    """Differentiate the Gibbs freezing equation and entropy-to-enthalpy conversion."""
    # A positive limiting salinity avoids singular individual Gibbs derivatives.
    s = max(mp.mpf(sa), mp.mpf("1e-50"))
    t = F.t_freezing(s, p)
    pt = F.pt0_from_t(s, t, p)
    g, gi = F.gibbs, F.gibbs_ice
    d = g((0, 1, 0), s, t, p) - s * g((1, 1, 0), s, t, p) - gi(1, 0, t, p)
    ds = s * g((2, 0, 0), s, t, p) / d
    dp = -(g((0, 0, 1), s, t, p) - s * g((1, 0, 1), s, t, p) - gi(0, 1, t, p)) / d
    a = F.const("T0") + pt
    return (
        (
            g((1, 0, 0), s, pt, 0)
            - a * g((1, 1, 0), s, t, p)
            - a * g((0, 2, 0), s, t, p) * ds
        )
        / F.const("CP0"),
        -a * (g((0, 1, 1), s, t, p) + g((0, 2, 0), s, t, p) * dp) / F.const("CP0"),
    )


def equation(name: str, a: list, x: object, *, slope: bool) -> object:
    """Evaluate a root residual or its analytic Gibbs slope."""
    v = mp.mpf(x)
    if name == "sa_freezing_from_ct":
        ct, p = a
        if slope:
            return derivatives(v, p)[0]
        return (
            F.ct_freezing(max(v, 0), p) - ct
            + min(v, 0) * derivatives(mp.mpf(0), p)[0]
        )
    if name == "pressure_freezing_ct":
        sa, ct = a
        return derivatives(sa, v)[1] * 10000 if slope else F.ct_freezing(sa, v) - ct
    gt, _ = a
    if slope:
        return F.gibbs_ice(2, 0, v, 0, "ice_slope")
    return F.gibbs_ice(1, 0, v, 0, "ice_pt") - gt


def oracle(name: str, a: list) -> object:
    """Evaluate each definition using only the high-precision oracle."""
    if name in ("sa_freezing_from_ct", "pressure_freezing_ct"):
        return F.newton(
            partial(equation, name, a, slope=False),
            partial(equation, name, a, slope=True),
            mp.mpf("35.16504") if name == "sa_freezing_from_ct" else mp.mpf(0),
        )
    sa, p = a
    if name.startswith("ct_freezing_"):
        return derivatives(sa, p)[name.endswith("dp")]
    t = F.t_freezing(sa, p)
    gt = F.gibbs_ice(1, 0, t, p, "ice_entropy")
    pt = F.newton(
        partial(equation, name, [gt, 0], slope=False),
        partial(equation, name, [gt, 0], slope=True),
        t,
    )
    return F.gibbs_ice(0, 0, pt, 0, "ice_h") - (F.const("T0") + pt) * F.gibbs_ice(
        1, 0, pt, 0, "ice_ht"
    )


def row(name: str, args: tuple) -> str:
    """Reuse perturbation bounds, marking gsw's undefined boundary inverses explicitly."""
    a = [mp.mpf(v) for v in args]
    F.PERT.clear()
    F.SITES.clear()
    o = mp.mpf(oracle(name, a))
    sites = sorted(F.SITES)
    scale = abs(o)
    for i, v in enumerate(a):
        if v:
            b = a.copy()
            b[i] = v * (1 + E.H)
            scale += abs((mp.mpf(oracle(name, b)) - o) / E.H)
    for site in sites:
        F.PERT.clear()
        F.PERT[site] = E.H
        scale += abs((mp.mpf(oracle(name, a)) - o) / E.H)
    F.PERT.clear()
    if name.startswith("ct_freezing_"):
        x = float(gsw.CT_freezing_first_derivatives(*args, 0)[name.endswith("dp")])
    else:
        fun = {
            "sa_freezing_from_ct": gsw.SA_freezing_from_CT,
            "pressure_freezing_ct": gsw.pressure_freezing_CT,
            "pot_enthalpy_ice_freezing": gsw.pot_enthalpy_ice_freezing,
        }[name]
        x = float(fun(*args) if name == "pot_enthalpy_ice_freezing" else fun(*args, 0))
    if math.isfinite(x) and abs(x - float(o)) > 1e-12 * float(scale):
        msg = f"route X mismatch: {name} {args}: {x} versus {o}, scale {scale}"
        raise ArithmeticError(msg)
    return "\t".join(
        [
            "ct_freezing_first_derivatives" if name.startswith("ct_freezing_") else name,
            *(E.fmt(v) for v in args),
            "-",
            E.fmt(o),
            E.fmt(scale),
            "32",
            E.fmt(x) if math.isfinite(x) else "-",
        ]
    )


def error_rows() -> list[str]:
    """Return explicit domain errors for every function and argument."""
    rows = []
    for name in NAMES:
        first, second = (
            ("ct", "p")
            if name == "sa_freezing_from_ct"
            else ("sa", "ct")
            if name == "pressure_freezing_ct"
            else ("sa", "p")
        )
        cases = [
            ((float("nan"), -1), "InvalidInput:" + first),
            ((35, float("nan")), "InvalidInput:" + second),
            ((35, float("inf")), "InvalidInput:" + second),
        ]
        if first == "sa":
            cases += [
                ((-1, 0), "InvalidInput:sa"),
                ((-float("inf"), 0), "InvalidInput:sa"),
            ]
        else:
            cases += [((-2, -1), "InvalidInput:p"), ((1, 0), "NoValue")]
        cases += [
            (
                (35, 1) if second == "ct" else (35, -1),
                "NoValue" if second == "ct" else "InvalidInput:p",
            )
        ]
        for a, error in cases:
            rows.append(
                "\t".join(
                    [
                        "ct_freezing_first_derivatives"
                        if name.startswith("ct_freezing_")
                        else name,
                        *(E.fmt(v) for v in a),
                        error, "-", "-", "-", "-",
                    ]
                )
            )
    return rows


def main() -> None:
    """Write both fixture files, with rounded inputs and explicit domain errors."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = 60
    for typ in ("f64", "f32"):
        rows = []
        for sa0 in (0, 5, 20, 35.16504, 40):
            for p0 in (0, 500, 2000, 5000):
                sa, p = (E.rounded(v, typ) for v in (sa0, p0))
                ct0 = F.ct_freezing(mp.mpf(sa), mp.mpf(p))
                ct = E.rounded(float(ct0), typ)
                # Round boundary inverse inputs into the physical domain.
                if 0 in (sa, p) and mp.mpf(ct) >= ct0:
                    ct = (
                        float(np.nextafter(np.float32(ct), np.float32(-np.inf)))
                        if typ == "f32"
                        else math.nextafter(ct, -math.inf)
                    )
                for name in NAMES:
                    a = (
                        (ct, p)
                        if name == "sa_freezing_from_ct"
                        else (sa, ct)
                        if name == "pressure_freezing_ct"
                        else (sa, p)
                    )
                    rows.append(row(name, a))
                    print(f"{typ} {sa} {p} {name}", flush=True)
        rows.extend(error_rows())
        header = [
            (
                f"# generator: tools/oracle/gen_freezing3.py v1; date {date};"
                f" python {platform.python_version()}; mpmath {mp.__version__};"
                f" numpy {np.__version__}; gsw {gsw.__version__}"
            ),
            (
                "# precision 60 digits; k=32; O: |y-o| <= k eps scale;"
                " X: |y-x| <= k eps scale + |x-o|"
            ),
            (
                "# scale: |o| + sum |a do/da| + Gibbs term-sum perturbation sensitivities (1e-20);"
                " f32 inputs rounded first"
            ),
            (
                "# derivatives per (g/kg) and per Pa; pressure output dbar; air-free;"
                " inverse CT inputs from freezing states; X - means gsw boundary NaN"
            ),
            "\t".join(E.COLUMNS),
        ]
        path = E.OUT / ("freezing3.tsv" if typ == "f64" else "freezing3_f32.tsv")
        path.write_text("\n".join(header + rows) + "\n", encoding="utf-8")
        print(f"{path.name}: {len(rows)} rows", flush=True)


if __name__ == "__main__":
    main()
