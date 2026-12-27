# Batch benchmarks

Measured on an Intel Xeon E5-2699 v4 processor (Broadwell family, x86-64).
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
The SIMD run selected `avx2`. ARM64 NEON was not timed.
These are local measurements. Other processors and inputs can give other times.

Each value is the median of five samples, in nanoseconds per element.
Each sample processes 2,000,000 elements. Each path has one warm-up call.
Setup and allocation are outside the timed loops. Outputs pass through `black_box`.
The scalar loop writes the scalar results to the same output layout as the batch call.
The inputs vary across 101 radii in the open transition interval.
The pair inputs have finite masses, nonzero positions and bound orbits.
Both float types use the same inputs, rounded to their type.

| Function | Type | Elements | Scalar loop ns/element | Scalar batch ns/element | SIMD batch ns/element |
|---|---|---|---|---|---|
| `changeover_weight_batch` | f32 | 64 | 17.046 | 17.449 | 10.101 |
| `changeover_weight_derivative_batch` | f32 | 64 | 20.136 | 16.076 | 10.866 |
| `pair_semi_major_axis_batch` | f32 | 64 | 22.326 | 24.969 | 7.943 |
| `changeover_weight_batch` | f32 | 1000 | 18.152 | 16.748 | 9.970 |
| `changeover_weight_derivative_batch` | f32 | 1000 | 21.116 | 16.226 | 10.343 |
| `pair_semi_major_axis_batch` | f32 | 1000 | 20.736 | 23.124 | 6.504 |
| `changeover_weight_batch` | f32 | 100000 | 15.967 | 16.601 | 10.095 |
| `changeover_weight_derivative_batch` | f32 | 100000 | 22.696 | 16.718 | 11.604 |
| `pair_semi_major_axis_batch` | f32 | 100000 | 22.473 | 24.996 | 7.029 |
| `changeover_weight_batch` | f64 | 64 | 16.265 | 26.060 | 10.341 |
| `changeover_weight_derivative_batch` | f64 | 64 | 19.792 | 16.140 | 12.822 |
| `pair_semi_major_axis_batch` | f64 | 64 | 27.439 | 27.665 | 6.920 |
| `changeover_weight_batch` | f64 | 1000 | 15.798 | 15.615 | 9.819 |
| `changeover_weight_derivative_batch` | f64 | 1000 | 22.236 | 18.630 | 14.128 |
| `pair_semi_major_axis_batch` | f64 | 1000 | 27.418 | 31.369 | 6.604 |
| `changeover_weight_batch` | f64 | 100000 | 15.576 | 16.726 | 10.261 |
| `changeover_weight_derivative_batch` | f64 | 100000 | 21.742 | 19.963 | 10.679 |
| `pair_semi_major_axis_batch` | f64 | 100000 | 25.209 | 28.029 | 6.546 |

The SIMD batch is faster than the scalar batch and the scalar loop in all 18 rows of this run.
It takes about 0.4 to 0.7 times the time of the scalar batch kernel for the two changeover functions
and about 0.2 to 0.25 times for `pair_semi_major_axis_batch`. All three kernels keep their AVX2 path.

Cause of the old result: each lane went through `T::from_f64(x.to_f64())`, arrays passed by value
and a check of its own before and after the arithmetic, and the AVX2 function was called once for
each group of lanes. Now each kernel is one `#[target_feature(enable = "avx2")]` function with the
whole loop inside it. It loads the input slices directly for `f32` and for `f64`, checks a full
group with vector compares and a mask, and calls the scalar function only for a lane that is not valid
or has a non-finite result. The result bits equal the scalar function: no fused multiply-add and the same order of sums.
The table below gives the SIMD column before and after the change (the same machine and commands; the old column is the old table).

| Function | Type | Elements | SIMD batch before (ns/element) | SIMD batch after (ns/element) |
|---|---|---|---|---|
| changeover_weight_batch | f32 | 64 | 94.648 | 10.101 |
| changeover_weight_derivative_batch | f32 | 64 | 110.238 | 10.866 |
| pair_semi_major_axis_batch | f32 | 64 | 104.809 | 7.943 |
| changeover_weight_batch | f32 | 1000 | 84.018 | 9.970 |
| changeover_weight_derivative_batch | f32 | 1000 | 94.713 | 10.343 |
| pair_semi_major_axis_batch | f32 | 1000 | 113.500 | 6.504 |
| changeover_weight_batch | f32 | 100000 | 90.283 | 10.095 |
| changeover_weight_derivative_batch | f32 | 100000 | 89.201 | 11.604 |
| pair_semi_major_axis_batch | f32 | 100000 | 129.514 | 7.029 |
| changeover_weight_batch | f64 | 64 | 55.021 | 10.341 |
| changeover_weight_derivative_batch | f64 | 64 | 65.721 | 12.822 |
| pair_semi_major_axis_batch | f64 | 64 | 78.388 | 6.920 |
| changeover_weight_batch | f64 | 1000 | 47.334 | 9.819 |
| changeover_weight_derivative_batch | f64 | 1000 | 58.097 | 14.128 |
| pair_semi_major_axis_batch | f64 | 1000 | 79.466 | 6.604 |
| changeover_weight_batch | f64 | 100000 | 51.922 | 10.261 |
| changeover_weight_derivative_batch | f64 | 100000 | 59.356 | 10.679 |
| pair_semi_major_axis_batch | f64 | 100000 | 87.764 | 6.546 |

The feature is off by default. Other processors can give other times; measure your inputs.

To repeat, run these commands from the repository root:

```sh
rustc --version
lscpu
nice -n 10 env RICEMATH_NBODY_FORCE_SCALAR=1 cargo test --offline --locked -j 2 --release --bench batch --features simd -- --ignored --nocapture
nice -n 10 env -u RICEMATH_NBODY_FORCE_SCALAR cargo test --offline --locked -j 2 --release --bench batch --features simd -- --ignored --nocapture
```

The benchmark uses the stable Rust test harness. It needs no new dependency.
Each output row gives the function, type, count, scalar loop time, batch time and kernel name.
Use the first run for the scalar loop and scalar batch columns.
Use the batch time from the second run for the SIMD batch column.
Check that its kernel name is `avx2` or `neon`. A `scalar` name means SIMD was not available.
The environment switch acts at build time. Cargo rebuilds when it changes.
On ARM64 the same command selects NEON. No global target CPU flag is needed.

The gate runs the two document checks in `benches/batch.rs`.
It skips the timing test. To check the documents alone, run:

```sh
nice -n 10 cargo test --offline --locked -j 2 --bench batch
```

## Four pairs at once in `accelerations` (hand timing, not in the batch table)

This test times the direct pair sum of [`accelerations`] in `f64` with 100 and 1,000 bodies.
Method: `cargo test --offline --locked -j 2 --release --test gravity_four_pairs -- --ignored --nocapture`.
Each sample runs three calls; the value is the median of five samples, in nanoseconds per pair.
The inputs are the same for both codes; the old code is a copy of the pair loop before the change.

| Bodies | Old pair loop ns/pair | Four-pair blocked loop ns/pair |
|---|---|---|
| 100 | 11.5 to 16.4 | 14.8 to 25.5 |
| 1000 | 15.0 to 16.4 | 19.3 to 25.0 |

The four-pair version was slower in every run on this machine, so it is not in the library.
The result bits of the two codes were equal in the tests of `tests/gravity_four_pairs.rs`.

## Plain call baseline

Library version 0.1.2, source head `97543876`; rustc 1.100.1
(20ddd0171 2026-11-25), release profile, default features.
No library source changes were made for this measurement.

These three calls match the existing batch benchmark candidates. The repository
has no caller usage counts; this selection represents the frequently repeated
scalar kernels, rather than a measured popularity ranking.

| Plain function | f32 ns/call | f64 ns/call |
|---|---|---|
| changeover_weight | 16.096 | 16.860 |
| changeover_weight_derivative | 16.915 | 19.292 |
| pair_semi_major_axis | 22.597 | 27.293 |

Each number is the median of five samples of 1,010,000 calls. Before timing,
each function gets 101 warm-up calls. Setup and allocation are outside the
timed region. Radius inputs cycle across 101 points from 0.15 to 0.95,
with r_crit = 1 for the changeover calls. The pair call uses mu = 1,
dr = [radius, 1, 0] and dv = [0, 0.3, 0.1]. Inputs are rounded to each float
type. Arguments and results pass through `black_box`. Each call checks its
Result; the reported time includes that check and loop overhead. Error paths
and uncertainty propagation are not timed. These local timings vary with load,
compiler and processor; they are a baseline rather than a speed guarantee.

Repeat with the stable test harness, without an added dependency:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --bench plain_calls -- --ignored --nocapture
```

The timing test is ignored in ordinary checks. The gate compiles it with clippy
and runs its harness without the timing test.
