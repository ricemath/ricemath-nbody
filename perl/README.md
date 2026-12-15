# Math::RiceMath::Nbody

Perl binding for the ricemath N-body library.
It calculates energy, momentum, center of mass, Kepler drift and symplectic integrator steps
for point-mass systems.
The binding uses FFI::Platypus to call the ricemath C library.

## Install

Get the prebuilt C archive from <https://github.com/ricemath/ricemath-nbody/releases>.
Unpack it. Then set `RICEMATH_NBODY_LIB` to the library file.

```sh
export RICEMATH_NBODY_LIB=/path/to/libricemath_nbody_capi.so
cpanm Math::RiceMath::Nbody
```

The file name is `libricemath_nbody_capi.so` on Linux,
`libricemath_nbody_capi.dylib` on macOS and `ricemath_nbody_capi.dll` on Windows.

## Example

```perl
use strict;
use warnings;
use Math::RiceMath::Nbody qw(energy);

my $mu  = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
printf "energy %.6f\n", energy( $mu, $pos, $vel, 0 );
```

## More

See [docs/perl.md](https://github.com/ricemath/ricemath-nbody/blob/HEAD/docs/perl.md).
Licence: MIT OR Apache-2.0.
