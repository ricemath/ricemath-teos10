"""Write tests/data/geo_frazil.tsv: dynamic height, Coriolis and frazil reference values.

Run from the repository root with a Python that has mpmath:

    nice -n 10 python3 -I tools/oracle/gen_geo_frazil.py --date YYYY-MM-DD

mpmath at 60 digits from formulas.py (read only); no call of the code under test and no gsw.
Columns: function, then the arguments and the results. The frazil rows start from a chosen
final state (sa, w_ih), so the bulk inputs are forward sums and need no inverse. The ratios are
numerical derivatives of the constant-entropy curve. The profile columns are sa, ct, p, the
dynamic height relative to p_ref and the Montgomery streamfunction, level by level.
"""

from __future__ import annotations

import argparse
import importlib.util
import itertools
import pathlib
from typing import TYPE_CHECKING

import mpmath as mp

if TYPE_CHECKING:
    from types import ModuleType

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parent.parent / "tests" / "data" / "geo_frazil.tsv"


def load() -> ModuleType:
    """Load formulas.py by its path (python3 -I does not add the folder)."""
    spec = importlib.util.spec_from_file_location("formulas", HERE / "formulas.py")
    if spec is None or spec.loader is None:
        msg = "cannot load formulas"
        raise ImportError(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F = load()
mpf = mp.mpf
PROFILE = (("35.7", "22", "0"), ("35.5", "14", "250"), ("35.0", "7", "800"),
           ("34.9", "3", "2000"))
P_REF = "1000"
STATES = (("35", "10", "0.01"), ("34", "500", "0.05"), ("20", "2000", "0.2"),
          ("40", "1000", "0.001"), ("5", "100", "0.1"))


def anomaly(sa: mp.mpf, ct: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return the specific volume anomaly from SA = SSO, CT = 0."""
    def vol(s: mp.mpf, c: mp.mpf) -> mp.mpf:
        return F.gibbs((0, 0, 1), s, F.t_from_ct(s, c, p), p, "p")

    return vol(sa, ct) - vol(F.const("SSO"), mpf(0))


def profile_rows() -> list:
    """Return the rows of the trapezoidal dynamic height and Montgomery streamfunction."""
    levels = [tuple(mpf(v) for v in level) for level in PROFILE]
    delta = [anomaly(*level) for level in levels]
    p = [level[2] for level in levels]
    p_ref = mpf(P_REF)

    def linear(x: mp.mpf) -> mp.mpf:
        i = next(i for i in range(len(p) - 1) if p[i] <= x <= p[i + 1])
        return delta[i] + (delta[i + 1] - delta[i]) * (x - p[i]) / (p[i + 1] - p[i])

    rows = []
    for level, d, pi in zip(levels, delta, p, strict=True):
        lo, hi = sorted((p_ref, pi))
        knots = [lo, *[x for x in p if lo < x < hi], hi]
        area = sum((linear(a) + linear(b)) / 2 * (b - a) for a, b in itertools.pairwise(knots))
        height = -area * 10000 * (1 if pi >= p_ref else -1)
        rows.append(("geo_strf_dyn_height_trapz", *level, height, pi * 10000 * d + height))
    return rows


def state(sa: mp.mpf, p: mp.mpf) -> tuple:
    """Return CT, h and potential enthalpy of seawater and ice at freezing."""
    t = F.t_freezing(sa, p)
    ct = F.ct_freezing(sa, p)
    big = F.const("T0") + t
    h = F.energy_fn("enthalpy_t", sa, t, p)
    h_ih = F.gibbs_ice(0, 0, t, p, "a") - big * F.gibbs_ice(1, 0, t, p, "b")
    entropy_ih = -F.gibbs_ice(1, 0, t, p, "c")
    pt0 = mp.findroot(lambda x: -F.gibbs_ice(1, 0, x, 0, "d") - entropy_ih, t)
    pot_ih = F.gibbs_ice(0, 0, pt0, 0, "e") - (F.const("T0") + pt0) * F.gibbs_ice(
        1, 0, pt0, 0, "f")
    return ct, h, h_ih, pot_ih


def ratios(sa: mp.mpf, p: mp.mpf, w: mp.mpf) -> tuple:
    """Return dSA/dCT, dSA/dP and dCT/dP along the curve of constant entropy and salt."""
    salt = (1 - w) * sa

    def entropy(s: mp.mpf, q: mp.mpf) -> mp.mpf:
        t = F.t_freezing(s, q)
        ice = -F.gibbs_ice(1, 0, t, q, "g")
        return (salt / s) * -F.gibbs((0, 1, 0), s, t, q, "t") + (1 - salt / s) * ice

    step = mpf("1e-8")
    d_s = (entropy(sa + step, p) - entropy(sa - step, p)) / (2 * step)
    d_q = (entropy(sa, p + step) - entropy(sa, p - step)) / (2 * step) / 10000
    dsa_dp = -d_q / d_s
    ct_s = (F.ct_freezing(sa + step, p) - F.ct_freezing(sa - step, p)) / (2 * step)
    ct_q = (F.ct_freezing(sa, p + step) - F.ct_freezing(sa, p - step)) / (2 * step) / 10000
    dct_dp = ct_s * dsa_dp + ct_q
    return dsa_dp / dct_dp, dsa_dp, dct_dp


def main() -> None:
    """Write the data file."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 60
    rows = profile_rows()
    for lat in ("-60", "10", "45", "90"):
        f = 2 * mpf("7.292115e-5") * mp.sin(mpf(lat) * mp.pi / 180)
        rows.append(("coriolis", mpf(lat), f))
    for values in STATES:
        sa, p, w = (mpf(v) for v in values)
        ct, h, h_ih, pot_ih = state(sa, p)
        bulk = (1 - w) * sa
        h_bulk = (1 - w) * h + w * h_ih
        pot_bulk = (1 - w) * F.const("CP0") * ct + w * pot_ih
        rows.append(("frazil_properties", bulk, h_bulk, p, sa, ct, w))
        rows.append(("frazil_properties_potential", bulk, pot_bulk, p, sa, ct, w))
        rows.append(("frazil_ratios_adiabatic", sa, p, w, *ratios(sa, p, w)))
    head = (f"# tools/oracle/gen_geo_frazil.py; {args.date}; mpmath {mp.__version__}; "
            f"60 digits; p_ref {P_REF}\n")
    body = "".join(
        "\t".join([row[0], *[mp.nstr(v, 20) for v in row[1:]]]) + "\n" for row in rows)
    OUT.write_text(head + body, encoding="utf-8")


if __name__ == "__main__":
    main()
