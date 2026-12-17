package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/lib";
use Guard ();
BEGIN {
    my $why = Guard::missing( qw(platypus library) );
    plan skip_all => $why if defined $why;
}

use Math::RiceMath::Nbody::Hybrid qw(hybrid_c99 hybrid_c99_f32 hybrid_dll98 hybrid_dll98_f32);

# Expected bits: the Rust hybrid_results example, which the gate runs (hex f64 bits).
my $RESULTS = $ENV{RICEMATH_NBODY_HYBRID} || 'target/wasm/hybrid_results.tsv';
plan skip_all => 'Rust hybrid results file required (repository checkout)' if !-r $RESULTS;

my %FUNCTION = (
    'c99 f64'   => \&hybrid_c99,
    'c99 f32'   => \&hybrid_c99_f32,
    'dll98 f64' => \&hybrid_dll98,
    'dll98 f32' => \&hybrid_dll98_f32,
);

sub rows {
    my ( $values, $start, $n ) = @_;
    return [ map { [ @{$values}[ $start + 3 * $_ .. $start + 3 * $_ + 2 ] ] } 0 .. $n - 1 ];
}

sub arguments {
    my ( $method, $values ) = @_;
    my ( $n, $dt, $steps ) = @{$values};
    my $nested      = $method eq 'dll98';
    my $head        = $nested ? 6                        : 4;
    my $method_args = $nested ? [ @{$values}[ 3 .. 5 ] ] : $values->[3];
    my $pos         = rows( $values, $head + $n,     $n );
    my $vel         = rows( $values, $head + 4 * $n, $n );
    my $work = [ rows( $values, $head + $n, $n ), rows( $values, $head + $n, $n ), [ (1) x $n ] ];
    return (
        [ @{$values}[ $head .. $head + $n - 1 ] ],
        $pos,  $vel, [ @{$values}[ $head + 7 * $n .. $#{$values} ] ],
        $work, $dt,  $steps, $method_args
    );
}

open my $handle, '<', $RESULTS or croak "open $RESULTS: $!";
my @lines = <$handle>;
close $handle or croak "close $RESULTS: $!";
is( scalar @lines, 4, 'four Rust result rows' );

for my $line (@lines) {
    chomp $line;
    my ( $method, $kind, $input, $want ) = split /\t/x, $line;
    my @values   = map { unpack 'd>', pack 'H16', $_ } split /,/x, $input;
    my @args     = arguments( $method, \@values );
    my $function = $FUNCTION{"$method $kind"};
    $function->(@args);
    my @found = map { unpack 'H16', pack 'd>', $_ } map { @{$_} } @{ $args[1] }, @{ $args[2] };
    is( \@found, [ split /,/x, $want ], "$method $kind has the bits of Rust" );

    my @bad = arguments( $method, \@values );
    $bad[3] = [ (0) x @{ $bad[0] } ];
    my $error = dies { $function->(@bad) };
    isa_ok( $error, ['Math::RiceMath::Nbody::Error::InvalidInput'], "$method $kind error" );
    is( $error->field, 'r_crit', "$method $kind names the argument" );

    my @huge = arguments( $method, \@values );
    $huge[6] = -1;
    like( dies { $function->(@huge) }, qr/a[ ]count/x, "$method $kind rejects a negative count" );
}

done_testing;

1;
