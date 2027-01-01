step "WebAssembly: number forms and conversion boundaries"
node --test wasm/tests/number-forms.mjs target/wasm/ricemath_nbody_wasm.wasm
tsc --noEmit --strict --target ES2022 --module NodeNext wasm/tests/number-forms-types.ts
