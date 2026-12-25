Plan: add 5 missing MATLAB functions (ct_first_derivatives, ct_first_derivatives_wrt_t, ct_freezing_first_derivatives, melting_ice_into_seawater, pt_first_derivatives) plus coverage test.
Why: docs say every function in every language; MATLAB lacks these 5.
First: read AGENTS.md, matlab/ layout, git log/status.
- 08:47:18 state: wrappers, gen_mex, tests, docs/matlab.md, CHANGELOG already on branch HEAD. Next: gen_mex --check, build mex, run octave tests for matlab.
- 08:47:59 mex rebuilt; octave run_tests: 1 failure, finding it
- 2026-12-25T14:49:18Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-bd2d654ba47f4baa8d8555c4f002a4b2.md.
- 08:49:58 test_replay fixed (replayed list); committed by launcher snapshot. Next: docs check, then final.
- 08:50:08 LAST: 5 plain functions bound and octave tests pass (test_coverage, test_shapes, test_derivs_replay, test_replay 2/2). OPEN: uncertainty _u forms (5: ct_first_derivatives_u, ct_first_derivatives_wrt_t_u, pt_first_derivatives_u, melting_ice_into_seawater_u, ct_freezing_first_derivatives_u) not bound in MATLAB; functions.md not updated. PARTIAL.
