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

| Function                             | Type | Elements | Scalar loop ns/element | Scalar batch ns/element | SIMD batch ns/element |
| ------------------------------------ | ---- | -------- | ---------------------- | ----------------------- | --------------------- |
| `changeover_weight_batch`            | f32  | 64       | 23.155                 | 22.333                  | 94.648                |
| `changeover_weight_derivative_batch` | f32  | 64       | 33.612                 | 19.932                  | 110.238               |
| `pair_semi_major_axis_batch`         | f32  | 64       | 28.424                 | 30.541                  | 104.809               |
| `changeover_weight_batch`            | f32  | 1000     | 18.172                 | 16.037                  | 84.018                |
| `changeover_weight_derivative_batch` | f32  | 1000     | 21.499                 | 18.145                  | 94.713                |
| `pair_semi_major_axis_batch`         | f32  | 1000     | 22.170                 | 22.028                  | 113.500               |
| `changeover_weight_batch`            | f32  | 100000   | 16.669                 | 15.662                  | 90.283                |
| `changeover_weight_derivative_batch` | f32  | 100000   | 18.074                 | 17.261                  | 89.201                |
| `pair_semi_major_axis_batch`         | f32  | 100000   | 22.251                 | 22.053                  | 129.514               |
| `changeover_weight_batch`            | f64  | 64       | 13.340                 | 15.483                  | 55.021                |
| `changeover_weight_derivative_batch` | f64  | 64       | 19.001                 | 17.810                  | 65.721                |
| `pair_semi_major_axis_batch`         | f64  | 64       | 35.393                 | 32.480                  | 78.388                |
| `changeover_weight_batch`            | f64  | 1000     | 14.517                 | 18.917                  | 47.334                |
| `changeover_weight_derivative_batch` | f64  | 1000     | 26.491                 | 16.784                  | 58.097                |
| `pair_semi_major_axis_batch`         | f64  | 1000     | 35.092                 | 36.883                  | 79.466                |
| `changeover_weight_batch`            | f64  | 100000   | 19.056                 | 17.389                  | 51.922                |
| `changeover_weight_derivative_batch` | f64  | 100000   | 20.594                 | 19.539                  | 59.356                |
| `pair_semi_major_axis_batch`         | f64  | 100000   | 32.738                 | 30.049                  | 87.764                |

The SIMD kernel was slower in every measured case.
It took about 2.2 to 5.9 times the time of the scalar batch kernel.
There was no speed gain for these inputs. The gain was less than expected.
The feature is off by default. Measure your inputs before you enable it for speed.
The results still have the same bits as the scalar function for each element.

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
| ------ | --------------------- | ------------------------------ |
| 100    | 11.5 to 16.4          | 14.8 to 25.5                   |
| 1000   | 15.0 to 16.4          | 19.3 to 25.0                   |

The four-pair version was slower in every run on this machine, so it is not in the library.
The result bits of the two codes were equal in the tests of `tests/gravity_four_pairs.rs`.

## Plain call baseline

Library version 0.1.2, source head `97543876`; rustc 1.100.1
(20ddd0171 2026-11-25), release profile, default features.
No library source changes were made for this measurement.

These three calls match the existing batch benchmark candidates. The repository
has no caller usage counts; this selection represents the frequently repeated
scalar kernels, rather than a measured popularity ranking.

| Plain function               | f32 ns/call | f64 ns/call |
| ---------------------------- | ----------- | ----------- |
| changeover_weight            | 16.096      | 16.860      |
| changeover_weight_derivative | 16.915      | 19.292      |
| pair_semi_major_axis         | 22.597      | 27.293      |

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
