# Changelog

## Unreleased

- Python package `python/` (ctypes over the C library, f64 and f32, fixture replay, thread test and checked example in `docs/python.md`; not published).
- WebAssembly module and private JavaScript wrapper, f64 and f32 calls, fixture replay and checked Node example in `docs/wasm.md` (not published).
- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_nbody.h`, every function in f64 and f32, not published).

## 0.1.0 (not yet published)

- Direct-sum accelerations with Plummer softening and total energy: `accelerations`, `energy`.
- Invariants and center-of-mass frame: `momentum`, `angular_momentum`, `center_of_mass`,
  `to_center_of_mass_frame`.
- Second-order symplectic leapfrog: `leapfrog_kdk`, `leapfrog_dkd`.
- Symplectic compositions: `yoshida4`, `triple_jump6`, `triple_jump8` (orders 4, 6, 8).
- Jacobi coordinates and their inverse: `to_jacobi`, `from_jacobi`.
- Close-encounter detection: `closest_pair`, `linear_closest_approach`.
- Time and length scales: `min_free_fall_time`, `min_crossing_time`, `hill_radius`, `virial_ratio`.
- Root re-exports for all 19 release functions; generic `f32` and `f64`, `no_std`, no allocation,
  no unsafe code, and `libm` as the only dependency.
- Generated oracle fixtures (60-digit mpmath and an independent mpmath route), numpy/scipy checks,
  and property tests; [validation report](docs/validation-report.json) with route O errors for both
  precisions, reproduced and compared by the gate. The README lists its measured maxima.
- Lint standard v1, fixture integrity and spec checks in `tools/gate.sh`.
- Version and citation metadata set to 0.1.0; the owner performs the first publish following
  [the release checklist](docs/release-checklist-0.1.md). `publish = false` remains set.
