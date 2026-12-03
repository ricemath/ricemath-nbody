use strict;
use warnings;
use Test2::V0;

use Math::RiceMath::Nbody ();

# The expected bits come from one run of the Rust functions (the fixture_results example
# of the gate, native Rust, never this binding): hex of the f64 bits; f32 via pack 'f'.
my $RESULTS = $ENV{RICEMATH_NBODY_RESULTS} || 'target/perl/fixture_results.tsv';
my @NAMES   = qw(kick drift add sub scale dot cross norm closest_pair linear_closest_approach
    linear_collision_time merge_pair changeover_weight changeover_weight_derivative
    mutual_hill_radius accelerations energy yoshida4 triple_jump6 triple_jump8 suzuki4 suzuki6);
my %IS_NAME = map { $_ => 1 } @NAMES;

sub rows { my ( $l, $n ) = @_; return [ map { [ splice @{$l}, 0, 3 ] } 1 .. $n ] }
sub vec  { return [ splice @{ $_[0] }, 0, 3 ] }
sub flat { return map { ref $_ ? flat( @{$_} ) : defined $_ ? $_ : () } @_ }

# Gives the Perl arguments and the arrays that the function changes, from the flat input.
sub call_for {
    my ( $name, @in ) = @_;
    my $in = \@in;
    return ( [ vec($in), vec($in), vec($in), vec($in), @in ] ) if $name =~ /^linear/;
    return ( [ shift @in, vec($in), vec($in), shift @in, vec($in), vec($in) ] ) if $name eq 'merge_pair';
    return ( [ vec($in), vec($in) ] ) if $name =~ /^(add|sub|cross|dot)$/;
    return ( [ \@in ] ) if $name eq 'norm';
    return ( [ shift @in, vec($in) ] ) if $name eq 'scale';
    return ( [@in] ) if $name =~ /^(changeover|mutual)/;
    my $n = shift @in;
    return ( [ rows( $in, $n ) ] ) if $name eq 'closest_pair';
    if ( $name =~ /^(kick|drift)$/ ) {
        my $h = shift @in;
        my @both = ( rows( $in, $n ), rows( $in, $n ) );
        return ( [ @both, $h ], [ $both[0] ] );
    }
    my @scalars = splice @in, 0, $name =~ /^(accelerations|energy)$/ ? 1 : 3;
    my @mu  = splice @in, 0, $n;
    my $pos = rows( $in, $n );
    my $vel = $name eq 'accelerations' ? undef : rows( $in, $n );
    my $acc = rows( [ (0) x ( 3 * $n ) ], $n );
    return ( [ \@mu, $pos, $scalars[0], $acc ], [$acc] ) if $name eq 'accelerations';
    return ( [ \@mu, $pos, $vel, $scalars[0] ] ) if $name eq 'energy';
    return ( [ \@mu, $pos, $vel, $acc, @scalars ], [ $pos, $vel, $acc ] );
}

sub result_of {
    my ( $name, $got, $changed ) = @_;
    my %key = ( closest_pair => [qw(i j distance)], linear_closest_approach => [qw(time distance)], merge_pair => [qw(mu pos vel)] );
    return flat($changed) if $changed;
    return flat( @{$got}{ @{ $key{$name} } } ) if $key{$name};
    return flat($got);
}

my ( %seen, @cases );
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

sub numbers { return map { unpack 'd>', pack 'H16', $_ } split /,/, $_[0] }

subtest 'the Rust bits for the test inputs' => sub {
    ok( @cases, "results file $RESULTS holds cases" );
    for my $name (@NAMES) {
        ok( $seen{"$_ $name"}, "$name $_ has a Rust result" ) for qw(f64 f32);
    }
    for my $case (@cases) {
        my ( $prec, $name, $label, $in, $out ) = @{$case};
        my ( $args, $changed ) = call_for( $name, $in eq '-' ? () : numbers($in) );
        my $fn   = Math::RiceMath::Nbody->can( $name . ( $prec eq 'f32' ? '_f32' : q{} ) );
        my $pack = $prec eq 'f32' ? 'f*' : 'd*';
        my @want = $out eq '-' ? () : numbers($out);
        is( unpack( 'H*', pack $pack, result_of( $name, $fn->( @{$args} ), $changed ) ), unpack( 'H*', pack $pack, @want ), "$name $prec $label" );
    }
};

subtest 'error classes and the fields of the C detail' => sub {
    my $z = sub { [ [ 0, 0, 0 ] ] };
    my %call = (
        stages      => [ sub { Math::RiceMath::Nbody::kick( $z->(), [ [ 0, 0, 0 ], [ 0, 0, 0 ] ], 0.5 ) }, undef ],
        encounter   => [ sub { Math::RiceMath::Nbody::changeover_weight( -1, 1 ) }, 'r' ],
        gravity     => [ sub { Math::RiceMath::Nbody::accelerations( [-1], $z->(), 0, $z->() ) }, 'mu' ],
        composition => [ sub { Math::RiceMath::Nbody::yoshida4( [-1], $z->(), $z->(), $z->(), 0, 0, 0 ) }, 'mu' ],
    );
    for my $module ( sort keys %call ) {
        my ( $code, $field ) = @{ $call{$module} };
        my $error = dies { $code->() };
        isa_ok( $error, 'Math::RiceMath::Nbody::Error::InvalidInput', $module );
        is( [ $error->status & 255, $error->kind, $error->kind_name ], [ 1, 1, 'invalid_input' ], "$module kind" );
        is( $error->position, ( $error->status >> 8 ) - 1, "$module position" );
        like( "$error", qr/\Q@{[ $error->reason ]}\E/, "$module message" );
        is( $error->field, $field, "$module field" ) if defined $field;
    }
};

subtest 'a missing library throws LibraryNotFound' => sub {
    my $code = q{BEGIN { $ENV{RICEMATH_NBODY_LIB} = '/nonexistent/lib.so' }
        use Math::RiceMath::Nbody (); eval { Math::RiceMath::Nbody::norm( [ 1, 0, 0 ] ) };
        exit( ref $@ && $@->isa('Math::RiceMath::Nbody::Error::LibraryNotFound') ? 0 : 1 );};
    is( system( $^X, ( map { "-I$_" } grep { !ref } @INC ), '-e', $code ), 0, 'LibraryNotFound' );
};

subtest 'every exported name has POD' => sub {
    open my $fh, '<', $INC{'Math/RiceMath/Nbody.pm'} or die "POD: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh;
    is( scalar @Math::RiceMath::Nbody::EXPORT_OK, 2 * @NAMES, 'two names per function' );
    like( $text, qr/^=item\s+[^\n]*\b\Q$_\E\b/m, "POD for $_" ) for @Math::RiceMath::Nbody::EXPORT_OK;
    like( $text, qr/^=head1 ERRORS/m, 'POD for ERRORS' );
};

done_testing;
