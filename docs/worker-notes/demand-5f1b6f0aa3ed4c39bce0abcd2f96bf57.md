Plan: add oracle generators (Decimal-60) for 17 closed-form functions to fresh_points.py, regenerate tsv, add replay in tests/sverif.rs. Keep ignored F3 test (integrators remain).
Read all function semantics; writing generators in fresh_points.py (separate Lcg so old rows stay), then Rust replay.
generator written, tsv regenerated; next Rust replay
