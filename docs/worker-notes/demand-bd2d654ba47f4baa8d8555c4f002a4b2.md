Plan: add 5 missing MATLAB functions (ct_first_derivatives, ct_first_derivatives_wrt_t, ct_freezing_first_derivatives, melting_ice_into_seawater, pt_first_derivatives) plus coverage test.
Why: docs say every function in every language; MATLAB lacks these 5.
First: read AGENTS.md, matlab/ layout, git log/status.
- 08:47:18 state: wrappers, gen_mex, tests, docs/matlab.md, CHANGELOG already on branch HEAD. Next: gen_mex --check, build mex, run octave tests for matlab.
- 08:47:59 mex rebuilt; octave run_tests: 1 failure, finding it
