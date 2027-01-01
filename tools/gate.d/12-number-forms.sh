step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_number_forms.py --check
python3 -I tools/gen_python_number_forms.py --check
python3 -I tools/gen_wasm_number_forms.py --check
NBODY_WASM="$PWD/target/wasm/ricemath_nbody_wasm.wasm" node --test wasm/tests/number-forms.mjs
tsc --noEmit --strict --target ES2022 --module NodeNext wasm/tests/number-forms-types.ts
