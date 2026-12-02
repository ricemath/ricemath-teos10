"""Generate CT derivative O (60-digit Gibbs) and X (unmodified gsw) data."""

from __future__ import annotations

import argparse
import importlib.util
import itertools
import pathlib
from typing import Any

HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("base", HERE / "gen_entropy_conv.py")
assert SPEC is not None
assert SPEC.loader is not None
B = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(B)
F = B.F
mp, np, gsw = B.mp, B.np, B.gsw
# Dynamically loaded optional oracle packages do not expose static numeric types.
Num = Any


def oracle(name: str, sa: Num, a: Num, p: Num) -> list[Num]:
    """Evaluate the defining equations independently of the Rust implementation."""
    if name == "ct_from_enthalpy":
        return [F.secant(
            lambda ct: F.energy_fn("enthalpy_t", sa, F.t_from_ct(sa, ct, p), p) - a,
            a / F.const("CP0"),
        )]
    t = F.pt_from_ct(sa, a) if name == "pt_first_derivatives" else a
    pressure = p if name == "ct_first_derivatives_wrt_t" else 0
    pt = F.pt0_from_t(sa, t, pressure)
    big_pt = F.const("T0") + pt
    # Evaluate the finite combination from the right; sqrt(SA) error < 1e-20.
    s = sa or mp.mpf("1e-40")
    d = [
        (F.gibbs((1, 0, 0), s, pt, 0, "s0")
         - big_pt * F.gibbs((1, 1, 0), s, t, pressure, "st")) / F.const("CP0"),
        -big_pt * F.gibbs((0, 2, 0), sa, t, pressure, "tt") / F.const("CP0"),
    ]
    if name == "pt_first_derivatives":
        return [-d[0] / d[1], 1 / d[1]]
    if name == "ct_first_derivatives_wrt_t":
        d.append(-big_pt * F.gibbs((0, 1, 1), sa, t, pressure, "tp") / F.const("CP0"))
    return d


FUNCTIONS = {
    "ct_first_derivatives": ("pt", gsw.CT_first_derivatives),
    "ct_first_derivatives_wrt_t": ("t", gsw.CT_first_derivatives_wrt_t_exact),
    "pt_first_derivatives": ("ct", gsw.pt_first_derivatives),
    "ct_from_enthalpy": ("h", gsw.CT_from_enthalpy_exact),
}


PRESSURES = {"ct_from_enthalpy": (0, 1000, 5000),
             "ct_first_derivatives_wrt_t": (0, 1000, 5000)}


def main() -> None:
    """Write reproducible data with package versions and explicit tolerance rules."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()

    def value_rows(name: str, values: tuple) -> list[str]:
        """Check each component against gsw and measure independent sensitivity."""
        _, external = FUNCTIONS[name]
        x = np.atleast_1d(external(*values) if name in PRESSURES else external(*values[:2]))
        rows = []
        for component, xv in enumerate(map(float, x)):
            o, scale = B.oracle(lambda *a, c=component: oracle(name, *a)[c], values)
            unavailable = name == "ct_from_enthalpy" and np.isnan(xv)
            dx = 0 if unavailable else abs(mp.mpf(xv) - o) / scale
            # gsw pt_SA at SA=0 differs from its own inverse-CT identity.
            boundary = name == "pt_first_derivatives" and values[0] == component == 0
            if not mp.isfinite(dx) or (dx > mp.mpf("1e-12") and not boundary):
                raise ArithmeticError((name, values, component, dx))
            cols = [name, *values, component, "-", float(o), float(scale), 64,
                    "-" if unavailable else xv]
            rows.append("\t".join(map(str, cols)))
        return rows

    def build(typ: str) -> list[str]:
        """Build rounded-input rows over the prescribed state grid."""
        def rounded(v: float | Num) -> float:
            return float(np.float32(v)) if typ == "f32" else float(v)

        rows = []
        for name, (arg, _) in FUNCTIONS.items():
            pressures = PRESSURES.get(name, (0,))
            states = itertools.product(
                map(rounded, (0, 10, 35.16504, 40)),
                map(rounded, (-1, 5, 20, 30)), pressures,
            )
            for sa, t, p in states:
                a = rounded(F.energy_fn(
                    "enthalpy_t", mp.mpf(sa),
                    F.t_from_ct(mp.mpf(sa), mp.mpf(t), mp.mpf(p)), mp.mpf(p),
                )) if arg == "h" else t
                rows += value_rows(name, (sa, a, p))
            cases = [(v, 10, 0, "sa") for v in (-1, float("nan"), float("inf"))]
            cases += [(35, v, 0, arg) for v in (float("nan"), float("inf"), -float("inf"))]
            if name in PRESSURES:
                cases += [(35, 10, v, "p") for v in (-1, float("nan"), float("inf"))]
            rows += ["\t".join(map(str, [name, rounded(s), rounded(v), rounded(p), 0,
                                       "InvalidInput:" + bad, *["-"] * 4]))
                     for s, v, p, bad in cases]
        return rows

    # Use the precision context so it is restored when generation returns.
    with mp.workdps(60):
        write_data = [(typ, build(typ)) for typ in ("f64", "f32")]
    for typ, rows in write_data:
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
