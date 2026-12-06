KEY_TAIL: SVERIF-FIX-1-FREEZING-F64-HIGH-SA
TITLE: Teos10 SVERIF fix 1: bring t_freezing and ct_freezing f64 within 32 eps scale at SA above 40
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md. The ignored test `fresh_freezing_f64` in tests/sverif.rs fails with the code of today: t_freezing(41.99888610839844, 9992.611328125) gives -11.358907804821893, oracle -11.358907804822006. May change: src/freezing.rs, tests/sverif.rs (remove the ignore), the root tolerance or start value of the freezing root only. Pass when: `cargo test --offline --test sverif -- --ignored` shows no ignored test left, `cargo test --offline --test sverif` passes and `tools/gate.sh` exits 0 with last line GATE GREEN.
CRITERIA:
1. Given t_freezing(41.99888610839844, 9992.611328125) in f64, when it is called, then the result is within 32 eps scale of -11.358907804822006.
2. Given ct_freezing(40.57279968261719, 2017.5699462890625) in f64, when it is called, then the result is within 32 eps scale of -3.8605139341340553.
3. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then fresh_freezing_f64 has no `#[ignore]` and passes, and the f32 freezing test still passes.

KEY_TAIL: SVERIF-FIX-2-F32-INTERNAL-ENERGY
TITLE: Teos10 SVERIF fix 2: compute f32 internal_energy_t and enthalpy_t sums in f64 and round once
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (rule D45). internal_energy_t::<f32>(26.194581985473633, 3.4883720874786377, 7955.4677734375) gives 11923.422, oracle 11923.375451521902. May change: src/energy.rs, tests/sverif.rs. No ignored test turns on (grade B). Pass when: `cargo test --offline --test sverif` passes with a new test for this input at 4 eps of the result, and `tools/gate.sh` exits 0 with last line GATE GREEN.
CRITERIA:
1. Given the f32 inputs of F2, when internal_energy_t is called, then the result is within 4 f32 eps of 11923.375451521902 relative.
2. Given the fixtures, when tests/energy.rs runs, then it still passes for f64 and f32.

KEY_TAIL: SVERIF-FIX-3-BINDING-TEST-GAPS
TITLE: Teos10 SVERIF fix 3: replay and name every header function and error kind in the binding tests
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md. capi/tests/replay.rs lacks 31 header functions and the Go cgo and Python tests lack 48 by name; NoConvergence is missing in capi/tests/replay.rs and python/tests. May change: capi/tests/replay.rs, capi/tests/smoke.c, go/cgo/teos10cgo_test.go, python/tests/. Limits: tests only. No ignored test turns on (grade B). Pass when: `tools/gate.sh` exits 0 with last line GATE GREEN.
CRITERIA:
1. Given the header capi/include/ricemath_teos10.h, when capi/tests/replay.rs runs, then every function name of the header is called at least once with the result compared to the Rust function.
2. Given the Go cgo and Python tests, when they run, then each header function is called once with a value compared to the pure Go or Rust result.
3. Given an input that gives NoConvergence, when the C, Go cgo and Python tests run, then the error kind 3 is checked.
