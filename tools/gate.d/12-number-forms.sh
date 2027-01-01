step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_number_forms.py --check
python3 -I tools/gen_wasm_number_forms.py --check
node --test wasm/tests/number-forms.mjs target/wasm/ricemath_nbody_wasm.wasm
tsc --noEmit --strict --target ES2022 --module NodeNext wasm/tests/number-forms-types.ts
