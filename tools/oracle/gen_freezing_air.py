"""Write tests/data/freezing_air.tsv and freezing_air_f32.tsv: air-saturated freezing temperature.

Route O: mpmath at 60 digits. The air-free freezing temperature comes from the independent
definitions in formulas.py. The air effect is the straight line in Absolute Salinity through the two
values of the TEOS-10 manual section 3.33 (2.4 mK at SA = 0, 1.9 mK at SA = 35.16504 g/kg),
times the saturation fraction. The gsw package has no matching model, so there is no route X value.
"""

from __future__ import annotations

import argparse
import importlib.util
import pathlib
import platform
import struct
from typing import Any

import mpmath as mp

# The mpmath context exposes its numeric constructor dynamically.
Num = Any

HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("formulas", HERE / "formulas.py")
assert SPEC is not None
assert SPEC.loader is not None
F = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(F)


FLOOR = mp.mpf(10)  # K: the air-free root has Gibbs cancellation error near 1e-14 K


def lowering(sa: Num) -> Num:
    """Return the air lowering in K at saturation 1: the line through the two stated values."""
    pure, standard, sso = mp.mpf("0.0024"), mp.mpf("0.0019"), mp.mpf("35.16504")
    return pure + (standard - pure) * sa / sso


def oracle(name: str, sa: Num, p: Num, frac: Num) -> Num:
    """Return the in-situ or Conservative freezing temperature with air saturation `frac`."""
    t = F.t_freezing(sa, p) - frac * lowering(sa)
    return t if name == "t_freezing_air" else F.ct_from_t(sa, t, p)


def scale_of(name: str, sa: float, p: float, frac: float) -> Num:
    """Return |o| + sum |a do/da| by perturbation 1e-20 (PLAN C9)."""
    a = [mp.mpf(sa), mp.mpf(p), mp.mpf(frac)]
    o = oracle(name, *a)
    total = abs(o) + FLOOR
    h = mp.mpf("1e-20")
    for i in range(3):
        if a[i] == 0:
            continue
        b = a.copy()
        b[i] = a[i] * (1 + h)
        total += abs(oracle(name, *b) - o) / h
    return total


def rnd(v: float, typ: str) -> float:
    """Round to float32 for the f32 file."""
    return struct.unpack("f", struct.pack("f", v))[0] if typ == "f32" else v


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(60):
        for typ in ("f64", "f32"):
            rows = []
            for name in ("t_freezing_air", "ct_freezing_air"):
                for sa in (0.0, 10.0, 35.16504, 40.0):
                    for p in (0.0, 1000.0, 5000.0):
                        for frac in (0.0, 0.25, 0.5, 1.0):
                            v = [rnd(x, typ) for x in (sa, p, frac)]
                            o = oracle(name, *map(mp.mpf, v))
                            scale = mp.nstr(scale_of(name, *v), 8)
                            cols = [name, *v, "-", mp.nstr(o, 25), scale, 32]
                            rows.append("\t".join(map(str, cols)))
                bad = [(-1.0, 0.0, 0.5, "sa"), (float("nan"), 0.0, 0.5, "sa"),
                       (35.0, -1.0, 0.5, "p"), (35.0, float("inf"), 0.5, "p"),
                       (35.0, 0.0, -0.1, "saturation_fraction"),
                       (35.0, 0.0, 1.1, "saturation_fraction"),
                       (35.0, 0.0, float("nan"), "saturation_fraction")]
                rows += ["\t".join(map(str, [name, *(rnd(x, typ) for x in b[:3]),
                                          "InvalidInput:" + b[3], "-", "-", "-"])) for b in bad]
            gen = f"# generator: tools/oracle/gen_freezing_air.py v1; date {args.date}; "
            gen += f"python {platform.python_version()}; mpmath {mp.__version__}"
            h2 = f"# {typ}; precision 60 digits; inputs rounded to {typ} first; "
            h2 += "no gsw route (no matching model)"
            h3 = "# O: |y-o| <= k eps scale; scale = 10 + |o| + sum |a do/da| "
            h3 += "by perturbation 1e-20 (the 10 K floor covers the Gibbs "
            h3 += "cancellation of the air-free root, about 1e-14 K); "
            h3 += "k = 32"
            h4 = "# air lowering: line through 2.4 mK at SA 0 and 1.9 mK at SA 35.16504, "
            h4 += "times fraction; TEOS-10 manual section 3.33"
            header = [
                gen,
                h2,
                h3,
                h4,
                "function\tsa\tp\tsaturation_fraction\terror\to\tscale\tk",
            ]
            suffix = "_f32" if typ == "f32" else ""
            out = HERE.parent.parent / "tests" / "data" / f"freezing_air{suffix}.tsv"
            out.write_text("\n".join(header + rows) + "\n")
            print(f"{typ}: {len(rows)} rows")
