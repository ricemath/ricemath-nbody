# demand-485cbc78caae4313b3d817df1989ddc3 worker notes

Post-check fix only: pyright reportArgumentType at python/tests/test_pyo3_wheel.py:49
(None stored in sys.modules to block the pyo3 import). Plan: pass the value through
typing.cast with a comment; same runtime behaviour. Then run pyright, ruff and the focused pytest.
