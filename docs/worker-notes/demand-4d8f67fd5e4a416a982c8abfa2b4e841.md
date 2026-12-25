Plan: fix matlab line-length findings in test files and the Cargo.toml manifest error, check gate steps for changed files, commit.
- fixed long lines in test_coverage.m
- octave test_coverage PASSES; mh_style checked
- last: test_shapes/test_derivs_replay need the MEX build (ricemath package not on path); not run here. Stopping; ~5 min left.
