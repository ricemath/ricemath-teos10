# Worker notes: TEOS10-R-PAGE-INSTALLS-AND-ITS-EXAMPLES-RUN

- Plan: (1) change r/src/Makevars to link the static lib lib*_capi.a then -ldl -lpthread -lm, dropping -rpath.
- (2) add r/tests/testthat/test-readme-examples.R that runs the R examples of r/README.md in order in a new env.
- Check gate lines in tools/gate.sh that name the shared library for R; update only if they name it.
