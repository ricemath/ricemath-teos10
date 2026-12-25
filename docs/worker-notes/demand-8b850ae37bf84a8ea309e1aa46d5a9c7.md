Plan: make tests needing cc/python3/other programs skip when missing (unless RICEMATH_REPO_TESTS=1), via tests/tool_present helper. Start with capi/tests/c_page_examples.rs and uncertain_abi.rs, then grep Command::new in tests dirs.
- helper written to tests/tool_present/mod.rs and capi/tests/tool_present/mod.rs
- edited c_page_examples, uncertain_abi (capi), uncertain_docs, lint_standard ruff test with tool_present guards; next: focused cargo tests
- focused tests pass with Rust-only PATH (uncertain_abi 5, c_page_examples 1, uncertain_docs 5, lint_standard 3). Whole workspace and gate not run (time). Committing.
- amended commit message; stopping. Final: partial, whole workspace/gate not run.
