Implement the public-function rustdoc section check and enforce it in the project gate.
Preserve the task plan, fixture sources, crate behavior, and existing branch.
First verify missing-section detection, then validate the crate and full gate.
Found existing strict rustdoc gate step and additional public functions missing required sections; added Rust regression tests before implementation.
Regression tests failed before implementation as required. Added the checker and gate call; completed missing headings on 24 public functions without changing behavior.
