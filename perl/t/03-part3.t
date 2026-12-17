package main;

use strict;
use warnings;
use Carp ();
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/lib";
use Guard ();
BEGIN {
    my $why = Guard::missing( qw(platypus library) );
    plan skip_all => $why if defined $why;
}

use Math::RiceMath::Nbody ();

# Expected bits: one run of the Rust fixture_results example (hex f64 bits; f32 via pack 'f').
my $RESULTS = $ENV{RICEMATH_NBODY_RESULTS} || 'target/perl/fixture_results.tsv';
plan skip_all => 'Rust fixture results file required (repository checkout)' if !-r $RESULTS;

# name => [ scalars after the count, lists in the input, zero lists in the input, call args, changed ]
my %SPEC = (
    momentum                => [ q{}, 'mu vel',     q{}, 'mu vel',           q{} ],
    angular_momentum        => [ q{}, 'mu pos vel', q{}, 'mu pos vel',       q{} ],
    center_of_mass          => [ q{}, 'mu pos vel', q{}, 'mu pos vel',       q{} ],
    to_center_of_mass_frame => [ q{}, 'mu pos vel', q{}, 'mu pos vel',       'pos vel' ],
    moment_of_inertia       => [ q{}, 'mu pos',     q{}, 'mu pos',           q{} ],
    moment_of_inertia_rate  => [ q{}, 'mu pos vel', q{}, 'mu pos vel',       q{} ],
    inertia_tensor          => [ q{}, 'mu pos',     q{}, 'mu pos',           q{} ],
    to_jacobi               => [ q{}, 'mu pos vel', q{}, 'mu pos vel op ov', 'op ov' ],
    from_jacobi             => [ q{}, 'mu pos vel', q{}, 'mu pos vel op ov', 'op ov' ],
    kepler_drift            => [ q{}, q{},          q{}, q{},                q{} ],
    wisdom_holman           => [
        'dt steps', 'mu pos vel',
        'acc jpos jvel',
        'mu pos vel acc jpos jvel dt steps',
        'pos vel acc jpos jvel'
    ],
    leapfrog_kdk => [
        'softening dt steps',
        'mu pos vel', 'acc', 'mu pos vel acc softening dt steps',
        'pos vel acc'
    ],
    leapfrog_dkd => [
        'softening dt steps',
        'mu pos vel', 'acc', 'mu pos vel acc softening dt steps',
        'pos vel acc'
    ],
    leapfrog_kdk_compensated => [
        'softening dt steps',
        'mu pos vel',
        'acc pos_c vel_c',
        'mu pos vel acc corr softening dt steps',
        'pos vel acc pos_c vel_c'
    ],
    min_free_fall_time   => [ q{},         'mu pos',     q{}, 'mu pos',               q{} ],
    min_crossing_time    => [ q{},         'pos vel',    q{}, 'pos vel',              q{} ],
    hill_radius          => [ q{},         q{},          q{}, q{},                    q{} ],
    virial_ratio         => [ 'softening', 'mu pos vel', q{}, 'mu pos vel softening', q{} ],
    pair_semi_major_axis => [ q{},         q{},          q{}, q{},                    q{} ],
    pair_eccentricity    => [ q{},         q{},          q{}, q{},                    q{} ],
    min_pair_period      => [ q{},         'mu pos vel', q{}, 'mu pos vel',           q{} ],
);
my @NAMES = sort keys %SPEC;

sub rows {
    my ( $l, $n ) = @_;
    return [ map { [ splice @{$l}, 0, 3 ] } 1 .. $n ];
}
sub vec3 { my ($input) = @_; return [ splice @{$input}, 0, 3 ] }

sub flat {
    my @values = @_;
    return map { ref $_ ? flat( @{$_} ) : defined $_ ? $_ : () } @values;
}

# Gives the Perl arguments and the arrays that the function changes, from the flat input.
sub call_for {
    my ( $name, @in ) = @_;
    my $in = \@in;
    return [@in]                               if $name eq 'hill_radius';
    return [ shift @in, vec3($in), vec3($in) ] if $name =~ /^pair_/x;
    if ( $name eq 'kepler_drift' ) {
        my ( $gm, $dt ) = splice @in, 0, 2;
        return [ $gm, vec3($in), vec3($in), $dt ];
    }
    my ( $scalars, $lists, $zeros, $args, $changed ) = @{ $SPEC{$name} };
    my $n = shift @in;
    my %v = map { $_ => shift @in } split q{ }, $scalars;
    $v{mu}        = [ splice @in, 0, $n ] if $lists =~ /mu/x;
    $v{$_}        = rows( $in, $n ) for grep { $_ ne 'mu' } split q{ }, $lists;
    $v{$_}        = rows( $in, $n ) for split q{ }, $zeros;
    @v{qw(op ov)} = ( rows( [ (0) x ( 3 * $n ) ], $n ), rows( [ (0) x ( 3 * $n ) ], $n ) );
    $v{corr}      = [ @v{qw(pos_c vel_c)} ];
    return [ @v{ split q{ }, $args } ], [ @v{ split q{ }, $changed } ];
}

sub result_of {
    my ( $got, $changed ) = @_;
    return flat($changed)               if $changed && @{$changed};
    return flat( @{$got}{qw(pos vel)} ) if ref $got eq 'HASH';
    return flat($got);
}

sub numbers {
    my ($hex) = @_;
    return map { unpack 'd>', pack 'H16', $_ } split /,/x, $hex;
}

sub load_cases {
    my ( %seen, @cases );
    if ( open my $fh, '<', $RESULTS ) {
        my @lines = <$fh>;
        close $fh or Carp::croak("close: $!");
        for my $line (@lines) {
            chomp $line;
            my ( $tag, $prec, $name, $case, $in, $out, $status ) = split /\t/x, $line;
            next if !$tag || $tag ne 'R' || !$SPEC{$name} || $status ne '0';
            next
                if @{ $seen{"$prec $name"} ||= [] } >= 2
                || grep { $_ eq $in } @{ $seen{"$prec $name"} };
            push @{ $seen{"$prec $name"} }, $in;
            push @cases,                    [ $prec, $name, $case, $in, $out ];
        }
    }
    return ( \%seen, \@cases );
}
my ( $seen, $cases ) = load_cases();

subtest 'the Rust bits for the test inputs' => sub {
    ok( @{$cases}, "results file $RESULTS holds cases" );
    for my $name (@NAMES) {
        is( scalar @{ $seen->{"$_ $name"} || [] }, 2, "$name $_ has two distinct Rust inputs" )
            for qw(f64 f32);
    }
    for my $case ( @{$cases} ) {
        my ( $prec, $name, $label, $in, $out ) = @{$case};
        my ( $args, $changed ) = call_for( $name, $in eq '-' ? () : numbers($in) );
        my $fn   = Math::RiceMath::Nbody->can( $name . ( $prec eq 'f32' ? '_f32' : q{} ) );
        my $pack = $prec eq 'f32' ? 'f*' : 'd*';
        my @want = $out eq '-'    ? ()   : numbers($out);
        is( unpack( 'H*', pack $pack, result_of( $fn->( @{$args} ), $changed ) ),
            unpack( 'H*', pack $pack, @want ),
            "$name $prec $label"
        );
    }
};

subtest 'error classes and the fields of the C detail' => sub {
    my $z    = sub { [ [ 0, 0, 0 ] ] };
    my $one  = sub { [ 1, 0, 0 ] };
    my %call = (
        invariants => [ sub { Math::RiceMath::Nbody::momentum( [-1], $z->() ) }, 'mu' ],
        jacobi     =>
            [ sub { Math::RiceMath::Nbody::kepler_drift( -1, $one->(), $one->(), 0.1 ) }, 'gm' ],
        leapfrog => [
            sub { Math::RiceMath::Nbody::leapfrog_kdk( [-1], $z->(), $z->(), $z->(), 0, 0, 0 ) },
            'mu'
        ],
        timescales => [ sub { Math::RiceMath::Nbody::hill_radius( 0, 0.1, 0.001, 1 ) }, 'a' ],
    );
    for my $module ( sort keys %call ) {
        my $error = dies { $call{$module}[0]->() };
        isa_ok( $error, ['Math::RiceMath::Nbody::Error::InvalidInput'], $module );
        is( [ $error->status & 255, $error->kind, $error->kind_name ],
            [ 1,                    1,            'invalid_input' ],
            "$module kind"
        );
        like( "$error", qr/\Q@{[ $error->reason ]}\E/x, "$module message" );
        is( $error->field, $call{$module}[1], "$module field" );
        unlike( $error->reason, qr/\0/x, "$module reason has no C padding" );
    }
};

subtest 'a malformed corr is rejected before FFI' => sub {
    like(
        dies {
            Math::RiceMath::Nbody::leapfrog_kdk_compensated(
                [1],
                [ [ 0, 0, 0 ] ],
                [ [ 0, 0, 0 ] ],
                [ [ 0, 0, 0 ] ],
                [ [ 0, 0, 0 ] ],
                0, 0, 0
            )
        },
        qr/expected[ ]\[pos_c,[ ]vel_c\]/x,
        'corr has two arrays'
    );
};

subtest 'every exported name has POD' => sub {
    my $text = do { local ( @ARGV, $/ ) = $INC{'Math/RiceMath/Nbody.pm'}; <> };
    for my $name (@NAMES) {
        ok( Math::RiceMath::Nbody->can($name), "$name is defined" );
        like( $text, qr/^=(?:item|head2)\s+[^\n]*\b\Q$name\E\b/mx,       "POD for $name" );
        like( $text, qr/^=(?:item|head2)\s+[^\n]*\b\Q${name}_f32\E\b/mx, "POD for ${name}_f32" );
    }
    my %exported = map { $_ => 1 } @Math::RiceMath::Nbody::EXPORT_OK;
    ok( $exported{$_} && $exported{"${_}_f32"}, "$_ is in EXPORT_OK" ) for @NAMES;
};

done_testing;

1;
