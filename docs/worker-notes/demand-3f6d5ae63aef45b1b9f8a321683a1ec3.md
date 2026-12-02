Implement Python part 2 bindings, exports and typed profile results.
Add tests before implementation; compare results with Rust core bit patterns.
Keep changes within assigned Python files plus this required work record.
Run focused Python checks and the complete project gate.
Read existing factory, error mapping, C ABI and profile pointer rules; empty CodeGraph index required direct reads.
Documented-values test fails on missing ct_from_t as expected; added scalar table, exports, stubs and profile wrapper.
Implemented all new wrappers; building direct Rust bit-value capture and fixing strict Ruff findings before focused tests.
Focused tests pass: 75 cases in 0.18 s; strict Ruff and formatting pass. Running gate and full Python suite next.
Complete: all 24 bindings and f32 twins, typed frozen Profile, exports and core-bit tests; expected hex captured through C as in part 1. Full gate exits 0 with GATE GREEN; 114 Python tests pass in 0.22 s. Only assigned Python files and this required note changed.
