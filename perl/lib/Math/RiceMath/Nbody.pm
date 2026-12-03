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
my @COMPOSITION = ( 'm:mu w:pos w:vel w:acc s:softening s:dt i:steps', q{} );
my @TABLE       = (
    [ kick => 'w:vel v:acc s:h',  q{} ],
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
    [ accelerations => 'm:mu v:pos s:softening w:acc',   q{} ],
    [ energy        => 'm:mu v:pos v:vel s:softening',   'o1' ],
    ( map { [ $_, @COMPOSITION ] } qw(yoshida4 triple_jump6 triple_jump8 suzuki4 suzuki6) ),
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
    my $slot = _pointer( $call, pack( $call->{pack} . q{*}, _flat( [ $kind eq 'x' || $kind eq 'm' ? @{$value} : $value->@* ] ) ) );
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
        my $size = $letter eq 'J' ? length pack 'J', 0 : length pack $call->{pack}, 0;
        push @{ $call->{slots} }, [ $letter, _pointer( $call, "\0" x ( $size * $count ) ) ];
    }
    return;
}

sub _copy_back {
    my ($call) = @_;
    for my $back ( @{ $call->{back} } ) {
        my @flat = unpack $call->{pack} . q{*}, $call->{keep}[ $back->[0] ];
        $_ = [ splice @flat, 0, 3 ] for @{ $back->[1] };
    }
    return;
}

sub _throw {
    my ( $name, $code, $detail ) = @_;
    my $kind = Math::RiceMath::Nbody::FFI::kind($code);
    my $set  = $detail->set;
    my %field = (
        status => $code, kind => $kind, set => $set,
        kind_name => Math::RiceMath::Nbody::FFI::kind_name($code),
        field     => $detail->field,
        reason    => $detail->reason,
        position  => ( $code >> 8 ) ? ( $code >> 8 ) - 1 : undef,
    );
    my @number = ( [ 1, 'expected' ], [ 2, 'found' ], [ 4, 'index' ], [ 8, 'expected_value' ], [ 16, 'found_value' ] );
    for my $item (@number) {
        my $method = $item->[1];
        $field{$method} = $detail->$method if $set & $item->[0];
    }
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
    my @kind = map { [ split /:/ ] } split ' ', $spec;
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

    use Math::RiceMath::Nbody qw(dot norm leapfrog_free);
    my $d = dot( [ 1, 2, 3 ], [ 4, 5, 6 ] );

=head1 DESCRIPTION

This module binds the C library built by the C<capi/> crate with FFI::Platypus.
Each function has an C<_f32> twin that works in single precision. A vector is an
array ref of three numbers; a list of bodies is an array ref of three-number array
refs; C<mu> is an array ref of numbers. An array that the Rust function changes in
place (C<pos>, C<vel>, C<acc>) is updated in place, also when an error is thrown.

=head1 FUNCTIONS

Stages:

=over 4

=item kick, kick_f32 (vel, acc, h)

Changes C<vel> by C<acc * h>.

=item drift, drift_f32 (pos, vel, h)

Changes C<pos> by C<vel * h>.

=back

Vector helpers (each returns a vector or a number):

=over 4

=item add, add_f32 (a, b)

The sum, an array ref.

=item sub, sub_f32 (a, b)

The difference, an array ref.

=item scale, scale_f32 (s, a)

The scaled vector, an array ref.

=item dot, dot_f32 (a, b)

The dot product.

=item cross, cross_f32 (a, b)

The cross product, an array ref.

=item norm, norm_f32 (a)

The length.

=back

Encounters:

=over 4

=item closest_pair, closest_pair_f32 (pos)

A hash ref with C<i>, C<j> and C<distance>.

=item linear_closest_approach, linear_closest_approach_f32 (r1, v1, r2, v2, dt)

A hash ref with C<time> and C<distance>.

=item linear_collision_time, linear_collision_time_f32 (r1, v1, r2, v2, radius_sum, dt)

The time, or undef when there is no collision.

=item merge_pair, merge_pair_f32 (mu1, r1, v1, mu2, r2, v2)

A hash ref with C<mu>, C<pos> and C<vel>.

=item changeover_weight, changeover_weight_f32 (r, r_crit)

The weight.

=item changeover_weight_derivative, changeover_weight_derivative_f32 (r, r_crit)

The derivative of the weight.

=item mutual_hill_radius, mutual_hill_radius_f32 (a1, a2, mu1, mu2, mu_central)

The mutual Hill radius.

=back

Gravity:

=over 4

=item accelerations, accelerations_f32 (mu, pos, softening, acc)

Writes the accelerations into C<acc>.

=item energy, energy_f32 (mu, pos, vel, softening)

The total energy.

=back

Composition integrators, all with (mu, pos, vel, acc, softening, dt, steps); they
advance C<pos> and C<vel> in place:

=over 4

=item yoshida4, yoshida4_f32

=item triple_jump6, triple_jump6_f32

=item triple_jump8, triple_jump8_f32

=item suzuki4, suzuki4_f32

=item suzuki6, suzuki6_f32

=back

=head1 ERRORS

A non-zero C code throws an object of a subclass of
L<Math::RiceMath::Nbody::Error>: C<InvalidInput>, C<NoValue>, C<NullPointer>,
C<Panic> or C<UnknownError>. The object holds the C code in C<status>, the kind,
the core field name, the reason, the argument position and the number fields that
the C detail marks as set. A missing library throws C<LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
