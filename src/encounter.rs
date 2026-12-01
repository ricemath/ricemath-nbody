//! Checks for close encounters: the closest pair of bodies, and the closest approach of two
//! bodies that move on straight lines over one step.
//!
//! Status: planned. Row `CLOSE-ENCOUNTER-CHECKS` writes this module and its test file
//! `tests/encounter.rs`, and sets `status: implemented` in `spec/encounter.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn closest_pair<T: Float>(pos: &[[T; 3]]) -> Result<(usize, usize, T), Error>
//! pub fn linear_closest_approach<T: Float>(r1: [T; 3], v1: [T; 3], r2: [T; 3], v2: [T; 3], dt: T) -> Result<[T; 2], Error>
//! ```
//!
//! Inputs, checked first in this order: `closest_pair`: each part of `pos` finite, then at
//! least 2 bodies (both `crate::error::invalid("pos", ..)`). `linear_closest_approach`: each
//! part of `r1`, `v1`, `r2`, `v2` finite (names `"r1"`, `"v1"`, `"r2"`, `"v2"`), then `dt`
//! finite and at least 0 (`"dt"`).
//!
//! Method (design point N10 of `PLAN.md`; the fixtures were measured with this operation
//! order; `dot`, `sub`, `cross` of `crate::vector`):
//!
//! 1. `closest_pair`: over the pairs `(i, j > i)` in order, `d = sub(pos[j], pos[i])`,
//!    `d2 = dot(d, d)`; keep the first pair with the smallest `d2` (a later pair replaces it
//!    only when its `d2` is smaller). Returns `(i, j, sqrt(d2))` with `i < j`.
//! 2. `linear_closest_approach`: `dr = sub(r2, r1)`, `dv = sub(v2, v1)`, `w = dot(dv, dv)`.
//!    `t = 0` when `w == 0` (test with `!(w > 0)`); else `t = -dot(dr, dv) / w`, then `t = 0`
//!    when `t < 0` and `t = dt` when `t > dt`. When `0 < t < dt`: `x = cross(dr, dv)` and
//!    `d = sqrt(dot(x, x)) / sqrt(w)` (no cancellation for a near miss); else
//!    `p = dr + t dv` (each part `dr[c] + t * dv[c]`) and `d = sqrt(dot(p, p))`. A `t` or `d`
//!    that is not finite gives `Error::NoValue`. Returns `[t, d]`: the time in `[0, dt]` and
//!    the smallest distance.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`. `closest_pair`: system
//! positions, result vector `[i, j, d]` (the test converts `i` and `j` with `u16::try_from`
//! and `T::from`). `linear_closest_approach`: no system; `args` = the 13 numbers `r1, v1, r2,
//! v2, dt` (`tests/common/mod.rs`, `vec3`); result vector `[t, d]`.
