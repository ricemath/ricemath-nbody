# Math::RiceMath::Nbody

Perl binding for the ricemath N-body library.
It calculates energy, momentum, center of mass, Kepler drift and symplectic integrator steps
for point-mass systems.
The binding uses FFI::Platypus to call the ricemath C library.

## Install

The module is not on CPAN yet, so `cpanm Math::RiceMath::Nbody` does not work today. To use it now, build it from the source. See [the install steps](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md#install).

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
