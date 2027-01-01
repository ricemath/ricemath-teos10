Worker notes, TEOS10-NUMBER-TYPES revision 2.
- Plan: src/number.rs, lib exports and baseline already exist from the prior attempt. The review failed on the README index test (missing ExactNumber row) and gate exit 101.
- Step 1: add README index rows for ExactNumber and Fraction, then run the focused doc_examples test.
- Step 2: run focused cargo tests for number types, then cargo fmt/clippy on changed files; no whole gate.
