Plan: add JS uncertain wrapper in wasm/js/teos10.js using wasm exports; d.ts overloads; docs; bdd-less tests as node script/rust (project has no pytest). Start: inspect wasm/ and C ABI _u pilot.
wrote tools/gen_wasm_uncertain.py generating wasm/src/uncertain_exports.rs; next: helper in wasm lib.rs + exports + JS wrapper
JS wrapper measured() added in teos10.js; building wasm and testing; next d.ts, tests, docs
tests/uncertain.mjs passes; d.ts overloads done; gate line added; next: docs (wasm/js/README.md, docs/wasm.md), cargo test wasm, tsc lint, prettier/eslint
docs+tests done; running cargo test/fmt/clippy, tsc, eslint, gate pieces
CHANGELOG done; commit; final checks
