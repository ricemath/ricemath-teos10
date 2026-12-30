# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | float32 rounding of the inputs in the generator |
| gsw (Python, TEOS-10 Gibbs SeaWater toolbox) | 3.6.23 | BSD-3-Clause (package metadata) | documentation only | route X values, run unmodified; called, never read |
| IAPWS-08, IAPWS-09, IAPWS-06 releases; TEOS-10 manual (IOC, SCOR and IAPSO 2010) | as published | standards documents (cite, no text copied) | text | the definitions; not read for the seed (`read: none`), not on the machine of the seed session |
<!-- parts -->

How the coefficients were made: the 41 coefficients of the pure-water polynomial, the 64 coefficients of
the saline part and the constants of the ice Gibbs function were written from memory in the seed session
(`tools/oracle/coefficients.py`). They were then checked against the gsw package: route O with these
coefficients agrees with `gsw.gibbs` (all derivatives up to order 2) and `gsw.gibbs_ice` to about 1e-15
relative on the fixture grid, and every exact gsw function differs from route O by at most 6.3e-16 scale
(fixture header). This is a check by values; no gsw source text was read. A later session that reads the
IAPWS releases should compare the coefficients digit by digit and change the citations to `read: direct`.

The Rust code is written new from the definitions (the Gibbs function, its derivatives, the potential
temperature as the root of the entropy equation, the Conservative Temperature from the potential
enthalpy, the freezing equation of the chemical potentials). No upstream code is ported.

Do not read (owner rule, see `AGENTS.md`): the source of GSW-C (its licence forbids modification) and of
the other GSW toolboxes, Numerical Recipes (any edition, also its code), GSL and any other GPL or LGPL code.
Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of GSW-C, of any GSW toolbox, of
any LGPL or GPL library or of Numerical Recipes while writing this repository; the gsw Python package was
only called for values. Nothing was downloaded.

## Citations

The specs and the README cite these sources. The Read column is the recorded state of reading.

| Source | Used for | Read | Locator |
|---|---|---|---|
| IAPWS-08 seawater release | Saline part of the Gibbs function | none | missing |
| IAPWS-09 supplementary liquid-water release | Pure-water Gibbs polynomial for oceanographic use | none | missing |
| IAPWS-06 ice Ih release | Ice Gibbs function | none | missing |
| IOC, SCOR and IAPSO (2010), *The international thermodynamic equation of seawater – 2010* (TEOS-10 manual) | Thermodynamic definitions | direct, for the places named in docs/bibliography/functions.toml | printed page numbers; read 2026-12-27 from the kept working copy |
| gsw Python package 3.6.23 | Reference values only, run unmodified | none | values only; source not read |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
| The international thermodynamic equation of seawater – 2010: Calculation and use of thermodynamic properties (IOC Manuals and Guides 56), https://www.teos-10.org/pubs/TEOS-10_Manual.pdf, fetched 2026-12-22, sha256 78c7050207abd7b3f758e72cd0b3fab6b9b26e26ca0f5755dea637b39a1d6ae2, not kept: `docs/sources/teos-10-manual.pdf` (not in the published packages) | read 2026-12-22 | copyright UNESCO/IOC, no stated permission; only two stated facts are used, with a citation, and no sentence or table is copied | section 3.33 (printed pages 53 to 54), `read: direct`: air saturation lowers the freezing temperature by about 2.4 mK (pure water) and about 1.9 mK (SA = 35.16504 g/kg); used by `src/freezing_air.rs` |
| https://www.teos-10.org/pubs/TEOS-10_Manual.pdf | 2026-12-26 | 78c7050207abd7b3f758e72cd0b3fab6b9b26e26ca0f5755dea637b39a1d6ae2 | not kept: docs/sources/teos10-manual/TEOS-10_Manual.pdf |
