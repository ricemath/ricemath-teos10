# Worker notes: TEOS10-R-PAGE-INSTALLS-AND-ITS-EXAMPLES-RUN

- Plan: (1) change r/src/Makevars to link the static lib lib*_capi.a then -ldl -lpthread -lm, dropping -rpath.
- (2) add r/tests/testthat/test-readme-examples.R that runs the R examples of r/README.md in order in a new env.
- Check gate lines in tools/gate.sh that name the shared library for R; update only if they name it.
- Done: Makevars links the .a; installed .so has no libricemath NEEDED and no rpath.
- Done: test-readme-examples.R written; R install + testthat run: readme examples pass, 0 failed.
- Gate R step does not name the shared library: no gate change. Did not run the whole gate.
- Noted, not changed: README prints uncertain std_dev 0.018953 but the run gives 0.100000; page numbers are not changed by this task.
- Last line: committing now.
