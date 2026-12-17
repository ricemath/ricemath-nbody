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
use File::Spec ();
use FindBin    ();
use lib "$FindBin::Bin/lib";
use Replay ();

# The replay results come from tools/gate.sh; without that file this test skips with the reason.
plan skip_all => 'RICEMATH_NBODY_RESULTS does not name a results file'
    if !$ENV{RICEMATH_REPLAY_PROBE}
    && !( defined $ENV{RICEMATH_NBODY_RESULTS} && -f $ENV{RICEMATH_NBODY_RESULTS} );

my $path = $ENV{RICEMATH_NBODY_RESULTS}
    or croak 'RICEMATH_NBODY_RESULTS must name the Rust fixture results file';

subtest 'an unset fixture variable fails and names the variable' => sub {
    my $code = q{delete $ENV{RICEMATH_NBODY_RESULTS}; do $ARGV[0];}
        . q{exit( $@ =~ /RICEMATH_NBODY_RESULTS/ ? 0 : 1 );};
    local $ENV{RICEMATH_REPLAY_PROBE} = 1;
    is( system(
            $^X, ( map {"-I$_"} grep { !ref } @INC ), '-e', $code, "$FindBin::Bin/10-replay.t"
        ),
        0,
        'the test fails explicitly when RICEMATH_NBODY_RESULTS is unset'
    );
};

subtest 'logical argument positions translate to C parameter positions' => sub {
    my %cases = (
        kepler_drift  => [ 'gm pos vel dt', [ 0, 1, 2, 3 ] ],
        wisdom_holman => [ 'mu pos vel acc jpos jvel dt steps', [ 0, 2, 4, 6, 8, 10, 12, 13 ] ],
        leapfrog_kdk_compensated =>
            [ 'mu pos vel acc pos_c vel_c softening dt steps', [ 0, 2, 4, 6, 8, 10, 12, 13, 14 ] ],
    );
    for my $name ( sort keys %cases ) {
        my @fields = split q{ }, $cases{$name}[0];
        for my $index ( 0 .. $#fields ) {
            my $status = 1 + 256 * ( $index + 1 );
            is( Replay::c_status( $name, $status, $fields[$index] ),
                1 + 256 * ( $cases{$name}[1][$index] + 1 ),
                "$name $fields[$index]"
            );
        }
        is( Replay::c_status( $name, 2, '-' ), 2, "$name leaves NoValue unchanged" );
        like(
            dies { Replay::c_status( $name, 257, 'wrong' ) },
            qr/logical[ ]argument/x,
            "$name rejects inconsistent detail"
        );
    }
    is( Replay::c_status( 'energy', 257, 'mu' ), 257, 'existing C status stays unchanged' );
};

my $report = Replay::run($path);
note($_) for @{ $report->{differences} };
note(
    "Replayed $report->{rows} lines; $report->{translated} translated rows; $report->{errors} differences"
);
is( $report->{rows}, $report->{end}, 'R count equals END' );
ok( $report->{rows} > 0, 'the stream contains replay rows' );
is( $report->{missing}, [], 'every public function has a line in both precisions' );
is( $report->{errors},  0,  'every R line has equal status, result bits and detail field' );

done_testing;

1;
