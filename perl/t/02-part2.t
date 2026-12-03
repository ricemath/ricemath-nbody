use strict;
use warnings;
use Test2::V0;

use Math::RiceMath::Nbody ();

# The expected bits come from one run of the Rust functions (the fixture_results example
# of the gate, native Rust, never this binding). Each line is hex of the f64 bits.
# f32 results are compared with pack 'f'.
my $RESULTS = $ENV{RICEMATH_NBODY_RESULTS} || 'target/perl/fixture_results.tsv';

my @NAMES = qw(kick drift add sub scale dot cross norm closest_pair linear_closest_approach
    linear_collision_time merge_pair changeover_weight changeover_weight_derivative
    mutual_hill_radius accelerations energy yoshida4 triple_jump6 triple_jump8 suzuki4 suzuki6);
my %IS_NAME = map { $_ => 1 } @NAMES;

sub numbers { return map { unpack 'd>', pack 'H16', $_ } split /,/, $_[0] }

sub rows_of {
    my ( $list, $n ) = @_;
    return [ map { [ splice @{$list}, 0, 3 ] } 1 .. $n ];
}

# Builds the Perl call for a function from the flat argument list of the result file.
# Returns the arguments and a code that gives the flat result.
sub call_for {
    my ( $name, @in ) = @_;
    my $fn = \&{"Math::RiceMath::Nbody::$name"};
    my %same = map { $_ => 1 } qw(linear_closest_approach linear_collision_time merge_pair
        changeover_weight changeover_weight_derivative mutual_hill_radius);
    if ( $same{$name} ) {
        my @args = $name eq 'merge_pair' ? ( shift @in, [ splice @in, 0, 3 ], [ splice @in, 0, 3 ], shift @in, [ splice @in, 0, 3 ], [ splice @in, 0, 3 ] )
            : ( ( map { [ splice @in, 0, 3 ] } 1 .. ( $name =~ /^linear/ ? 4 : 0 ) ), @in );
        return ( $fn, \@args, undef );
    }
    if ( $name =~ /^(add|sub|cross|dot)$/ ) { return ( $fn, [ [ splice @in, 0, 3 ], [ splice @in, 0, 3 ] ], undef ) }
    if ( $name eq 'norm' ) { return ( $fn, [ [@in] ], undef ) }
    if ( $name eq 'scale' ) { return ( $fn, [ shift @in, [@in] ], undef ) }
    my $n = shift @in;
    if ( $name eq 'closest_pair' ) { return ( $fn, [ rows_of( \@in, $n ) ], undef ) }
    if ( $name =~ /^(kick|drift)$/ ) {
        my $h = shift @in;
        my ( $first, $second ) = ( rows_of( \@in, $n ), rows_of( \@in, $n ) );
        return ( $fn, [ $first, $second, $h ], $first );
    }
    my @scalars = splice @in, 0, $name =~ /^(accelerations|energy)$/ ? 1 : 3;
    my @mu = splice @in, 0, $n;
    my $pos = rows_of( \@in, $n );
    my $vel = $name eq 'accelerations' ? undef : rows_of( \@in, $n );
    my $acc = rows_of( [ (0) x ( 3 * $n ) ], $n );
    my @args =
          $name eq 'accelerations' ? ( \@mu, $pos, $scalars[0], $acc )
        : $name eq 'energy'        ? ( \@mu, $pos, $vel, $scalars[0] )
        :                            ( \@mu, $pos, $vel, $acc, @scalars );
    return ( $fn, \@args, $name eq 'accelerations' ? [$acc] : $name eq 'energy' ? undef : [ $pos, $vel, $acc ] );
}

sub flat { return map { ref $_ eq 'HASH' ? flat( map { $_[0]{$_} } sort keys %{ $_[0] } ) : ref $_ ? flat(@{$_}) : defined $_ ? $_ : () } @_ }

sub expected_shape {
    my ( $name, $got, $changed ) = @_;
    return flat( ref $changed eq 'ARRAY' && ref $changed->[0] && ref $changed->[0][0] ? @{$changed} : $changed ) if $changed;
    return flat( $got->{i}, $got->{j}, $got->{distance} ) if $name eq 'closest_pair';
    return flat( $got->{time}, $got->{distance} ) if $name eq 'linear_closest_approach';
    return flat( @{$got}{qw(mu pos vel)} ) if $name eq 'merge_pair';
    return flat($got);
}

my %seen;
my @cases;
if ( open my $fh, '<', $RESULTS ) {
    while ( my $line = <$fh> ) {
        chomp $line;
        my ( $tag, $prec, $name, $case, $in, $out, $status ) = split /\t/, $line;
        next if !$tag || $tag ne 'R' || !$IS_NAME{$name} || $status ne '0';
        next if @{ $seen{"$prec $name"} ||= [] } >= 2 || grep { $_ eq $in } @{ $seen{"$prec $name"} };
        push @{ $seen{"$prec $name"} }, $in;
        push @cases, [ $prec, $name, $case, $in, $out ];
    }
    close $fh;
}

subtest 'the Rust bits for the test inputs' => sub {
    ok( @cases, "results file $RESULTS holds cases" );
    for my $name (@NAMES) {
        for my $prec (qw(f64 f32)) {
            ok( $seen{"$prec $name"}, "$name $prec has a Rust result" );
        }
    }
    for my $case (@cases) {
        my ( $prec, $name, $label, $in, $out ) = @{$case};
        my $f32  = $prec eq 'f32';
        my $want = $out eq '-' ? [] : [ numbers($out) ];
        my ( $fn, $args, $changed ) = call_for( $name, $in eq '-' ? () : numbers($in) );
        no strict 'refs';
        my $got = &{ \&{ "Math::RiceMath::Nbody::$name" . ( $f32 ? '_f32' : q{} ) } }( @{$args} );
        my @got = expected_shape( $name, $got, $changed );
        my $pack = $f32 ? 'f*' : 'd*';
        is( unpack( 'H*', pack $pack, @got ), unpack( 'H*', pack $pack, @{$want} ), "$name $prec $label" );
    }
};

subtest 'error classes and the fields of the C detail' => sub {
    my $zero = [ [ 0, 0, 0 ] ];
    my @cases = (
        [ 'stages',    sub { Math::RiceMath::Nbody::kick( [ [ 0, 0, 0 ] ], [ [ 0, 0, 0 ], [ 0, 0, 0 ] ], 0.5 ) }, undef ],
        [ 'encounter', sub { Math::RiceMath::Nbody::changeover_weight( -1, 1 ) }, 'r' ],
        [ 'gravity',   sub { Math::RiceMath::Nbody::accelerations( [-1], $zero, 0, [ [ 0, 0, 0 ] ] ) }, 'mu' ],
        [ 'composition', sub { Math::RiceMath::Nbody::yoshida4( [-1], $zero, [ [ 0, 0, 0 ] ], [ [ 0, 0, 0 ] ], 0, 0, 0 ) }, 'mu' ],
    );
    for my $case (@cases) {
        my ( $module, $code, $field ) = @{$case};
        my $error = dies { $code->() };
        isa_ok( $error, 'Math::RiceMath::Nbody::Error::InvalidInput', $module );
        isa_ok( $error, 'Math::RiceMath::Nbody::Error',               $module );
        is( $error->status & 255, 1, "$module status kind" );
        is( $error->kind, 1, "$module kind" );
        is( $error->kind_name, 'invalid_input', "$module kind name" );
        is( $error->position, ( $error->status >> 8 ) - 1, "$module position" );
        like( $error->reason, qr/\S/, "$module reason" );
        like( "$error", qr/\Q@{[ $error->reason ]}\E/, "$module stringifies to the message" );
        is( $error->field, $field, "$module field" ) if defined $field;
    }
    # The vector module has no error path in Rust: it takes fixed arrays and only a null
    # pointer can fail, and Perl never passes one.
    is( Math::RiceMath::Nbody::dot( [ 1, 2, 3 ], [ 1, 0, 0 ] ), 1, 'vector call without error' );
};

subtest 'a missing library throws LibraryNotFound' => sub {
    my $code = qq{BEGIN { \$ENV{RICEMATH_NBODY_LIB} = '/nonexistent/lib.so' }
        use Math::RiceMath::Nbody (); eval { Math::RiceMath::Nbody::norm([1,0,0]) };
        print ref(\$@) eq 'REF' ? ref \$@ : 'other', ' ', ref \$@, "\\n"; exit( \$@->isa('Math::RiceMath::Nbody::Error::LibraryNotFound') ? 0 : 1 )};
    my $status = system $^X, '-Iperl/lib', '-e', $code;
    is( $status, 0, 'LibraryNotFound in a fresh interpreter' );
};

subtest 'every exported name has POD' => sub {
    my $path = $INC{'Math/RiceMath/Nbody.pm'};
    open my $fh, '<', $path or die "$path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh;
    my @export = @Math::RiceMath::Nbody::EXPORT_OK;
    is( scalar @export, 2 * @NAMES, 'two names per function' );
    for my $name (@export) {
        like( $text, qr/^=item\s+[^\n]*\b\Q$name\E\b/m, "POD for $name" );
    }
    like( $text, qr/^=head1 ERRORS/m, 'POD for ERRORS' );
};

done_testing;
