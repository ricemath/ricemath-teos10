"""Generate CT freezing fixtures: mpmath 60 digits and unmodified gsw value calls."""

from __future__ import annotations

import argparse

# Reuse the independent perturbation-bound machinery; formulas.py stays read-only.
import importlib.util
import math
import pathlib
import platform
from functools import cache
from itertools import product

HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("freezing2", HERE / "gen_freezing2.py")
if SPEC is None or SPEC.loader is None:
    msg = "cannot load the shared freezing generator"
    raise ImportError(msg)
E = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(E)
F = E.F
gsw, mp, np = E.gsw, E.mp, E.np
# A row clears these caches whenever Gibbs perturbations or the site ledger change.
# Within one oracle evaluation, cached roots share the same perturbation context.
F.t_freezing = cache(F.t_freezing)
F.pt0_from_t = cache(F.pt0_from_t)
F.ct_freezing = cache(F.ct_freezing)
NAMES = (
    "ct_freezing_dsa",
    "ct_freezing_dp",
    "sa_freezing_from_ct",
    "pressure_freezing_ct",
    "pot_enthalpy_ice_freezing",
)


def oracle(name: str, a: list) -> object:
    """Evaluate each definition using only the high-precision oracle."""
    if name in ("sa_freezing_from_ct", "pressure_freezing_ct"):
        return F.newton(
            (
                lambda s: (
                    F.ct_freezing(max(s, 0), a[1])
                    - a[0]
                    + min(s, 0) * oracle("ct_freezing_dsa", [0, a[1]])
                )
            )
            if name == "sa_freezing_from_ct"
            else (lambda p: F.ct_freezing(a[0], p) - a[1]),
            (lambda s: oracle("ct_freezing_dsa", [s, a[1]]))
            if name == "sa_freezing_from_ct"
            else (lambda p: oracle("ct_freezing_dp", [a[0], p]) * 10000),
            mp.mpf("35.16504") if name == "sa_freezing_from_ct" else mp.mpf(0),
        )
    sa, p = a
    if name.startswith("ct_freezing_"):
        # Take the pure-water limit before evaluating singular saline Gibbs derivatives.
        sa = max(mp.mpf(sa), mp.mpf("1e-50"))
        t, _ = E.parts(sa, p)
        pt = F.pt0_from_t(sa, t, p)
        a = F.const("T0") + pt
        thermal = F.gibbs((0, 2, 0), sa, t, p)
        dt = E.oracle(
            "t_freezing_dsa" if name.endswith("dsa") else "t_freezing_dp", [sa, p]
        )
        if name.endswith("dsa"):
            return (
                F.gibbs((1, 0, 0), sa, pt, 0)
                - a * F.gibbs((1, 1, 0), sa, t, p)
                - a * thermal * dt
            ) / F.const("CP0")
        return -a * (F.gibbs((0, 1, 1), sa, t, p) + thermal * dt) / F.const("CP0")
    t = F.t_freezing(sa, p)
    gt = F.gibbs_ice(1, 0, t, p, "ice_entropy")
    pt = F.newton(
        lambda v: F.gibbs_ice(1, 0, v, 0, "ice_pt") - gt,
        lambda v: F.gibbs_ice(2, 0, v, 0, "ice_slope"),
        t,
    )
    return F.gibbs_ice(0, 0, pt, 0, "ice_h") - (F.const("T0") + pt) * F.gibbs_ice(
        1, 0, pt, 0, "ice_ht"
    )


def main() -> None:
    """Write both fixture files, with rounded inputs and explicit domain errors."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = 60
    for typ in ("f64", "f32"):
        rows = []
        for sa0, p0 in product((0, 5, 20, 35.16504, 40), (0, 500, 2000, 5000)):
            sa, p = (E.rounded(v, typ) for v in (sa0, p0))
            F.t_freezing.cache_clear()
            F.pt0_from_t.cache_clear()
            F.ct_freezing.cache_clear()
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
                args = a
                a = [mp.mpf(v) for v in args]
                F.PERT.clear()
                F.SITES.clear()
                F.t_freezing.cache_clear()
                F.pt0_from_t.cache_clear()
                F.ct_freezing.cache_clear()
                o = mp.mpf(oracle(name, a))
                sites = sorted(F.SITES)
                scale = abs(o)
                perturbations = [
                    ([v * (1 + E.H) if j == i else v for j, v in enumerate(a)], {})
                    for i, v in enumerate(a)
                    if v
                ] + [(a, {site: E.H}) for site in sites]
                for inputs, perturbation in perturbations:
                    F.PERT.clear()
                    F.PERT.update(perturbation)
                    F.t_freezing.cache_clear()
                    F.pt0_from_t.cache_clear()
                    F.ct_freezing.cache_clear()
                    scale += abs((mp.mpf(oracle(name, inputs)) - o) / E.H)
                F.PERT.clear()
                if name.startswith("ct_freezing_"):
                    x = float(
                        gsw.CT_freezing_first_derivatives(*args, 0)[name.endswith("dp")]
                    )
                else:
                    fun = {
                        "sa_freezing_from_ct": gsw.SA_freezing_from_CT,
                        "pressure_freezing_ct": gsw.pressure_freezing_CT,
                        "pot_enthalpy_ice_freezing": gsw.pot_enthalpy_ice_freezing,
                    }[name]
                    x = float(
                        fun(*args)
                        if name == "pot_enthalpy_ice_freezing"
                        else fun(*args, 0)
                    )
                if abs(x - float(o)) > 1e-12 * float(scale):
                    msg = f"route X mismatch: {name} {args}: {x} versus {o}, scale {scale}"
                    raise ArithmeticError(msg)
                rows.append(
                    "\t".join(
                        [
                            "ct_freezing_first_derivatives"
                            if name.startswith("ct_freezing_")
                            else name,
                            *(E.fmt(v) for v in args),
                            "-",
                            E.fmt(o),
                            E.fmt(scale),
                            "32",
                            E.fmt(x) if math.isfinite(x) else "-",
                        ]
                    )
                )
                print(f"{typ} {sa} {p} {name}", flush=True)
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
            cases += {
                "sa": [
                    ((-1, 0), "InvalidInput:sa"),
                    ((-float("inf"), 0), "InvalidInput:sa"),
                ],
                "ct": [((-2, -1), "InvalidInput:p"), ((1, 0), "NoValue")],
            }[first]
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
                            error,
                            "-",
                            "-",
                            "-",
                            "-",
                        ]
                    )
                )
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
