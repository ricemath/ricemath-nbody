# demand-485cbc78 notes
Fix post-check findings: pyright unresolved _native_pyo3 import and BACKEND attr (add to __init__.pyi, import dynamically),
vulture find_spec (drop Block class, use sys.modules[NAME]=None), FURB109 tuple, bloat funcs 14>12 (reuse load_pyo3 from test_pyo3_errors).
