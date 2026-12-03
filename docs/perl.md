# Perl binding

## Status

`Math::RiceMath::Nbody` in `perl/` is not on CPAN. Use the distribution from this
repository. No CPAN upload is part of the gate.

## Why this route

FFI::Platypus loads the [C library](c-api.md), which calls the Rust core. The Perl
binding has no numerical formulas: it packs inputs into C buffers, calls the
selected precision and unpacks the results. Its only runtime dependency outside
the Perl standard library is FFI::Platypus 2.00 or later. Perl 5.20 or later is
required. Tests use Test2::V0.

## Setup

From the repository root, build the shared C library and run the example:

```sh
nice -n 10 cargo build --offline --locked --release -j 2 -p ricemath-nbody-capi
perl -Iperl/lib perl/examples/example.pl
```

Install FFI::Platypus first if it is not available in your Perl environment.
The default library is `target/release/libricemath_nbody_capi.so` on Linux or
`target/release/libricemath_nbody_capi.dylib` on macOS, relative to the checkout.
For another build, or after installing the Perl module, set `RICEMATH_NBODY_LIB`
to the absolute path of the shared library before making a call. The library is
loaded lazily on the first numerical call. For example:

```sh
export RICEMATH_NBODY_LIB="$PWD/target/release/libricemath_nbody_capi.so"
cd perl
perl Makefile.PL
make
make install
```

Installation does not build or bundle the C library. Import only the functions
you need with `use Math::RiceMath::Nbody qw(energy closest_pair);`.
There are no default exports.

## API

Every row lists both exported names. The first uses f64, and the `_f32` name
rounds inputs to f32 and returns the C f32 results as Perl numbers. A vector is
an array reference of three numbers; `mu` is an array reference of scalars;
`pos`, `vel`, `acc` and other body arrays are array references of vector array
references. Use nonempty, matching body counts for system calls. Allocate work
and output arrays with one three-component row per body before the call.
`steps` is a uint32 count; use an integer from 0 to 4294967295. Integrator `dt`
may be negative or zero. `softening` is finite and nonnegative.

Arguments below are positional. Results in braces are hash references, and
results in brackets are array references. A function described as in place has
no return value; use the changed arrays. Work buffers are also written back.
`corr` is `[pos_c, vel_c]`, two body arrays that retain compensation between calls;
initialize both to zero. Keep each writable argument separate: the binding copies
arguments into separate C buffers, so aliased Perl arrays do not model C aliases.

Use consistent length `L` and time `t` units: `mu = G m` has units `L³/t²`,
positions and softening `L`, velocities `L/t`, and acceleration `L/t²`. Energy,
momentum and angular momentum are `G` times their physical quantities. The
binding does not convert units. See the [C API](c-api.md) and
[function guide](guide/index.md) for domains and methods.

| f64 function | f32 function | Arguments | Result or changed arrays |
|---|---|---|---|
| `kick` | `kick_f32` | vel, acc, h | vel in place |
| `drift` | `drift_f32` | pos, vel, h | pos in place |
| `add` | `add_f32` | a, b | three-component vector |
| `sub` | `sub_f32` | a, b | three-component vector |
| `scale` | `scale_f32` | s, a | three-component vector |
| `dot` | `dot_f32` | a, b | scalar |
| `cross` | `cross_f32` | a, b | three-component vector |
| `norm` | `norm_f32` | a | scalar |
| `closest_pair` | `closest_pair_f32` | pos | `{i, j, distance}`; zero-based indices |
| `linear_closest_approach` | `linear_closest_approach_f32` | r1, v1, r2, v2, dt | `{time, distance}` |
| `linear_collision_time` | `linear_collision_time_f32` | r1, v1, r2, v2, radius_sum, dt | scalar time, or undef without a collision |
| `merge_pair` | `merge_pair_f32` | mu1, r1, v1, mu2, r2, v2 | `{mu, pos, vel}` |
| `changeover_weight` | `changeover_weight_f32` | r, r_crit | scalar |
| `changeover_weight_derivative` | `changeover_weight_derivative_f32` | r, r_crit | scalar |
| `mutual_hill_radius` | `mutual_hill_radius_f32` | a1, a2, mu1, mu2, mu_central | scalar |
| `accelerations` | `accelerations_f32` | mu, pos, softening, acc | acc in place |
| `energy` | `energy_f32` | mu, pos, vel, softening | scalar scaled energy |
| `yoshida4` | `yoshida4_f32` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc work |
| `triple_jump6` | `triple_jump6_f32` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc work |
| `triple_jump8` | `triple_jump8_f32` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc work |
| `suzuki4` | `suzuki4_f32` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc work |
| `suzuki6` | `suzuki6_f32` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc work |
| `momentum` | `momentum_f32` | mu, vel | three-component vector |
| `angular_momentum` | `angular_momentum_f32` | mu, pos, vel | three-component vector |
| `center_of_mass` | `center_of_mass_f32` | mu, pos, vel | `{pos, vel}` |
| `to_center_of_mass_frame` | `to_center_of_mass_frame_f32` | mu, pos, vel | pos, vel in place |
| `moment_of_inertia` | `moment_of_inertia_f32` | mu, pos | scalar |
| `moment_of_inertia_rate` | `moment_of_inertia_rate_f32` | mu, pos, vel | scalar |
| `inertia_tensor` | `inertia_tensor_f32` | mu, pos | three rows of three components |
| `to_jacobi` | `to_jacobi_f32` | mu, pos, vel, out_pos, out_vel | out_pos, out_vel in place |
| `from_jacobi` | `from_jacobi_f32` | mu, pos, vel, out_pos, out_vel | out_pos, out_vel in place |
| `kepler_drift` | `kepler_drift_f32` | gm, pos, vel, dt | `{pos, vel}` |
| `wisdom_holman` | `wisdom_holman_f32` | mu, pos, vel, acc, jpos, jvel, dt, steps | pos, vel in place; acc, jpos, jvel work |
| `leapfrog_kdk` | `leapfrog_kdk_f32` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc work |
| `leapfrog_dkd` | `leapfrog_dkd_f32` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc work |
| `leapfrog_kdk_compensated` | `leapfrog_kdk_compensated_f32` | mu, pos, vel, acc, corr, softening, dt, steps | pos, vel, corr in place; acc work |
| `min_free_fall_time` | `min_free_fall_time_f32` | mu, pos | scalar time |
| `min_crossing_time` | `min_crossing_time_f32` | pos, vel | scalar time |
| `hill_radius` | `hill_radius_f32` | a, e, mu_body, mu_central | scalar length |
| `virial_ratio` | `virial_ratio_f32` | mu, pos, vel, softening | scalar dimensionless ratio |
| `pair_semi_major_axis` | `pair_semi_major_axis_f32` | mu_pair, dr, dv | scalar length |
| `pair_eccentricity` | `pair_eccentricity_f32` | mu_pair, dr, dv | scalar eccentricity |
| `min_pair_period` | `min_pair_period_f32` | mu, pos, vel | scalar time |

Stage calls `kick` and `drift` update entries up to the shorter array length;
stages and vector arithmetic do not check finite values. Encounter interval
`dt` must be nonnegative. `closest_pair` needs at least two bodies. Zero `mu`
denotes a test particle.

## Errors

Catch a call with `eval`, save `$@` immediately, and use `->isa` to check its
class, as in the example below. All binding exception classes inherit from
`Math::RiceMath::Nbody::Error` and stringify to their message:

| Class suffix under `Math::RiceMath::Nbody::Error::` | Meaning |
|---|---|
| `InvalidInput` | C kind 1: invalid input |
| `NoValue` | C kind 2: no finite result for valid inputs |
| `NullPointer` | C kind 3: a required pointer is null |
| `Panic` | C kind 4: caught core panic |
| `UnknownError` | C kind 5 or an unrecognized kind |
| `LibraryNotFound` | shared library path does not exist |

For C errors, accessors include `status`, `kind`, `kind_name`, `position` (the
zero-based **C** argument position, including length arguments, or undef),
`field` (the core field name), `reason`, `message` and `set`. Accessors
`expected`, `found`, `index`, `expected_value` and `found_value` are defined only
when their corresponding bit in `set` is present; this C version sets none.
`LibraryNotFound` supplies a message rather than C detail fields.
For example, invalid eccentricity in `hill_radius` gives status 513, kind 1,
position 1 and field `e`. See [error details](c-api.md#error-details).

Wrong argument counts, wrong array-reference shapes and vectors with other than
three components croak before entering C. A missing FFI::Platypus dependency or
a shared library that exists but cannot be loaded may raise a loader error.
Do not assume every exception is a binding error object. Passing undef for an
array produces a null C pointer and a `NullPointer` exception. Changed arrays
are copied back even on a C error and can be partly changed. Each call owns its
buffers and detail record; no global error state is used.

## Lint and tests

Run `tools/gate.sh` from the repository root. Its Perl steps are:

1. `perl -Iperl/lib -c` for every Perl source, and `podchecker` for modules.
2. `perlcritic --profile perl/.perlcriticrc` at severity 3.
3. `perltidy --profile=perl/.perltidyrc -st` compared with each source.
4. Build the C shared library, generate native fixture results, and run
   `prove -I perl/lib -r perl/t` with `RICEMATH_NBODY_LIB` and
   `RICEMATH_NBODY_RESULTS` pointing to those build outputs.

The gate reports skipped tools or missing Perl dependencies; install the lint
tools, FFI::Platypus and Test2::V0 to exercise every Perl check. Exceptions use
only `## no critic (Policy::Name) -- reason`, on the smallest applicable scope.
No new dependencies are needed for the document or distribution tests.

`perl/t/10-replay.t` compares fixture results, status codes and detail fields
with the native run. `perl/t/20-docs.t` checks every exported name in the API
table, compares the Perl block below byte for byte with the script and compares
its output line by line with the expected block. An output mismatch names the
output line and its line number in `docs/perl.md`. `perl/t/21-dist.t` copies `perl/` to a temporary directory outside the
checkout, checks MANIFEST completeness, and runs `perl Makefile.PL`,
`make distcheck` and `make dist`. It checks that a nonempty tarball was made,
then removes the temporary copy. It skips with a reason if make is missing.
The test has a 45-second command budget; it leaves no build files in the tree.

## Example

Run [perl/examples/example.pl](../perl/examples/example.pl) from the repository
root with `perl -Iperl/lib perl/examples/example.pl`. It makes calls from the
gravity, invariants, time scales and encounter modules and catches an invalid
Hill-radius input. Its output uses fixed formatting.

```perl
package main;

use strict;
use warnings;
use Carp                  qw(croak);
use Math::RiceMath::Nbody qw(energy angular_momentum min_free_fall_time closest_pair hill_radius);

my $mu  = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];

printf "energy %.6f\n", energy( $mu, $pos, $vel, 0 );
my $angular = angular_momentum( $mu, $pos, $vel );
printf "angular_momentum %.6f %.6f %.6f\n", @{$angular};
printf "min_free_fall_time %.6f\n",         min_free_fall_time( $mu, $pos );
my $pair = closest_pair($pos);
printf "closest_pair %d %d %.6f\n", @{$pair}{qw(i j distance)};

my $ok = eval { hill_radius( 1, 1, 0.1, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Nbody::Error::InvalidInput');
    printf "hill_radius status %d kind %s position %d field %s\n",
        $error->status, $error->kind_name, $error->position, $error->field;
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
energy -0.050000
angular_momentum 0.000000 0.000000 0.100000
min_free_fall_time 0.953463
closest_pair 0 1 1.000000
hill_radius status 513 kind invalid_input position 1 field e
```
