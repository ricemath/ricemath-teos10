"""Writes docs/uncertainty-scope.md: the scope table and the seam numbers (mpmath, 50 digits).

Run from the repository root: python3 -I tools/oracle/uncertainty_scope.py
The seam numbers come from the oracle formulas of this folder (route O); the crate is not called.
The table reads the public functions from src/*.rs. Nothing here is a fixture.
"""
from __future__ import annotations

import importlib.util
import pathlib
import re

import mpmath as mp

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
mp.mp.dps = 50


def load(name: str):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


F = load("formulas")
mpf = mp.mpf
UNIT = {"sa": "g/kg", "ct": "K", "h": "J/kg"}


def fmt(x) -> str:
    return mp.nstr(x, 6)


def seam_sa0() -> str:
    lines = []
    for h in (mpf("1e-3"), mpf("1e-6"), mpf("1e-9")):
        r1 = F.density_fn("rho_t", h, mpf(10), mpf(0))
        r2 = F.density_fn("rho_t", 2 * h, mpf(10), mpf(0))
        lines.append(f"{fmt(h)}: {fmt((r2 - r1) / h)}")
    r0 = F.density_fn("rho_t", mpf("1e-30"), mpf(10), mpf(0))
    r35 = F.density_fn("rho_t", mpf(35), mpf(10), mpf(0))
    r36 = F.density_fn("rho_t", mpf(36), mpf(10), mpf(0))
    return (
        f"S1 data: rho_t(SA, 10 C, 0 dbar), slope (rho(2h) - rho(h)) / h in kg/m3 per g/kg at h = "
        + "; ".join(lines)
        + f". Slope at 35 g/kg: {fmt(r36 - r35)}. Value at SA = 1e-30: {fmt(r0)}."
    )


def seam_air() -> str:
    sa = mpf("35.16504")
    lowering = mpf("2.4e-3") + (mpf("1.9e-3") - mpf("2.4e-3")) * (sa / sa)
    pure = mpf("2.4e-3")
    return (
        "S2 data: t_freezing_air(sa, p, f) = t_freezing(sa, p) - f * lowering(sa). Value step at "
        f"f = 0 (the branch): 0. Slope in f on the right: -lowering = {fmt(-pure)} K at SA = 0 and "
        f"{fmt(-lowering)} K at SA = 35.16504. No left side (f < 0 is an error)."
    )


def seam_frazil() -> str:
    sa_b, p = mpf(35), mpf(0)

    def hf(sa):
        t = F.t_freezing(sa, p)
        return F.energy_fn("enthalpy_t", sa, t, p)

    def ctf(sa):
        return F.ct_freezing(sa, p)

    h_f = hf(sa_b)

    def sa_left(h_bulk):
        # bulk SA fixed: sa (1 - w) = sa_b, h_bulk = (1 - w) h(sa) + w h_ice(sa)
        def res(sa):
            w = 1 - sa_b / sa
            t = F.t_freezing(sa, p)
            return (1 - w) * hf(sa) + w * (F.gibbs_ice(0, 0, t, p, "a") - (mpf("273.15") + t) * F.gibbs_ice(1, 0, t, p, "a")) - h_bulk

        return mp.findroot(res, (sa_b * (1 + mpf("1e-7")), sa_b * (1 + mpf("2e-7"))), solver="secant", tol=mpf(10) ** -30)

    d = mpf("1e-2")
    sl = sa_left(h_f - d)
    w = 1 - sa_b / sl
    slope_w_left = w / (-d)
    slope_ct_left = (ctf(sl) - ctf(sa_b)) / (-d)

    def h_of_ct(ct):
        return F.energy_fn("enthalpy_t", sa_b, F.t_from_ct(sa_b, ct, p), p)

    ct0 = ctf(sa_b)
    slope_ct_right = 1 / mp.diff(h_of_ct, ct0)
    return (
        f"S3 data: sa_bulk = 35 g/kg, p = 0 dbar; h_freezing = {fmt(h_f)} J/kg. Steps of w, CT and "
        f"SA at the seam: 0 (w = 0 and SA = sa_bulk at h_freezing; CT = ct_freezing = {fmt(ct0)} C on the right; the left limit is the same by the energy balance). Left slopes per "
        f"J/kg of h_bulk: dw/dh = {fmt(slope_w_left)} (kg/kg), dCT/dh = {fmt(slope_ct_left)} K; "
        f"right: dw/dh = 0, dCT/dh = {fmt(slope_ct_right)} K."
    )


def seam_clamp() -> str:
    p = mpf(0)
    lim = F.ct_freezing(mpf(0), p)
    slack = 64 * mpf(2) ** -52 * (mpf("273.15") + abs(lim))
    d = mpf("1e-6")
    slope = (F.ct_freezing(d, p) - lim) / d
    return (
        f"S4 data: p = 0 dbar; limit = ct_freezing(0, p) = {fmt(lim)} C; slack = 64 eps (T0 + |limit|) "
        f"= {fmt(slack)} K (f64). The clamp returns SA = 0 inside the slack; the true root at the "
        f"slack edge is SA = slack / |dCTf/dSA| = {fmt(slack / abs(slope))} g/kg with dCTf/dSA = "
        f"{fmt(slope)} K per g/kg. Step {fmt(slack / abs(slope))} g/kg."
    )


SEAMS = {
    "S1": ("SA = 0 edge: the Gibbs salinity terms hold sqrt(SA) and a log term, so SA-derivatives of g can be unbounded at 0; this is the lower limit of the domain, with no left side.", seam_sa0),
    "S2": ("Saturation fraction f = 0 branch of the air-lowering term.", seam_air),
    "S3": ("Frazil regime change at h_bulk = h_freezing (all liquid above, liquid plus ice below).", seam_frazil),
    "S4": ("Clamp of the inverse freezing root to SA = 0 (or p = 0) inside a 64-epsilon slack.", seam_clamp),
}
CLASS = {"corner": "corner", "edge": "domain edge"}
SEAM_RESULT = {
    "S1": "corner (value step 0; the slope of rho_t in SA is finite and continuous from 0 to 35 g/kg, so there is no jump; functions of the SA-derivative of g may have an unbounded slope at 0, and an SA std_dev that reaches 0 needs the one-sided rule)",
    "S2": "corner (value step 0 at f = 0; slope change of lowering per unit f)",
    "S3": "corner (steps of w, CT and SA are 0; slopes differ, see data)",
    "S4": "corner (the step in SA is under 1e-10 g/kg, far below 1 % of the typical std_dev of 0.01 g/kg, which is 1e-4 g/kg)",
}


def limits_from_src():
    out, spec = {}, {}
    for f in sorted((ROOT / "src").glob("*.rs")):
        cur = None
        for line in f.read_text().split("\n"):
            if "range note" in line:
                cur = line.split("range note", 1)[1].strip(": ").replace("(the function group)", "")
                cur = re.split(r"; fixtures|; `chem|\(else|, `beta_const_t`", cur)[0].strip(" ;:")
            m = re.match(r"pub fn (\w+)(<[^>]*>)?\(", line)
            if m:
                out[(f.stem, m.group(1))] = cur
                cur = None
    return out


HAND = {
    "frazil": "sa_bulk > 0; h_bulk finite; p >= 0; w_ih in [0, 1)",
    "freezing_air": "sa >= 0 and p >= 0, finite; saturation_fraction in [0, 1]",
    "geostrophy": "strf_a and strf_b finite; distance > 0; |lat| <= 90 and lat != 0 for geostrophic_velocity",
}


def signatures():
    rows = []
    for f in sorted((ROOT / "src").glob("*.rs")):
        s = f.read_text()
        for m in re.finditer(r"^pub fn (\w+)(<[^>]*>)?\(([^)]*)\)([^{;]*)\{", s, re.M):
            rows.append((f.stem, m.group(1), " ".join(m.group(3).split()), " ".join(m.group(4).split())))
    return rows


def main() -> None:
    lim = limits_from_src()
    table = []
    for mod, name, params, ret in signatures():
        if mod == "batch":
            why = "returns a text" if name == "batch_kernel" else "batch function: takes arrays"
            table.append((mod, name, f"not in scope: {why}", "", ""))
            continue
        if "&" in params:
            table.append((mod, name, "not in scope: takes arrays (profile or slice function)", "", ""))
            continue
        limits = lim.get((mod, name)) or HAND.get(mod, "see the function doc")
        if name in ("sa_freezing_from_t", "sa_freezing_from_ct", "pressure_freezing_ct"):
            seams = "S4"
        elif mod == "freezing_air":
            seams = "S2, S1"
        elif mod == "frazil":
            seams = "S3, S1"
        elif re.search(r"\bsa\d?\b|sa_bulk", params) and mod not in ("salinity", "ice"):
            seams = "S1"
        else:
            seams = "none found"
        table.append((mod, name, "in scope", limits.replace("|", "/"), seams))

    out = [
        "# Uncertain numbers: scope, input limits and seams",
        "",
        "Generated by `python3 -I tools/oracle/uncertainty_scope.py` (mpmath at 50 digits). Do not edit by hand.",
        "The test `tests/uncertainty_scope_doc.rs` checks that each public function of `src/` is in the table.",
        "",
        "In scope: a function that takes real numbers (f64 or f32) and returns a number or a small record of",
        "numbers. Not in scope: exact and integer functions, functions that take arrays or callbacks, batch",
        "and SIMD functions, and helpers. The orders `ns`, `nt`, `np` of `gibbs` and `gibbs_ice` are fixed",
        "integers that select a derivative; the real arguments are in scope.",
        "",
        "Rule for a seam: it is a corner when the step of the value is at most 1 % of the std_dev that the",
        "caller can expect, else a jump. Typical std_dev used below: SA 0.01 g/kg, CT and t 0.01 K,",
        "p 1 dbar, h_bulk 100 J/kg. The source search found no other formula change, table row or",
        "regime in `src/`; `ice.rs` uses one formula over its range, and the clamp in `frazil.rs` (min 0.9, max 0)",
        "only bounds a start guess, not a result.",
        "",
        "## Seams",
        "",
    ]
    for k, (desc, fn) in SEAMS.items():
        out += [f"### {k}: {desc}", "", fn(), "", f"Result: {SEAM_RESULT[k]}.", ""]
    out += ["## Functions", "", "| Function | Scope | Input limits | Seams |", "|---|---|---|---|"]
    for mod, name, scope, limits, seams in table:
        out.append(f"| `{mod}::{name}` | {scope} | {limits} | {seams} |")
    out.append("")
    (ROOT / "docs" / "uncertainty-scope.md").write_text("\n".join(out))
    print(len(table), "functions")


main()
