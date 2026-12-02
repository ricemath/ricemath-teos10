Fix the replay test type-narrowing findings without changing replay behavior.
Read repository rules and inspect the existing replay loader.
Validate with focused lint and replay checks, then run the project gate.
Reproduced all four pyright findings; replaced two opaque helper checks with explicit pytest.fail guards so optional values narrow correctly.
Pyright now reports zero errors; ruff check and formatting pass. All 122 Python tests passed in 0.57 seconds; the full gate is running.
Completed: full tools/gate.sh exited 0 and ended GATE GREEN. Gate pytest: 122 passed in 0.56 seconds; replay covers 4134 f64 and 4134 f32 rows. No product files changed.
