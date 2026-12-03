package Math::RiceMath::Nbody;

use strict;
use warnings;

our $VERSION = '0.1.0';

use Carp ();
use Exporter 'import';
use FFI::Platypus::Buffer ();
use Math::RiceMath::Nbody::Error ();
use Math::RiceMath::Nbody::FFI   ();

# Argument kinds: s scalar, i step count, m flat list with a length, v and w lists of
# three-value rows with a length (w is written back), x one three-value vector.
# Out kinds: o1 scalar, o2 time and distance, o3 vector, o7 merged body, pair, coll.
my $COMP = 'm:mu w:pos w:vel w:acc s:softening s:dt i:steps';
my @TABLE = (
    [ kick => 'w:vel v:acc s:h', q{} ],
    [ drift => 'w:pos v:vel s:h', q{} ],
    [ add   => 'x:a x:b',         'o3' ],
    [ sub   => 'x:a x:b',         'o3' ],
    [ scale => 's:s x:a',         'o3' ],
    [ dot   => 'x:a x:b',         'o1' ],
    [ cross => 'x:a x:b',         'o3' ],
    [ norm  => 'x:a',             'o1' ],
    [ closest_pair => 'v:pos', 'pair' ],
    [ linear_closest_approach => 'x:r1 x:v1 x:r2 x:v2 s:dt', 'o2' ],
    [ linear_collision_time   => 'x:r1 x:v1 x:r2 x:v2 s:radius_sum s:dt', 'coll' ],
    [ merge_pair => 's:mu1 x:r1 x:v1 s:mu2 x:r2 x:v2', 'o7' ],
    [ changeover_weight            => 's:r s:r_crit', 'o1' ],
    [ changeover_weight_derivative => 's:r s:r_crit', 'o1' ],
    [ mutual_hill_radius => 's:a1 s:a2 s:mu1 s:mu2 s:mu_central', 'o1' ],
    [ accelerations => 'm:mu v:pos s:softening w:acc', q{} ],
    [ energy        => 'm:mu v:pos v:vel s:softening', 'o1' ],
    ( map { [ $_, $COMP, q{} ] } qw(yoshida4 triple_jump6 triple_jump8 suzuki4 suzuki6) ),
);

# Output buffers: [ pack letter, count ] ; J is size_t, T is the float type.
my %OUT = (
    o1   => [ [ T => 1 ] ],
    o2   => [ [ T => 2 ] ],
    o3   => [ [ T => 3 ] ],
    o7   => [ [ T => 7 ] ],
    pair => [ [ J => 1 ], [ J => 1 ], [ T => 1 ] ],
    coll => [ [ J => 1 ], [ T => 1 ] ],
);

my %SHAPE = (
    o1   => sub { $_[0][0][0] },
    o2   => sub { { time => $_[0][0][0], distance => $_[0][0][1] } },
    o3   => sub { [ @{ $_[0][0] } ] },
    o7   => sub { { mu => $_[0][0][0], pos => [ @{ $_[0][0] }[ 1 .. 3 ] ], vel => [ @{ $_[0][0] }[ 4 .. 6 ] ] } },
    pair => sub { { i => $_[0][0][0], j => $_[0][1][0], distance => $_[0][2][0] } },
    coll => sub { $_[0][0][0] ? $_[0][1][0] : undef },
);

sub _flat { return map { ref $_ ? @{$_} : $_ } @{ $_[0] } }

# Adds a pointer argument over a private buffer; the buffer is kept alive in $call.
sub _pointer {
    my ( $call, $bytes ) = @_;
    push @{ $call->{keep} }, $bytes;
    push @{ $call->{types} }, 'opaque';
    push @{ $call->{args} }, FFI::Platypus::Buffer::scalar_to_pointer( $call->{keep}[-1] );
    return $#{ $call->{keep} };
}

sub _input {
    my ( $call, $kind, $value ) = @_;
    my ( $types, $args ) = @{$call}{qw(types args)};
    if ( $kind eq 's' || $kind eq 'i' ) {
        push @{$types}, $kind eq 'i' ? 'uint32' : $call->{scalar};
        push @{$args}, $value;
        return;
    }
    my $slot = _pointer( $call, pack( $call->{pack} . q{*}, _flat($value) ) );
    return if $kind eq 'x';
    push @{$types}, 'size_t';
    push @{$args}, scalar @{$value};
    push @{ $call->{back} }, [ $slot, $value ] if $kind eq 'w';
    return;
}

sub _output {
    my ( $call, $out ) = @_;
    for my $part ( @{ $OUT{$out} || [] } ) {
        my ( $letter, $count ) = @{$part};
        my $size = length pack $letter eq 'J' ? 'J' : $call->{pack}, 0;
        push @{ $call->{slots} }, [ $letter, _pointer( $call, "\0" x ( $size * $count ) ) ];
    }
    return;
}

sub _copy_back {
    my ($call) = @_;
    for my $back ( @{ $call->{back} } ) {
        my @flat = unpack $call->{pack} . q{*}, $call->{keep}[ $back->[0] ];
        @{$_} = splice @flat, 0, 3 for @{ $back->[1] };
    }
    return;
}

sub _throw {
    my ( $name, $code, $detail ) = @_;
    my ( $kind, $set ) = ( Math::RiceMath::Nbody::FFI::kind($code), $detail->set );
    my %field = (
        status => $code, kind => $kind, set => $set,
        kind_name => Math::RiceMath::Nbody::FFI::kind_name($code),
        field     => $detail->field,
        reason    => $detail->reason,
        position  => ( $code >> 8 ) ? ( $code >> 8 ) - 1 : undef,
    );
    my @number = ( [ 1, 'expected' ], [ 2, 'found' ], [ 4, 'index' ], [ 8, 'expected_value' ], [ 16, 'found_value' ] );
    $set & $_->[0] and $field{ $_->[1] } = $detail->${ \$_->[1] } for @number;
    $field{message} = "$name: $field{reason} (field $field{field}, status $code)";
    Math::RiceMath::Nbody::Error->class_for_kind($kind)->throw(%field);
    return;
}

sub _decode {
    my ( $call, $out ) = @_;
    return if !$out;
    my @value = map { [ unpack $_->[0] eq 'J' ? 'J*' : $call->{pack} . q{*}, $call->{keep}[ $_->[1] ] ] } @{ $call->{slots} };
    return $SHAPE{$out}->( \@value );
}

sub _make {
    my ( $name, $spec, $out, $suffix ) = @_;
    my @kind  = map { [ split /:/ ] } split ' ', $spec;
    my $cname = "rm_nbody_$name$suffix";
    return sub {
        Carp::croak( "$name: expected " . scalar(@kind) . ' arguments' ) if @_ != @kind;
        my $call = { types => [], args => [], keep => [], slots => [], back => [],
            pack => $suffix ? 'f' : 'd', scalar => $suffix ? 'float' : 'double' };
        _input( $call, $kind[$_][0], $_[$_] ) for 0 .. $#kind;
        _output( $call, $out );
        my $detail = Math::RiceMath::Nbody::Detail->new;
        push @{ $call->{args} }, $detail;
        my $code = Math::RiceMath::Nbody::FFI::call( $cname, $call->{types}, $call->{args} );
        _copy_back($call);
        _throw( $name, $code, $detail ) if $code;
        return _decode( $call, $out );
    };
}

our @EXPORT_OK;
for my $row (@TABLE) {
    for my $suffix ( q{}, '_f32' ) {
        my $public = "$row->[0]$suffix";
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- installs the public subs from the table
        no strict 'refs';
        *{ __PACKAGE__ . "::$public" } = _make( @{$row}, $suffix );
        push @EXPORT_OK, $public;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Nbody - Perl binding of the ricemath-nbody C library

=head1 SYNOPSIS

    use Math::RiceMath::Nbody qw(dot);
    my $d = dot( [ 1, 2, 3 ], [ 4, 5, 6 ] );

=head1 DESCRIPTION

Binds the C library of the C<capi/> crate with FFI::Platypus. Each function has an
C<_f32> twin. A vector is an array ref of three numbers, a list of bodies an array ref
of such vectors, C<mu> an array ref. Arrays that the core changes (C<pos>, C<vel>,
C<acc>) are updated in place, also when an error is thrown.

=head1 FUNCTIONS

=over 4

=item kick, kick_f32 (vel, acc, h); drift, drift_f32 (pos, vel, h)

Stages: change C<vel> by C<acc * h>, C<pos> by C<vel * h>.

=item add, add_f32, sub, sub_f32, cross, cross_f32 (a, b); scale, scale_f32 (s, a)

Vector results, array refs.

=item dot, dot_f32 (a, b); norm, norm_f32 (a)

Numbers.

=item closest_pair, closest_pair_f32 (pos)

Hash ref C<i>, C<j>, C<distance>.

=item linear_closest_approach, linear_closest_approach_f32 (r1, v1, r2, v2, dt)

Hash ref C<time>, C<distance>.

=item linear_collision_time, linear_collision_time_f32 (r1, v1, r2, v2, radius_sum, dt)

The time, or undef.

=item merge_pair, merge_pair_f32 (mu1, r1, v1, mu2, r2, v2)

Hash ref C<mu>, C<pos>, C<vel>.

=item changeover_weight, changeover_weight_f32, changeover_weight_derivative, changeover_weight_derivative_f32 (r, r_crit)

Numbers.

=item mutual_hill_radius, mutual_hill_radius_f32 (a1, a2, mu1, mu2, mu_central)

A number.

=item accelerations, accelerations_f32 (mu, pos, softening, acc); energy, energy_f32 (mu, pos, vel, softening)

Gravity: writes C<acc>; the total energy.

=item yoshida4, triple_jump6, triple_jump8, suzuki4, suzuki6 (mu, pos, vel, acc, softening, dt, steps)

Composition integrators. Twins: yoshida4_f32, triple_jump6_f32, triple_jump8_f32,
suzuki4_f32, suzuki6_f32.

=back

=head1 ERRORS

A non-zero C code throws a subclass of L<Math::RiceMath::Nbody::Error>
(C<InvalidInput>, C<NoValue>, C<NullPointer>, C<Panic>, C<UnknownError>) with the
fields of the C detail. A missing library throws C<LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
