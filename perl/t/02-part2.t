package main;

use strict;
use warnings;
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/lib";
use Guard ();

BEGIN {
    my $why = Guard::missing(qw(platypus library));
    plan skip_all => $why if defined $why;
}

use Math::RiceMath::Nbody ();

# Expected bits: one run of the Rust fixture_results example (hex f64 bits; f32 via pack 'f').
my $RESULTS = $ENV{RICEMATH_NBODY_RESULTS} || 'target/perl/fixture_results.tsv';
plan skip_all => 'Rust fixture results file required (repository checkout)' if !-r $RESULTS;
my @NAMES = qw(kick drift add sub scale dot cross norm closest_pair linear_closest_approach
    linear_collision_time merge_pair changeover_weight changeover_weight_derivative
    mutual_hill_radius accelerations energy yoshida4 yoshida6 triple_jump6 triple_jump8 suzuki4 suzuki6);
my %IS_NAME = map { $_ => 1 } @NAMES;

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
    return ( [ vec3($in), vec3($in), vec3($in), vec3($in), @in ] ) if $name =~ /^linear/x;
    return ( [ shift @in, vec3($in), vec3($in), shift @in, vec3($in), vec3($in) ] )
        if $name eq 'merge_pair';
    return ( [ vec3($in), vec3($in) ] ) if $name =~ /^(add|sub|cross|dot)$/x;
    return ( [ \@in ] )                 if $name eq 'norm';
    return ( [ shift @in, vec3($in) ] ) if $name eq 'scale';
    return ( [@in] )                    if $name =~ /^(changeover|mutual)/x;
    my $n = shift @in;
    return ( [ rows( $in, $n ) ] ) if $name eq 'closest_pair';

    if ( $name =~ /^(kick|drift)$/x ) {
        my ( $h, $first ) = ( shift @in, rows( $in, $n ) );
        return ( [ $first, rows( $in, $n ), $h ], [$first] );
    }
    my @scalars = splice @in, 0, $name =~ /^(accelerations|energy)$/x ? 1 : 3;
    my @mu      = splice @in, 0, $n;
    my $pos     = rows( $in, $n );
    my $vel     = $name eq 'accelerations' ? undef : rows( $in, $n );
    my $acc     = rows( [ (0) x ( 3 * $n ) ], $n );
    return ( [ \@mu, $pos, $scalars[0], $acc ], [$acc] ) if $name eq 'accelerations';
    return ( [ \@mu, $pos, $vel, $scalars[0] ] ) if $name eq 'energy';
    return ( [ \@mu, $pos, $vel, $acc, @scalars ], [ $pos, $vel, $acc ] );
}

sub result_of {
    my ( $got, $changed ) = @_;
    return flat($changed) if $changed;
    return flat( @{$got}{ grep { exists $got->{$_} } qw(i j time distance mu pos vel) } )
        if ref $got eq 'HASH';
    return flat($got);
}

sub load_cases {
    my ( %seen, @cases );
    if ( open my $fh, '<', $RESULTS ) {
        my @lines = ( <$fh>, <DATA> );
        close $fh;
        for my $line (@lines) {
            chomp $line;
            my ( $tag, $prec, $name, $case, $in, $out, $status ) = split /\t/x, $line;
            next if !$tag || $tag ne 'R' || !$IS_NAME{$name} || $status ne '0';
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

sub numbers {
    my ($hex) = @_;
    return map { unpack 'd>', pack 'H16', $_ } split /,/x, $hex;
}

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
    my %call = (
        stages =>
            [ sub { Math::RiceMath::Nbody::kick( undef, $z->(), 0.5 ) }, 'vel', 'NullPointer', 3 ],
        vector    => [ sub { Math::RiceMath::Nbody::norm(undef) }, 'a', 'NullPointer', 3 ],
        encounter => [ sub { Math::RiceMath::Nbody::changeover_weight( -1, 1 ) }, 'r' ],
        gravity   =>
            [ sub { Math::RiceMath::Nbody::accelerations( [-1], $z->(), 0, $z->() ) }, 'mu' ],
        composition => [
            sub { Math::RiceMath::Nbody::yoshida4( [-1], $z->(), $z->(), $z->(), 0, 0, 0 ) }, 'mu'
        ],
    );
    for my $module ( sort keys %call ) {
        my $error = dies { $call{$module}[0]->() };
        my $kind  = $call{$module}[3] || 1;
        my $class = $call{$module}[2] || 'InvalidInput';
        isa_ok( $error, ["Math::RiceMath::Nbody::Error::$class"], $module );
        is( [ $error->status & 255, $error->kind, $error->kind_name, $error->position ],
            [   $kind, $kind,
                $kind == 3 ? 'null_pointer' : 'invalid_input',
                ( $error->status >> 8 ) - 1
            ],
            "$module kind"
        );
        like( "$error", qr/\Q@{[ $error->reason ]}\E/x, "$module message" );
        is( $error->field, $call{$module}[1], "$module field" ) if defined $call{$module}[1];
        is( $error->set,   0,                 "$module has no numeric context flags" );
        is( [ map { $error->$_() } qw(expected found index expected_value found_value) ],
            [ (undef) x 5 ],
            "$module omits unset numeric context"
        );
        unlike( $error->reason, qr/\0/x, "$module reason has no C padding" );
    }
};

subtest 'short vectors and malformed rows are rejected before FFI' => sub {
    like(
        dies { Math::RiceMath::Nbody::norm( [1] ) },
        qr/three[ ]vector[ ]components/x,
        'a short fixed vector cannot reach C'
    );
    like(
        dies { Math::RiceMath::Nbody::kick( [ [1] ], [ [ 1, 2, 3 ] ], 1 ) },
        qr/rows[ ]of[ ]three[ ]components/x,
        'a short body row cannot reach C'
    );
};

subtest 'a missing library throws LibraryNotFound' => sub {
    my $code = join q{ },
        q{BEGIN { $ENV{RICEMATH_NBODY_LIB} = '/nonexistent/lib.so' }},
        q{use Math::RiceMath::Nbody (); eval { Math::RiceMath::Nbody::norm( [ 1, 0, 0 ] ) };},
        q{exit( ref $@ && $@->isa('Math::RiceMath::Nbody::Error::LibraryNotFound') ? 0 : 1 );};
    is( system( $^X, ( map {"-I$_"} grep { !ref } @INC ), '-e', $code ), 0, 'LibraryNotFound' );
};

subtest 'every exported name has POD' => sub {
    my $text = do { local ( @ARGV, $/ ) = $INC{'Math/RiceMath/Nbody.pm'}; <> };
    is( scalar @Math::RiceMath::Nbody::EXPORT_OK, 2 * ( @NAMES + 21 ), 'two names per function' );
    like( $text, qr/^=(?:item|head2)\s+[^\n]*\b\Q$_\E\b/mx, "POD for $_" )
        for @Math::RiceMath::Nbody::EXPORT_OK;
    like( $text, qr/^=head1[ ]ERRORS/mx, 'POD for ERRORS' );
};

done_testing;

1;

# Additional input bits from one native Rust call per precision; every float input
# is doubled (body counts unchanged) from the first successful generator case.
__DATA__
R	f64	merge_pair	second_input	4010000000000000,0000000000000000,0000000000000000,0000000000000000,4000000000000000,0000000000000000,0000000000000000,4018000000000000,4024000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,4000000000000000	4024000000000000,4018000000000000,0000000000000000,0000000000000000,3fe999999999999a,0000000000000000,3ff3333333333333	0
R	f32	merge_pair	second_input	4010000000000000,0000000000000000,0000000000000000,0000000000000000,4000000000000000,0000000000000000,0000000000000000,4018000000000000,4024000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,4000000000000000	4024000000000000,4018000000000000,0000000000000000,0000000000000000,3fe9999980000000,0000000000000000,3ff3333340000000	0
R	f64	kick	second_input	3ff0000000000000,4000000000000000,3ff0000000000000,bfe0000000000000,4010000000000000,4000000000000000,4010000000000000,bff0000000000000	4014000000000000,401e000000000000,4000000000000000	0
R	f32	kick	second_input	3ff0000000000000,4000000000000000,3ff0000000000000,bfe0000000000000,4010000000000000,4000000000000000,4010000000000000,bff0000000000000	4014000000000000,401e000000000000,4000000000000000	0
R	f64	drift	second_input	3ff0000000000000,4000000000000000,3ff0000000000000,bfe0000000000000,4010000000000000,4000000000000000,4010000000000000,bff0000000000000	4014000000000000,401e000000000000,4000000000000000	0
R	f32	drift	second_input	3ff0000000000000,4000000000000000,3ff0000000000000,bfe0000000000000,4010000000000000,4000000000000000,4010000000000000,bff0000000000000	4014000000000000,401e000000000000,4000000000000000	0
R	f64	add	second_input	3ff0000000000000,bfe0000000000000,4010000000000000,4000000000000000,4010000000000000,bff0000000000000	4008000000000000,400c000000000000,4008000000000000	0
R	f32	add	second_input	3ff0000000000000,bfe0000000000000,4010000000000000,4000000000000000,4010000000000000,bff0000000000000	4008000000000000,400c000000000000,4008000000000000	0
R	f64	sub	second_input	3ff0000000000000,bfe0000000000000,4010000000000000,4000000000000000,4010000000000000,bff0000000000000	bff0000000000000,c012000000000000,4014000000000000	0
R	f32	sub	second_input	3ff0000000000000,bfe0000000000000,4010000000000000,4000000000000000,4010000000000000,bff0000000000000	bff0000000000000,c012000000000000,4014000000000000	0
R	f64	scale	second_input	4000000000000000,3ff0000000000000,bfe0000000000000,4010000000000000	4000000000000000,bff0000000000000,4020000000000000	0
R	f32	scale	second_input	4000000000000000,3ff0000000000000,bfe0000000000000,4010000000000000	4000000000000000,bff0000000000000,4020000000000000	0
R	f64	dot	second_input	3ff0000000000000,bfe0000000000000,4010000000000000,4000000000000000,4010000000000000,bff0000000000000	c010000000000000	0
R	f32	dot	second_input	3ff0000000000000,bfe0000000000000,4010000000000000,4000000000000000,4010000000000000,bff0000000000000	c010000000000000	0
R	f64	cross	second_input	3ff0000000000000,bfe0000000000000,4010000000000000,4000000000000000,4010000000000000,bff0000000000000	c02f000000000000,4022000000000000,4014000000000000	0
R	f32	cross	second_input	3ff0000000000000,bfe0000000000000,4010000000000000,4000000000000000,4010000000000000,bff0000000000000	c02f000000000000,4022000000000000,4014000000000000	0
R	f64	norm	second_input	3ff0000000000000,bfe0000000000000,4010000000000000	40109cfdcd8ed009	0
R	f32	norm	second_input	3ff0000000000000,bfe0000000000000,4010000000000000	40109cfdc0000000	0
