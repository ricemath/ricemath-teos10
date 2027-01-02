step "WebAssembly number forms: generated wrappers, types and tests"
python3 -I tools/gen_wasm_forms.py --check
node wasm/tests/number-forms.mjs target/wasm/ricemath_teos10_wasm.wasm
