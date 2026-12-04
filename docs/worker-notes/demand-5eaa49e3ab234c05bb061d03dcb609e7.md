# TEOS10-EXCEL-3 potential, salinity, conservative, ct_props

Add the part-3 Office.js functions in `excel/src/functions.ts` and `excel/tests/part3.test.ts`.
Each function is a thin `call(() => engine().f64.<member>(...))` with JSDoc, matching part 2.
Tests check two valid inputs bit for bit against the wrapper and one Excel error per module.
The wasm wrapper has named members for 17 of the 29 names. The other 12 are not in `wasm/js/teos10.js` or the wasm function table, and exporting them fails `excel/tests/replay.test.ts` because every export must appear in the native wasm results. This row cannot edit `wasm/` or that test.
Next: add the 17 members that the wrapper and the replay harness can prove, then run the Excel tests.
Added those 17 bindings and part3.test.ts. eslint and tsc passed. Building the wasm module next, then the Node tests.
Omitted entropy conversions, CT derivatives, ct_from_enthalpy, and sigma1-4: no wasm member, and exporting them fails the existing replay test.
Node tests passed: part 3 bit checks and module errors, plus dispatch and replay (4553 bound f64 rows). Running tools/gate.sh next.
First gate run died in the lint self-test while copying a live .codegraph shm file. Retrying the full gate.
- 2026-12-04T13:59:23Z launcher: no commit for 61 s; 580 s elapsed. Files changed so far: docs/worker-notes/demand-5eaa49e3ab234c05bb061d03dcb609e7.md.
- 2026-12-04T14:03:27Z launcher: no commit for 60 s; 823 s elapsed. Files changed so far: docs/worker-notes/demand-5eaa49e3ab234c05bb061d03dcb609e7.md, excel/src/functions.ts, excel/tests/part3.test.ts.
- 2026-12-04T14:06:31Z launcher: no commit for 60 s; 1008 s elapsed. Files changed so far: docs/worker-notes/demand-5eaa49e3ab234c05bb061d03dcb609e7.md, excel/src/functions.ts, excel/tests/part3.test.ts.
