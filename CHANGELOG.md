# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 in `tools/lint/`).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, the vector
  helpers of `vector` and the kick and drift of `stages`.
- `gravity::accelerations` (direct pair sum, Plummer softening) and `gravity::energy`, with unit tests
  and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 17 functions; fixtures for all 19 functions from an mpmath
  oracle at 60 digits, an independent mpmath route and numpy or scipy values; tolerance factors from a
  float model of the stated operations; fixture and spec checks in the gate.
