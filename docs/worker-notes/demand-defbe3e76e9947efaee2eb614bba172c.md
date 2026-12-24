Plan: add JS uncertain wrapper in wasm/js/teos10.js using wasm exports; d.ts overloads; docs; bdd-less tests as node script/rust (project has no pytest). Start: inspect wasm/ and C ABI _u pilot.
wrote tools/gen_wasm_uncertain.py generating wasm/src/uncertain_exports.rs; next: helper in wasm lib.rs + exports + JS wrapper
