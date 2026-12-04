# MATLAB and Octave functions

## Status

The MATLAB and Octave functions are not published: no File Exchange upload and no package archive is released.
They call the C library of `capi/` through one MEX gateway (`matlab/src/mex_core.c`) and return the bits
of the Rust core.

## Build with Octave

The gate builds the C library and the MEX file, then runs the Octave tests:

```sh
cargo build --offline --locked --release -p ricemath-nbody-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_nbody_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_nbody_mex.mex
```

Use the functions from the tree with `addpath('matlab/src', 'matlab/generated', 'target/matlab')`.

To make an Octave package, run `addpath('matlab/pkg', 'target/matlab')`, then
`build_pkg('out', 'target/matlab/ricemath_nbody_mex.mex')` and `pkg install -local out/ricemath-nbody-0.1.0.tar.gz`,
then `pkg load ricemath-nbody`. `build_pkg` writes only under its first argument, never into the tree.

## Build with MATLAB

Build the MEX file with `mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_nbody_capi.a`.
The gate does not run this step: it needs a MATLAB licence. Running `checkcode` is an owner step (D54).

## API

Every function is in the package `ricemath.nbody`. Each takes real numeric arrays. A `double` input calls the
`f64` export; a `single` input calls the `_f32` export and the result is `single`.

One output (`out = ricemath.nbody.f(...)`) throws an error with the identifier
`ricemath:nbody:<kind name>` (for example `ricemath:nbody:invalid_input`) and the Rust message.
Two outputs (`[out, err] = ricemath.nbody.f(...)`) never throw on a C status: `out` is `[]` and `err` holds
`status`, `kind_name`, `message`, and the detail fields `field` and `reason`. On success `err` is `[]`.

| C export | MATLAB call | Result |
| --- | --- | --- |
| `rm_nbody_accelerations` | `ricemath.nbody.accelerations(mu, pos, softening)` | column vector packed in this order: acc |
| `rm_nbody_add` | `ricemath.nbody.add(a, b)` | 3 value(s) per call |
| `rm_nbody_angular_momentum` | `ricemath.nbody.angular_momentum(mu, pos, vel)` | column vector packed in this order: out |
| `rm_nbody_center_of_mass` | `ricemath.nbody.center_of_mass(mu, pos, vel)` | column vector packed in this order: out_pos, out_vel |
| `rm_nbody_changeover_weight` | `ricemath.nbody.changeover_weight(r, r_crit)` | 1 value(s) per call |
| `rm_nbody_changeover_weight_derivative` | `ricemath.nbody.changeover_weight_derivative(r, r_crit)` | 1 value(s) per call |
| `rm_nbody_closest_pair` | `ricemath.nbody.closest_pair(pos)` | column vector: zero-based i, zero-based j, distance |
| `rm_nbody_cross` | `ricemath.nbody.cross(a, b)` | 3 value(s) per call |
| `rm_nbody_dot` | `ricemath.nbody.dot(a, b)` | 1 value(s) per call |
| `rm_nbody_drift` | `ricemath.nbody.drift(pos, vel, h)` | column vector packed in this order: pos |
| `rm_nbody_energy` | `ricemath.nbody.energy(mu, pos, vel, softening)` | column vector packed in this order: out |
| `rm_nbody_from_jacobi` | `ricemath.nbody.from_jacobi(mu, pos, vel)` | column vector packed in this order: out_pos, out_vel |
| `rm_nbody_hill_radius` | `ricemath.nbody.hill_radius(a, e, mu_body, mu_central)` | 1 value(s) per call |
| `rm_nbody_inertia_tensor` | `ricemath.nbody.inertia_tensor(mu, pos)` | column vector packed in this order: out |
| `rm_nbody_kepler_drift` | `ricemath.nbody.kepler_drift(gm, pos, vel, dt)` | 6 value(s) per call |
| `rm_nbody_kick` | `ricemath.nbody.kick(vel, acc, h)` | column vector packed in this order: vel |
| `rm_nbody_leapfrog_dkd` | `ricemath.nbody.leapfrog_dkd(mu, pos, vel, acc, softening, dt, steps)` | column vector packed in this order: pos, vel, acc |
| `rm_nbody_leapfrog_kdk` | `ricemath.nbody.leapfrog_kdk(mu, pos, vel, acc, softening, dt, steps)` | column vector packed in this order: pos, vel, acc |
| `rm_nbody_leapfrog_kdk_compensated` | `ricemath.nbody.leapfrog_kdk_compensated(mu, pos, vel, acc, pos_c, vel_c, softening, dt, steps)` | column vector packed in this order: pos, vel, acc, pos_c, vel_c |
| `rm_nbody_linear_closest_approach` | `ricemath.nbody.linear_closest_approach(r1, v1, r2, v2, dt)` | 2 value(s) per call |
| `rm_nbody_linear_collision_time` | `ricemath.nbody.linear_collision_time(r1, v1, r2, v2, radius_sum, dt)` | two rows: presence (0 or 1), time (zero when absent) |
| `rm_nbody_merge_pair` | `ricemath.nbody.merge_pair(mu1, r1, v1, mu2, r2, v2)` | 7 value(s) per call |
| `rm_nbody_min_crossing_time` | `ricemath.nbody.min_crossing_time(pos, vel)` | column vector packed in this order: out |
| `rm_nbody_min_free_fall_time` | `ricemath.nbody.min_free_fall_time(mu, pos)` | column vector packed in this order: out |
| `rm_nbody_min_pair_period` | `ricemath.nbody.min_pair_period(mu, pos, vel)` | column vector packed in this order: out |
| `rm_nbody_moment_of_inertia` | `ricemath.nbody.moment_of_inertia(mu, pos)` | column vector packed in this order: out |
| `rm_nbody_moment_of_inertia_rate` | `ricemath.nbody.moment_of_inertia_rate(mu, pos, vel)` | column vector packed in this order: out |
| `rm_nbody_momentum` | `ricemath.nbody.momentum(mu, vel)` | column vector packed in this order: out |
| `rm_nbody_mutual_hill_radius` | `ricemath.nbody.mutual_hill_radius(a1, a2, mu1, mu2, mu_central)` | 1 value(s) per call |
| `rm_nbody_norm` | `ricemath.nbody.norm(a)` | 1 value(s) per call |
| `rm_nbody_pair_eccentricity` | `ricemath.nbody.pair_eccentricity(mu_pair, dr, dv)` | 1 value(s) per call |
| `rm_nbody_pair_semi_major_axis` | `ricemath.nbody.pair_semi_major_axis(mu_pair, dr, dv)` | 1 value(s) per call |
| `rm_nbody_scale` | `ricemath.nbody.scale(s, a)` | 3 value(s) per call |
| `rm_nbody_sub` | `ricemath.nbody.sub(a, b)` | 3 value(s) per call |
| `rm_nbody_suzuki4` | `ricemath.nbody.suzuki4(mu, pos, vel, acc, softening, dt, steps)` | column vector packed in this order: pos, vel, acc |
| `rm_nbody_suzuki6` | `ricemath.nbody.suzuki6(mu, pos, vel, acc, softening, dt, steps)` | column vector packed in this order: pos, vel, acc |
| `rm_nbody_to_center_of_mass_frame` | `ricemath.nbody.to_center_of_mass_frame(mu, pos, vel)` | column vector packed in this order: pos, vel |
| `rm_nbody_to_jacobi` | `ricemath.nbody.to_jacobi(mu, pos, vel)` | column vector packed in this order: out_pos, out_vel |
| `rm_nbody_triple_jump6` | `ricemath.nbody.triple_jump6(mu, pos, vel, acc, softening, dt, steps)` | column vector packed in this order: pos, vel, acc |
| `rm_nbody_triple_jump8` | `ricemath.nbody.triple_jump8(mu, pos, vel, acc, softening, dt, steps)` | column vector packed in this order: pos, vel, acc |
| `rm_nbody_version` | `ricemath.nbody.version()` | character row vector |
| `rm_nbody_virial_ratio` | `ricemath.nbody.virial_ratio(mu, pos, vel, softening)` | column vector packed in this order: out |
| `rm_nbody_wisdom_holman` | `ricemath.nbody.wisdom_holman(mu, pos, vel, acc, jpos, jvel, dt, steps)` | column vector packed in this order: pos, vel, acc, jpos, jvel |
| `rm_nbody_yoshida4` | `ricemath.nbody.yoshida4(mu, pos, vel, acc, softening, dt, steps)` | column vector packed in this order: pos, vel, acc |

## Bits

The result has the bits of the Rust core, for both `double` and `single`.

## Lint and tests

- `miss_hit` (`mh_style`, `mh_lint`, `mh_metric`) runs on `matlab/`. An exception is
  `% mh:ignore_style -- <reason>` and needs a reason.
- The gateway C file has its own strict C lint step.
- `python3 -I tools/matlab/gen_mex.py --check` finds a hand edit of `matlab/generated/`.
- `matlab/tests/run_tests.m` runs every `matlab/tests/test_*.m` (`%!test` blocks), among them the replay of the
  fixture rows and the checks of this document.

## Example

```matlab
% EXAMPLE  Typical calls of the ricemath.nbody functions and one error in the two-output form.
%
% Copyright (c) 2026 Kevin J. Rice
d = ricemath.nbody.dot([1; 2; 3], [4; 5; 6]);
fprintf('dot = %.12g\n', d);
c = ricemath.nbody.cross([1; 0; 0], [0; 1; 0]);
fprintf('cross = %.12g %.12g %.12g\n', c);
n = ricemath.nbody.norm([3; 4; 0]);
fprintf('norm = %.12g\n', n);
e = ricemath.nbody.pair_eccentricity(1, [1; 0; 0], [0; 1; 0]);
fprintf('eccentricity = %.12g\n', e);
[~, err] = ricemath.nbody.hill_radius(1, 1, 1, 1);
fprintf('status = %d, kind = %s\n', err.status, err.kind_name);
fprintf('message = %s\n', err.message);
```

<!-- expected output of matlab/examples/example.m -->
```text
dot = 32
cross = 0 0 1
norm = 5
eccentricity = 0
status = 513, kind = invalid_input
message = invalid input e: must be finite, at least 0 and below 1
```
