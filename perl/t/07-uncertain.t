package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/lib";
use Guard ();

BEGIN {
    my $why = Guard::missing(qw(platypus library));
    plan skip_all => $why if defined $why;
}

use Math::RiceMath::Nbody
    qw(hill_radius changeover_weight changeover_weight_derivative mutual_hill_radius);
use Math::RiceMath::Nbody::X13 qw(henon_units_hm86);

my $REFERENCE = $ENV{RICEMATH_NBODY_UNCERTAIN_REFERENCE} || 'tests/data/uncertain_reference.tsv';
plan skip_all => 'tests/data/uncertain_reference.tsv required (repository checkout)'
    if !-r $REFERENCE;

my %CALL = (
    hill_radius                  => \&hill_radius,
    changeover_weight            => \&changeover_weight,
    changeover_weight_derivative => \&changeover_weight_derivative,
    mutual_hill_radius           => \&mutual_hill_radius,
);

sub near {
    my ( $got, $want, $what ) = @_;
    return ok( abs( $got - $want ) <= 1e-12 * ( abs($want) > 1 ? abs($want) : 1 ), $what )
        || diag("$got != $want");
}

open my $fh, '<', $REFERENCE or croak "cannot read $REFERENCE: $!";
my @lines = <$fh>;
close $fh or croak "cannot close $REFERENCE: $!";

my $count = 0;
for my $line (@lines) {
    chomp $line;
    next if $line =~ /\A\#/msx || $line =~ /\Afunction\t/msx;
    my ( $fn, undef, $values, $sds, $value, $gradient, $sd ) = split /\t/msx, $line;
    my @v    = split /,/msx, $values;
    my @s    = split /,/msx, $sds;
    my @args = map { { value => $v[$_], std_dev => $s[$_] } } 0 .. $#v;
    my ( $got, $plain );
    if ( $fn =~ /\Ahenon_units_hm86_(\w+)\z/msx ) {
        $got   = henon_units_hm86(@args)->{$1};
        $plain = henon_units_hm86(@v)->{$1};
    }
    else {
        $got   = $CALL{$fn}->(@args);
        $plain = $CALL{$fn}->(@v);
    }
    is( unpack( 'H*', pack 'd>', $got->{value} ),
        unpack( 'H*', pack 'd>', $plain ),
        "$fn value has the bits of the plain result"
    );
    near( $got->{value},   $value, "$fn value" );
    near( $got->{std_dev}, $sd,    "$fn std_dev" );
    my @g = split /,/msx, $gradient;
    near( $got->{gradient}[$_], $g[$_], "$fn gradient $_" ) for 0 .. $#g;
    $count++;
}
is( $count, 14, 'every reference row' );

# A plain number mixed with a record is an exact input.
my $mixed = changeover_weight( { value => 0.5, std_dev => 0.01 }, 1.0 );
near( $mixed->{std_dev}, 0.01 * 2.032210537011634405324392, 'mixed std_dev' );
is( hill_radius( { value => 1, std_dev => 0 }, 0.2, 0.0003, 1.3 )->{std_dev},
    0, 'exact input gives std_dev 0' );

# near_limit: the result is complete and carp names the input.
my @warn;
{
    local $SIG{__WARN__} = sub { push @warn, @_ };
    my $near = hill_radius( 1.0, { value => 0.01, std_dev => 0.01 }, 0.0003, 1.3 );
    is( $near->{warnings}, ['near_limit: e'],                     'warnings names the input' );
    is( $near->{value},    hill_radius( 1.0, 0.01, 0.0003, 1.3 ), 'value of the plain call' );
}
like( $warn[0], qr/near_limit:[ ]e/msx, 'carp warns' );

# Errors.
for my $bad ( -1, 9**9**9, -sin 9**9**9 ) {
    my $e = dies { hill_radius( 1, { value => 0.2, std_dev => $bad }, 0.0003, 1.3 ) };
    like( "$e", qr/std_dev/msx, "std_dev $bad gives an error that names std_dev" );
}
like(
    dies { hill_radius( { value => -1, std_dev => 0.1 }, 0.2, 0.0003, 1.3 ) },
    qr/field[ ]a\b/msx,
    'nominal outside the range'
);
my $linked = bless {}, 'RiceMath::Uncertain';
like(
    dies { changeover_weight( $linked, 1 ) },
    qr/Uncertain.*correlations/msx,
    'an Uncertain object is refused'
);
like(
    dies { changeover_weight( { value => 0.5 }, 1 ) },
    qr/not[ ]a[ ]number[ ]or[ ]a[ ]record/msx,
    'record without std_dev'
);

# The plain call is unchanged.
is( changeover_weight( 0.5, 1 ), changeover_weight( 0.5, 1 ), 'plain call returns a number' );
ok( !ref changeover_weight( 0.5, 1 ), 'plain result is not a record' );

done_testing;

1;
