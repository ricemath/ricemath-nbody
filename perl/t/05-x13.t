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

use Math::RiceMath::Nbody::X13 qw(
    accelerations_tiled_nhp07 accelerations_tiled_nhp07_f32
    accelerations_tree_bh86 accelerations_tree_bh86_f32
    henon_units_hm86 henon_units_hm86_f32
    to_henon_hm86 to_henon_hm86_f32
    to_physical to_physical_f32
    from_physical from_physical_f32
);

# Expected bits: the Rust x13_results example, which the gate runs (hex f64 bits).
my $RESULTS = $ENV{RICEMATH_NBODY_X13} || 'target/wasm/x13_results.tsv';
plan skip_all => 'Rust x13 results file required (repository checkout)' if !-r $RESULTS;

sub rows {
    my ( $values, $start, $n ) = @_;
    return [ map { [ @{$values}[ $start + 3 * $_ .. $start + 3 * $_ + 2 ] ] } 0 .. $n - 1 ];
}

sub bits {
    my @values = @_;
    return [ map { unpack 'H16', pack 'd>', $_ } @values ];
}

sub flat {
    my @values = @_;
    return map { ref $_ ? @{$_} : $_ } @values;
}

sub zeros {
    my ($n) = @_;
    return [ map { [ 0, 0, 0 ] } 1 .. $n ];
}

# Each runner takes the decoded arguments and returns the flat result list.
my %RUN = (
    0 => sub {
        my ( $f, $v ) = @_;
        my ( $n, $softening, $tile ) = @{$v}[ 0 .. 2 ];
        my $acc = zeros($n);
        $f->{tiled}->( [ @{$v}[ 3 .. 2 + $n ] ], rows( $v, 3 + $n, $n ), $softening, $tile, $acc );
        return flat( @{$acc} );
    },
    1 => sub {
        my ( $f, $v ) = @_;
        my ( $n, $softening, $theta ) = @{$v}[ 0 .. 2 ];
        my $acc = zeros($n);
        $f->{tree}->( [ @{$v}[ 3 .. 2 + $n ] ], rows( $v, 3 + $n, $n ), $softening, $theta, $acc );
        return flat( @{$acc} );
    },
    2 => sub {
        my ( $f, $v ) = @_;
        my $u = $f->{henon}->( @{$v}[ 0 .. 2 ] );
        return @{$u}{qw(length mass time)};
    },
    3 => sub {
        my ( $f, $v ) = @_;
        my $n  = $v->[0];
        my $mu = [ @{$v}[ 1 .. $n ] ];
        my $p  = rows( $v, 1 + $n,     $n );
        my $q  = rows( $v, 1 + 4 * $n, $n );
        my $u  = $f->{to_henon}->( $mu, $p, $q );
        return ( @{$u}{qw(length mass time)}, @{$mu}, flat( @{$p}, @{$q} ) );
    },
    4 => sub { return scale( 'to_physical',   @_ ) },
    5 => sub { return scale( 'from_physical', @_ ) },
);

sub scale {
    my ( $name, $f, $v ) = @_;
    my $n = $v->[0];
    my $p = rows( $v, 4,          $n );
    my $q = rows( $v, 4 + 3 * $n, $n );
    $f->{$name}->( { length => $v->[1], mass => $v->[2], time => $v->[3] }, $p, $q );
    return flat( @{$p}, @{$q} );
}

my %FUNCTION = (
    f64 => {
        tiled         => \&accelerations_tiled_nhp07,
        tree          => \&accelerations_tree_bh86,
        henon         => \&henon_units_hm86,
        to_henon      => \&to_henon_hm86,
        to_physical   => \&to_physical,
        from_physical => \&from_physical,
    },
    f32 => {
        tiled         => \&accelerations_tiled_nhp07_f32,
        tree          => \&accelerations_tree_bh86_f32,
        henon         => \&henon_units_hm86_f32,
        to_henon      => \&to_henon_hm86_f32,
        to_physical   => \&to_physical_f32,
        from_physical => \&from_physical_f32,
    },
);

open my $handle, '<', $RESULTS or croak "open $RESULTS: $!";
my @lines = <$handle>;
close $handle or croak "close $RESULTS: $!";
is( scalar @lines, 12, 'twelve Rust result rows' );

for my $line (@lines) {
    chomp $line;
    my ( $kind, $type, $input, $want ) = split /\t/x, $line;
    my @values = map { unpack 'd>', pack 'H16', $_ } split /,/x, $input;
    my @found  = $RUN{$kind}->( $FUNCTION{$type}, \@values );
    is( bits(@found), [ split /,/x, $want ], "kind $kind $type has the bits of Rust" );
}

# Errors name the failing argument.
my $acc = zeros(2);
my $error
    = dies { accelerations_tiled_nhp07( [ 1, 1 ], [ [ 0, 0, 0 ], [ 1, 0, 0 ] ], 0, 0, $acc ) };
isa_ok( $error, ['Math::RiceMath::Nbody::Error::InvalidInput'], 'tile 0' );
is( $error->field, 'tile', 'tile 0 names the argument' );

$error = dies { henon_units_hm86( 0, 1, 1 ) };
isa_ok( $error, ['Math::RiceMath::Nbody::Error::InvalidInput'], 'zero mass' );
is( $error->field, 'total_mass', 'zero mass names the argument' );

like( dies { accelerations_tiled_nhp07( [1], [ [ 0, 0, 0 ] ], 0, -1, zeros(1) ) },
    qr/a[ ]count/x, 'a negative tile stops the call' );

done_testing;

1;
