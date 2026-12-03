I will compare the existing lint standard with the work packet and close any gaps.
I will preserve numerical behavior, fixtures, dependencies, and the existing plan.
I will validate checker self-tests, targeted lint checks, and the declared project gate.
The lint standard is largely implemented; added a regression test for the shared Ruff text, which currently contains a package-specific deviation. The initial gate is running.
The new Rust test failed on the extra shared Ruff settings as intended. Moved the existing bindings exception into ruff-python.toml and kept the package gate checks using it; checking marker accounting edge cases next.
