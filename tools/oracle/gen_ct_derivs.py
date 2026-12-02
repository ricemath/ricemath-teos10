"""Generate CT derivative O (60-digit Gibbs) and X (unmodified gsw) data."""

from __future__ import annotations

import argparse
import importlib.util
import pathlib

import gsw
import mpmath as mp
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("base", HERE / "gen_entropy_conv.py")
assert SPEC is not None
assert SPEC.loader is not None
B = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(B)
F = B.F


def derivatives(sa: mp.mpf, t: mp.mpf, p: mp.mpf | int = 0) -> list[mp.mpf]:
    """Differentiate CT at fixed in-situ t and p; p derivative is per Pa."""
    pt = F.pt0_from_t(sa, t, p)
    a = F.const("T0") + pt
    # Evaluate the finite combination from the right; sqrt(SA) error < 1e-20.
    s = sa or mp.mpf("1e-40")
    gs = F.gibbs((1, 0, 0), s, pt, 0, "s0")
    gst = F.gibbs((1, 1, 0), s, t, p, "st")
    return [
        (gs - a * gst) / F.const("CP0"),
        -a * F.gibbs((0, 2, 0), sa, t, p, "tt") / F.const("CP0"),
        -a * F.gibbs((0, 1, 1), sa, t, p, "tp") / F.const("CP0"),
    ]


def oracle(name: str, sa: mp.mpf, a: mp.mpf, p: mp.mpf) -> list[mp.mpf]:
    """Evaluate the defining equations independently of the Rust implementation."""
    if name == "ct_first_derivatives":
        return derivatives(sa, a)[:2]
    if name == "ct_first_derivatives_wrt_t":
        return derivatives(sa, a, p)
    if name == "pt_first_derivatives":
        d = derivatives(sa, F.pt_from_ct(sa, a))
        return [-d[0] / d[1], 1 / d[1]]

    def enthalpy(ct: mp.mpf) -> mp.mpf:
        t = F.t_from_ct(sa, ct, p)
        return F.energy_fn("enthalpy_t", sa, t, p)

    return [mp.findroot(lambda ct: enthalpy(ct) - a, (a / F.const("CP0"), a / F.const("CP0") + 1))]


FUNCTIONS = {
    "ct_first_derivatives": ("pt", gsw.CT_first_derivatives),
    "ct_first_derivatives_wrt_t": ("t", gsw.CT_first_derivatives_wrt_t_exact),
    "pt_first_derivatives": ("ct", gsw.pt_first_derivatives),
    "ct_from_enthalpy": ("h", gsw.CT_from_enthalpy_exact),
}


def build(typ: str) -> list[str]:
    """Build rounded-input rows; scales perturb inputs and every Gibbs evaluation."""

    def rounded(v: float | mp.mpf) -> float:
        return float(np.float32(v)) if typ == "f32" else float(v)

    rows = []
    for name, (arg, external) in FUNCTIONS.items():
        pressures = (
            (0, 1000, 5000) if name in ("ct_from_enthalpy", "ct_first_derivatives_wrt_t") else (0,)
        )
        for sa in map(rounded, (0, 10, 35.16504, 40)):
            for t in map(rounded, (-1, 5, 20, 30)):
                for p in pressures:
                    a = (
                        rounded(
                            F.energy_fn(
                                "enthalpy_t",
                                mp.mpf(sa),
                                F.t_from_ct(mp.mpf(sa), mp.mpf(t), mp.mpf(p)),
                                mp.mpf(p),
                            )
                        )
                        if arg == "h"
                        else t
                    )
                    args = (sa, a, p)
                    x = np.atleast_1d(external(*args) if len(pressures) > 1 else external(sa, a))
                    for component in range(len(x)):

                        def fn(
                            s: mp.mpf, v: mp.mpf, pr: mp.mpf, n: str = name, c: int = component
                        ) -> mp.mpf:
                            return oracle(n, s, v, pr)[c]

                        o, scale = B.oracle(fn, args)
                        xv = float(x[component])
                        unavailable = name == "ct_from_enthalpy" and np.isnan(xv)
                        dx = 0 if unavailable else abs(mp.mpf(xv) - o) / scale
                        # gsw pt_SA at SA=0 differs from its own inverse-CT identity.
                        boundary = name == "pt_first_derivatives" and sa == 0 and component == 0
                        if not mp.isfinite(dx) or (dx > mp.mpf("1e-12") and not boundary):
                            raise ArithmeticError((name, args, component, dx))
                        rows.append(
                            "\t".join(
                                map(
                                    str,
                                    (
                                        name,
                                        *args,
                                        component,
                                        "-",
                                        float(o),
                                        float(scale),
                                        64,
                                        "-" if unavailable else xv,
                                    ),
                                )
                            )
                        )
        cases = [(v, 10, 0, "sa") for v in (-1, float("nan"), float("inf"))]
        cases += [(35, v, 0, arg) for v in (float("nan"), float("inf"), -float("inf"))]
        if len(pressures) > 1:
            cases += [(35, 10, v, "p") for v in (-1, float("nan"), float("inf"))]
        rows += [
            "\t".join(
                map(
                    str,
                    (
                        name,
                        rounded(s),
                        rounded(v),
                        rounded(p),
                        0,
                        "InvalidInput:" + bad,
                        "-",
                        "-",
                        "-",
                        "-",
                    ),
                )
            )
            for s, v, p, bad in cases
        ]
    return rows


def main() -> None:
    """Write reproducible data with package versions and explicit tolerance rules."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 60
    for typ in ("f64", "f32"):
        rows = build(typ)
        versions = (
            f"python {B.platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; gsw {gsw.__version__}"
        )
        header = [
            f"# generator: tools/oracle/gen_ct_derivs.py 1.0; date {args.date}; {versions}",
            f"# {typ}; O: 60 digits; f32 inputs rounded first; pressure derivatives per Pa",
            "# O: abs(y-o) <= k*eps*scale; scale: PLAN C9 input and Gibbs-site sensitivity",
            "# X: abs(y-x) <= k*eps*scale+abs(x-o); X-O <= 1e-12 scale except gsw pt_SA at SA=0",
            "# X=- means gsw rejected enthalpy below its temperature cutoff; O remains checked",
            "function\tsa\ta\tp\tcomponent\terror\to\tscale\tk\tx",
        ]
        suffix = "_f32" if typ == "f32" else ""
        (HERE.parent.parent / "tests" / "data" / f"ct_derivs{suffix}.tsv").write_text(
            "\n".join(header + rows) + "\n"
        )
        print(f"{typ}: {len(rows)} rows")


if __name__ == "__main__":
    main()
