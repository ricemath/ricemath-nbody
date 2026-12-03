package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/lib";
use Replay ();

my $path = $ENV{RICEMATH_NBODY_RESULTS}
    or croak 'RICEMATH_NBODY_RESULTS must name the Rust fixture results file';
my $report = Replay::run($path);
note($_) for @{ $report->{differences} };
note("Replayed $report->{rows} lines; $report->{errors} differences");
is( $report->{rows}, $report->{end}, 'R count equals END' );
ok( $report->{rows} > 0, 'the stream contains replay rows' );
is( $report->{missing}, [], 'every public function has a line in both precisions' );
is( $report->{errors},  0,  'every R line has equal status, result bits and detail field' );

done_testing;

1;
