# demand-485cbc78 notes
Task: pyrmnbody pyo3 (c). Plan: switch __init__ import to _native_pyo3 if present, parametrize replay over pyo3, maturin pyproject, wheels.yml with maturin-action, gate wheel step, docs.
Why: task packet NBODY-PYTHON-PYO3-PYRMNBODY-3.
- Found prior attempt's work present (init switch, replay param, maturin, wheels.yml, gate step, docs). Running tools/gate.sh to verify.
- 2026-12-07T23:56:34Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-485cbc78caae4313b3d817df1989ddc3.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/nbody.d.ts, wasm/js/nbody.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:57:34Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-485cbc78caae4313b3d817df1989ddc3.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/nbody.d.ts, wasm/js/nbody.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
