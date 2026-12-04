Plan: add MATLAB part 1 (matlab/, tools/matlab/gen_mex.py, gate steps, AGENTS item 8 text).
Why: owner decision D51 route B; the generator parses capi/include/ricemath_teos10.h.
No Octave and no mkoctfile on this host: the MEX build and the Octave tests cannot run here (steps SKIPPED).
- Wrote generator, mex_core.c (gcc lint clean against a stub mex.h in target/), call.m, tests, gate steps, AGENTS item 9. Running the gate now; Octave tests cannot run here.
- Checked header, gate.sh, fixture_results row format. Next: write generator, mex_core.c, wrappers, tests, gate steps.
