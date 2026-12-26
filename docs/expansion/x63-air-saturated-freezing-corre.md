# X63: air-saturated freezing correction

Task TEOS10-X63-AIR-SATURATED-FREEZING-CORRE-RS. Result of the search and the decision.

## Search of the head

Search of `src/` for the air-saturated freezing correction (`air`, `saturat`, `freezing`):

| Function named by the plan | Status at the head | Where |
|---|---|---|
| `t_freezing(sa, p)` (in-situ freezing temperature, air-free) | already present | `src/freezing.rs:245` |
| `ct_freezing(sa, p)` (Conservative freezing temperature, air-free) | already present | `src/freezing.rs` (after `t_freezing`) |
| air-saturated freezing temperature (any name) | not present | no hit in `src/` |

The module doc of `src/freezing.rs` (lines 31 and 218, 275) states that the air-saturation term
is not in 0.1 and that the freezing point is air-free.

## Decision: left out, with reasons

Built: nothing new. Already present: `t_freezing`, `ct_freezing`. Left out: the air-saturated
freezing correction (`saturation_fraction` other than 0).

Reasons, each checked:

1. Recorded decision. `PLAN.md` adjustment 3 (2026-12-01) says the freezing temperature is of
   air-free seawater and that "the air-saturated correction is later". The "Later, not in 0.1"
   list in `PLAN.md` also names "air-saturated freezing". The owner has deferred the row; this
   task is not a 0.1 row.
2. No source text on this machine. The correction needs the published air-solubility
   coefficients of the TEOS-10 manual and of the paper it cites. This run is offline and no such
   source is in `docs/sources/` or `PROVENANCE.md`. `AGENTS.md` section 4 forbids writing a
   locator, and section 2 of the denylist forbids reading GSW-C. Coefficients written from memory
   would be unverified, so none were written.
3. No independent reference values. The task requires reference values from mpmath or a published
   table with its source. No such table is on the machine, and no fixture may be typed by hand
   (`AGENTS.md` section 2). Without them a new function could not meet the test rule.

## What a later task needs

- The source (paper or TEOS-10 manual section) added to `PROVENANCE.md` with its licence, and
  its text placed under `docs/sources/` by a fetch request, so the locator can be read.
- The air-saturation term added to the generator in `tools/oracle/`, so the reference values come
  from mpmath and not from the crate.
- A new row that adds the function beside `t_freezing` and `ct_freezing` in `src/freezing.rs`,
  with a spec in `spec/` and the tests named in the spec.

No change was made to `src/`, `tests/`, `tools/` or `PLAN.md`.

Worker line (TEOS10-X63-AIR-SATURATED-FREEZING-CORRE-C): nothing built for this part. No C ABI or wasm/TypeScript export was added, because the air-saturated correction is not in the head and has no source on this machine.
Worker line (TEOS10-X63-AIR-SATURATED-FREEZING-CORRE-GO): nothing built for this part. No Go function was added, because the expansion note lists nothing built and the air-saturated correction is not in the head.

Python (ctypes and pyo3) for this part: nothing built, so no Python binding is added; the air-saturated freezing correction is not in the head.

Worker line (TEOS10-X63-AIR-SATURATED-FREEZING-CORRE-MLXL): nothing built for this part. No MATLAB/Octave or Office.js (Excel) function was added, because the air-saturated freezing correction is not in the head and has no source on this machine.

Worker line (TEOS10-X63-AIR-SATURATED-FREEZING-CORRE-ADAPL): nothing built for this part. No Ada subprogram or Perl binding was added, because the air-saturated correction is not in the head and has no source on this machine.

## Update 2026-12-22 (task TEOS10-AIR-SATURATED-FREEZING-RS): built in Rust

The source is now at `https://www.teos-10.org/pubs/TEOS-10_Manual.pdf` (see `PROVENANCE.md`). Section 3.33
(printed pages 53 to 54) states the air lowering of the freezing point: about 2.4 mK for pure water
and about 1.9 mK at SA = 35.16504 g/kg. The Rust crate uses a straight line in SA through these two
values, times the saturation fraction. The earlier "left out" decision above is replaced for Rust.

New signatures (module `freezing_air`, also at the crate root; later tasks for other languages read these):

```text
pub fn t_freezing_air<T: Float>(sa: T, p: T, saturation_fraction: T) -> Result<T, Error>
pub fn ct_freezing_air<T: Float>(sa: T, p: T, saturation_fraction: T) -> Result<T, Error>
```

Units: `sa` g/kg, `p` sea dbar, `saturation_fraction` 0 to 1; result degrees C. Errors: `InvalidInput`
naming `sa`, `p` or `saturation_fraction`. Fraction 0 returns `t_freezing` and `ct_freezing` bit for bit.

Left out, with the reason:

- A published air-solubility model with a pressure term: the manual states only the two values at the
  surface, so the lowering has no pressure dependence.
- gsw route X values: the gsw package has no model that matches this straight line; the spec route X is
  the two stated values.
- `capi/` and every other language folder: later tasks.

## Language update 2026-12-22

The two Rust functions now have C exports (f64/f32), Java overloads, Python ctypes and pyo3 bindings, Perl bindings, and generated MATLAB/Octave calls. Their tests read `tests/data/freezing_air.tsv` and `freezing_air_f32.tsv` in place.

Fortran (module generated from the C header, test `fortran/test/freezing_air.f90`) and COBOL (dispatch list and test `cobol/tests/freezing_air.cob`) have both functions now. `turner_profile` is already in Fortran; in COBOL it is a call of `rm_teos10_turner_profile` by the C ABI (arrays by reference), with no COBOL test yet.

## Language update 2026-12-23

Native Go now has `TFreezingAir` and `CtFreezingAir` (`go/freezing_air.go`); its test reads `tests/data/freezing_air.tsv` and `freezing_air_f32.tsv` in place.

Remaining language work: R, native Ada, WebAssembly/JavaScript, and Office.js Excel. These remain continuation work; earlier exclusions above describe the older head. No pressure-dependent air model is added.

Worker line (TEOS10-LANG-REST-XLL): the Excel XLL now has `TEOS10.T_FREEZING_AIR` and `TEOS10.CT_FREEZING_AIR`, calling `rm_teos10_t_freezing_air` and `rm_teos10_ct_freezing_air`. The harness compares them with `tests/data/freezing_air.tsv` and tests a fraction outside 0 to 1.

R (r/): `t_freezing_air` and `ct_freezing_air` (and `_f32`) are exported, with help in `r/man/seawater.Rd` and a test in `r/tests/testthat/test-functions.R` that reads `tests/data/freezing_air.tsv` in place. Python, Perl and R now all have both functions.
