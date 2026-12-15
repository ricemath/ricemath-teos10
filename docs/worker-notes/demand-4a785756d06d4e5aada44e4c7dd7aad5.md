Port the energy and ice modules to the existing generic Ada library.
Read the plan, provenance rules, Rust definitions, and Ada test framework first.
Add failing fixture replay and behavior tests before implementing the packages.
Keep changes in ada/ apart from this required work record; run focused tests and the project gate.
Read Rust energy, ice, Newton rules and existing Ada replay; all 18 ice functions are in scope. Extend replay to the two generated ice-property tables, then prove tests fail before packages exist.
