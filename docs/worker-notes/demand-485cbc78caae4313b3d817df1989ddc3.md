# demand-485cbc78caae4313b3d817df1989ddc3 worker notes

Post-check fix only: pyright reportArgumentType at python/tests/test_pyo3_wheel.py:49
(None stored in sys.modules to block the pyo3 import). Plan: pass the value through
typing.cast with a comment; same runtime behaviour. Then run pyright, ruff and the focused pytest.
- 2026-12-08T00:15:40Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-485cbc78caae4313b3d817df1989ddc3.md, python/pyrmnbody/__init__.py, python/pyrmnbody/__init__.pyi, python/tests/test_pyo3_wheel.py, wasm/build-npm.sh, wasm/js/README.md, wasm/js/nbody.d.ts, wasm/js/nbody.js, wasm/js/package.json.
- 2026-12-08T00:16:41Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-485cbc78caae4313b3d817df1989ddc3.md, python/pyrmnbody/__init__.py, python/pyrmnbody/__init__.pyi, python/tests/test_pyo3_wheel.py, wasm/build-npm.sh, wasm/js/README.md, wasm/js/nbody.d.ts, wasm/js/nbody.js, wasm/js/package.json.
- 2026-12-08T00:17:41Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-485cbc78caae4313b3d817df1989ddc3.md, python/pyrmnbody/__init__.py, python/pyrmnbody/__init__.pyi, python/tests/test_pyo3_wheel.py, wasm/build-npm.sh, wasm/js/README.md, wasm/js/nbody.d.ts, wasm/js/nbody.js, wasm/js/package.json.
