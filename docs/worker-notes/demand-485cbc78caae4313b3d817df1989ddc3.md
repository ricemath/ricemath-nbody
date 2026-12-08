# demand-485cbc78 notes
Fix post-check findings: pyright unresolved _native_pyo3 import and BACKEND attr (add to __init__.pyi, import dynamically),
vulture find_spec (drop Block class, use sys.modules[NAME]=None), FURB109 tuple, bloat funcs 14>12 (reuse load_pyo3 from test_pyo3_errors).
- 2026-12-08T00:09:29Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-485cbc78caae4313b3d817df1989ddc3.md, python/pyrmnbody/__init__.py, python/pyrmnbody/__init__.pyi, python/tests/test_pyo3_wheel.py, wasm/build-npm.sh, wasm/js/README.md, wasm/js/nbody.d.ts, wasm/js/nbody.js, wasm/js/package.json.
