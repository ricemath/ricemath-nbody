# Worker notes

- Plan: no hybrid integrator exists in src/ (only changeover weight, Kepler drift, Wisdom-Holman). Add src/hybrid.rs with two methods (c99 changeover split, dll98 recursive timesteps).
- No root re-export and no spec: that would force changes to bindings and user pages (out of scope). Tests: tests/hybrid.rs with mpmath references (tools/oracle/gen_hybrid.py).
- 1: writing module and generator; next tests.
