package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/lib";
use Guard ();

BEGIN {
    my $why = Guard::missing(qw(platypus library repo));
    plan skip_all => $why if defined $why;
}
use File::Spec            ();
use Math::RiceMath::Nbody qw(yoshida6 yoshida6_f32);

# The common reference files are read in place from tests/fixtures/.
my $dir = File::Spec->catdir( $FindBin::Bin, ( File::Spec->updir ) x 2, 'tests', 'fixtures' );

sub lines {
    my ($name) = @_;
    open my $fh, '<', File::Spec->catfile( $dir, $name ) or croak "$name: $!";
    chomp( my @all = <$fh> );
    my @rows = grep { !/\A\#/msx && length } @all;
    close $fh or croak "$name: $!";
    shift @rows;
    return map { [ split /\t/msx ] } @rows;
}

my %system;
for my $row ( lines('systems.tsv') ) {
    next if $row->[0] eq 'system';
    my @n = $row->[2] eq q{-} ? () : split /,/msx, $row->[2];
    my @bodies;
    push @bodies, [ splice @n, 0, 7 ] while @n >= 7;
    $system{ $row->[0] } = \@bodies;
}

sub run_case {
    my ( $call, $label, $args, $system ) = @_;
    my @b   = @{ $system{$system} };
    my $cut = sub { return $label eq $_[0] ? $#b : scalar @b };
    my ( $soft, $dt, $steps ) = split /,/msx, $args;
    my $mu  = [ map { $_->[0] } @b ];
    my $pos = [ map { [ @{$_}[ 1 .. 3 ] ] } @b[ 0 .. $cut->('short_pos') - 1 ] ];
    my $vel = [ map { [ @{$_}[ 4 .. 6 ] ] } @b[ 0 .. $cut->('short_vel') - 1 ] ];
    my $acc = [ map { [ 0, 0, 0 ] } 1 .. $cut->('short_acc') ];
    my $ok  = eval { $call->( $mu, $pos, $vel, $acc, $soft, $dt, $steps ); 1 };
    return $ok ? [ map { ( @{ $pos->[$_] }, @{ $vel->[$_] } ) } 0 .. $#b ] : $@;
}

# Given a reference file, when each case runs, then values are in bound and errors have the kind.
sub replay {
    my ( $call, $file, $eps ) = @_;
    my ( %got, $bad, $rows );
    for my $r ( lines($file) ) {
        my ( undef, $label, $args, $system, $index, $error, $o, $scale, $k ) = @{$r};
        $got{$label} //= run_case( $call, $label, $args, $system );
        my $res = $got{$label};
        $rows++;
        if ( $error ne q{-} ) {
            my $want = $error =~ /\AInvalidInput/msx ? 'InvalidInput' : 'NoValue';
            $bad++
                if !( ref $res
                && ref $res ne 'ARRAY'
                && $res->isa("Math::RiceMath::Nbody::Error::$want") );
        }
        else {
            $bad++ if ref $res ne 'ARRAY' || abs( $res->[$index] - $o ) > $k * $eps * $scale;
        }
    }
    return ( $rows, $bad // 0 );
}

is( [ replay( \&yoshida6,     'yoshida6.tsv',     2**-52 ) ], [ 186, 0 ], 'f64 rows replay' );
is( [ replay( \&yoshida6_f32, 'yoshida6_f32.tsv', 2**-23 ) ], [ 186, 0 ], 'f32 rows replay' );

# Given a negative softening, when yoshida6 runs, then it throws InvalidInput for softening.
my $err = dies {
    yoshida6(
        [ 1, 0.001 ],
        [ [ 0, 0, 0 ], [ 1, 0, 0 ] ],
        [ [ 0, 0, 0 ], [ 0, 1, 0 ] ],
        [ [ 0, 0, 0 ], [ 0, 0, 0 ] ],
        -1, 0.01, 1
    )
};
isa_ok( $err, ['Math::RiceMath::Nbody::Error::InvalidInput'], 'error class' );
is( $err->field, 'softening', 'the error names softening' );

done_testing;

1;
