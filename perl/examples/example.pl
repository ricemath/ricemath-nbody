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
