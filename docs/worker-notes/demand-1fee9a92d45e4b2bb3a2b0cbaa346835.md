Plan: add 5 missing MATLAB functions (ct_first_derivatives, ct_first_derivatives_wrt_t, ct_freezing_first_derivatives, melting_ice_into_seawater, pt_first_derivatives) with tests first, per AGENTS.md.
Why: C header lists them; matlab/ lacks them.
- regen done; test_shapes list replaced; test_coverage.m added; running octave test_coverage
- CHANGELOG done; committing. Open: reference-data compare, docs/matlab.md, functions.md, mex build not run
