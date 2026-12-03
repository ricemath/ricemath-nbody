package Math::RiceMath::Nbody;

use strict;
use warnings;

our $VERSION = '0.1.0';

use Carp ();
use Exporter 'import';
use Math::RiceMath::Nbody::Error ();
use Math::RiceMath::Nbody::FFI   ();

# Args: s scalar, i step count, m flat list, v and w row lists (w written back), x vector.
# Out: o1 scalar, o2 time and distance, o3 vector, o7 merged body, pair, coll.
my $COMP  = 'm:mu w:pos w:vel w:acc s:softening s:dt i:steps';
# Part 3: c is the pair of compensation arrays [pos_c, vel_c]; o6 and o9 are one C buffer each.
my $SYS   = 'm:mu v:pos v:vel';
my $JAC   = 'm:mu v:pos v:vel w:out_pos w:out_vel';
my $LEAP  = 'm:mu w:pos w:vel w:acc c:corr s:softening s:dt i:steps';
my $WH    = 'm:mu w:pos w:vel w:acc w:jpos w:jvel s:dt i:steps';
my @PART3 = (
    [ momentum                 => 'm:mu v:vel',                       'o3' ],
    [ angular_momentum         => $SYS,                               'o3' ],
    [ center_of_mass           => $SYS,                               'cm' ],
    [ to_center_of_mass_frame  => 'm:mu w:pos w:vel',                 q{} ],
    [ moment_of_inertia        => 'm:mu v:pos',                       'o1' ],
    [ moment_of_inertia_rate   => $SYS,                               'o1' ],
    [ inertia_tensor           => 'm:mu v:pos',                       'o9' ],
    [ to_jacobi                => $JAC,                               q{} ],
    [ from_jacobi              => $JAC,                               q{} ],
    [ kepler_drift             => 's:gm x:pos x:vel s:dt',            'o6' ],
    [ wisdom_holman            => $WH,                                q{} ],
    [ leapfrog_kdk             => $COMP,                              q{} ],
    [ leapfrog_dkd             => $COMP,                              q{} ],
    [ leapfrog_kdk_compensated => $LEAP,                              q{} ],
    [ min_free_fall_time       => 'm:mu v:pos',                       'o1' ],
    [ min_crossing_time        => 'v:pos v:vel',                      'o1' ],
    [ hill_radius              => 's:a s:e s:mu_body s:mu_central',   'o1' ],
    [ virial_ratio             => 'm:mu v:pos v:vel s:softening',     'o1' ],
    [ pair_semi_major_axis     => 's:mu_pair x:dr x:dv',              'o1' ],
    [ pair_eccentricity        => 's:mu_pair x:dr x:dv',              'o1' ],
    [ min_pair_period          => $SYS,                               'o1' ],
);

my @TABLE = (
    [ kick                         => 'w:vel v:acc s:h',                       q{} ],
    [ drift                        => 'w:pos v:vel s:h',                       q{} ],
    [ add                          => 'x:a x:b',                               'o3' ],
    [ sub                          => 'x:a x:b',                               'o3' ],
    [ scale                        => 's:s x:a',                               'o3' ],
    [ dot                          => 'x:a x:b',                               'o1' ],
    [ cross                        => 'x:a x:b',                               'o3' ],
    [ norm                         => 'x:a',                                   'o1' ],
    [ closest_pair                 => 'v:pos',                                 'pair' ],
    [ linear_closest_approach      => 'x:r1 x:v1 x:r2 x:v2 s:dt',              'o2' ],
    [ linear_collision_time        => 'x:r1 x:v1 x:r2 x:v2 s:radius_sum s:dt', 'coll' ],
    [ merge_pair                   => 's:mu1 x:r1 x:v1 s:mu2 x:r2 x:v2',       'o7' ],
    [ changeover_weight            => 's:r s:r_crit',                          'o1' ],
    [ changeover_weight_derivative => 's:r s:r_crit',                          'o1' ],
    [ mutual_hill_radius           => 's:a1 s:a2 s:mu1 s:mu2 s:mu_central',    'o1' ],
    [ accelerations                => 'm:mu v:pos s:softening w:acc',          q{} ],
    [ energy                       => 'm:mu v:pos v:vel s:softening',          'o1' ],
    ( map { [ $_, $COMP, q{} ] } qw(yoshida4 triple_jump6 triple_jump8 suzuki4 suzuki6) ),
    @PART3,
);

my %OUT = (
    o1   => [ [ T => 1 ] ],
    o2   => [ [ T => 2 ] ],
    o3   => [ [ T => 3 ] ],
    o7   => [ [ T => 7 ] ],
    o6   => [ [ T => 6 ] ],
    o9   => [ [ T => 9 ] ],
    cm   => [ [ T => 3 ], [ T => 3 ] ],
    pair => [ [ J => 1 ], [ J => 1 ], [ T => 1 ] ],
    coll => [ [ J => 1 ], [ T => 1 ] ],
);

my %SHAPE = (
    o1 => sub { $_[0][0][0] },
    o2 => sub { { time => $_[0][0][0], distance => $_[0][0][1] } },
    o3 => sub { [ @{ $_[0][0] } ] },
    o7 => sub {
        {   mu  => $_[0][0][0],
            pos => [ @{ $_[0][0] }[ 1 .. 3 ] ],
            vel => [ @{ $_[0][0] }[ 4 .. 6 ] ]
        }
    },
    o6 => sub { { pos => [ @{ $_[0][0] }[ 0 .. 2 ] ], vel => [ @{ $_[0][0] }[ 3 .. 5 ] ] } },
    o9 => sub { [ map { [ @{ $_[0][0] }[ 3 * $_ .. 3 * $_ + 2 ] ] } 0 .. 2 ] },
    cm => sub { { pos => [ @{ $_[0][0] } ], vel => [ @{ $_[0][1] } ] } },
    pair => sub { { i => $_[0][0][0], j => $_[0][1][0], distance => $_[0][2][0] } },
    coll => sub { $_[0][0][0] ? $_[0][1][0] : undef },
);

sub _pointer {
    my ( $call, $bytes ) = @_;
    require FFI::Platypus::Buffer;
    push @{ $call->{keep} },  $bytes;
    push @{ $call->{types} }, 'opaque';
    push @{ $call->{args} },  FFI::Platypus::Buffer::scalar_to_pointer( $call->{keep}[-1] );
    return $#{ $call->{keep} };
}

sub _corr {
    my ( $call, $value ) = @_;
    Carp::croak('expected [pos_c, vel_c]')
        if defined $value && ( ref $value ne 'ARRAY' || @{$value} != 2 );
    _input( $call, 'w', $_ ) for defined $value ? @{$value} : ( undef, undef );
    return;
}

sub _input {
    my ( $call, $kind, $value ) = @_;
    return _corr( $call, $value ) if $kind eq 'c';
    if ( $kind eq 's' || $kind eq 'i' ) {
        push @{ $call->{types} }, $kind eq 'i' ? 'uint32' : $call->{scalar};
        push @{ $call->{args} },  $value;
        return;
    }
    if ( !defined $value ) {
        push @{ $call->{types} }, 'opaque';
        push @{ $call->{args} },  undef;
        if ( $kind ne 'x' ) {
            push @{ $call->{types} }, 'size_t';
            push @{ $call->{args} },  0;
        }
        return;
    }
    Carp::croak('expected an array reference') if ref $value ne 'ARRAY';
    if ( $kind eq 'x' ) {
        Carp::croak('expected three vector components') if @{$value} != 3;
    }
    elsif ( $kind ne 'm' ) {
        Carp::croak('expected rows of three components')
            if grep { ref $_ ne 'ARRAY' || @{$_} != 3 } @{$value};
    }
    my $slot = _pointer( $call, pack $call->{pack} . q{*}, map { ref $_ ? @{$_} : $_ } @{$value} );
    return if $kind eq 'x';
    push @{ $call->{types} }, 'size_t';
    push @{ $call->{args} },  scalar @{$value};
    push @{ $call->{back} },  [ $slot, $value ] if $kind eq 'w';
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
    my ( $kind, $flags ) = ( Math::RiceMath::Nbody::FFI::kind($code), $detail->set );
    my %field = (
        status    => $code,
        kind      => $kind,
        set       => $flags,
        field     => unpack( 'Z*', $detail->field ),
        reason    => unpack( 'Z*', $detail->reason ),
        kind_name => Math::RiceMath::Nbody::FFI::kind_name($code),
        position  => ( $code >> 8 ) ? ( $code >> 8 ) - 1 : undef,
    );
    my @number = qw(expected found index expected_value found_value);
    $flags & ( 1 << $_ ) and $field{ $number[$_] } = $detail->${ \$number[$_] } for 0 .. 4;
    $field{message} = "$name: $field{reason} (field $field{field}, status $code)";
    return Math::RiceMath::Nbody::Error->class_for_kind($kind)->throw(%field);
}

sub _make {
    my ( $name, $spec, $out, $suffix ) = @_;
    my @kind  = map { [ split /:/x ] } split ' ', $spec;
    my $cname = "rm_nbody_$name$suffix";
    return sub {
        Carp::croak( "$name: expected " . scalar(@kind) . ' arguments' ) if @_ != @kind;
        my $call = {
            types  => [],
            args   => [],
            keep   => [],
            slots  => [],
            back   => [],
            pack   => $suffix ? 'f'     : 'd',
            scalar => $suffix ? 'float' : 'double'
        };
        _input( $call, $kind[$_][0], $_[$_] ) for 0 .. $#kind;
        for my $part ( @{ $OUT{$out} || [] } ) {
            my $size = length pack $part->[0] eq 'J' ? 'J' : $call->{pack}, 0;
            push @{ $call->{slots} },
                [ $part->[0], _pointer( $call, "\0" x ( $size * $part->[1] ) ) ];
        }
        Math::RiceMath::Nbody::FFI::ffi();
        my $detail = Math::RiceMath::Nbody::Detail->new;
        push @{ $call->{args} }, $detail;
        my $code = Math::RiceMath::Nbody::FFI::call( $cname, $call->{types}, $call->{args} );
        _copy_back($call);
        _throw( $name, $code, $detail ) if $code;
        return                          if !$out;
        my @value = map {
            [ unpack $_->[0] eq 'J' ? 'J*' : $call->{pack} . q{*}, $call->{keep}[ $_->[1] ] ]
        } @{ $call->{slots} };
        return $SHAPE{$out}->( \@value );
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

=head1 DESCRIPTION

Binds the C library of the C<capi/> crate with FFI::Platypus. Each function has an
C<_f32> twin. A vector is an array ref of three numbers; C<pos>, C<vel>, C<acc> are
updated in place. C<closest_pair>, C<linear_closest_approach> and C<merge_pair> return
hash refs; C<linear_collision_time> returns undef without a collision.

=head1 FUNCTIONS

=over 4

=item stages, vector: kick, kick_f32 (vel, acc, h); drift, drift_f32 (pos, vel, h); add, add_f32, sub, sub_f32, cross, cross_f32, dot, dot_f32 (a, b); scale, scale_f32 (s, a); norm, norm_f32 (a)

=item encounter: closest_pair, closest_pair_f32 (pos); linear_closest_approach, linear_closest_approach_f32 (r1, v1, r2, v2, dt); linear_collision_time, linear_collision_time_f32 (r1, v1, r2, v2, radius_sum, dt); merge_pair, merge_pair_f32 (mu1, r1, v1, mu2, r2, v2); changeover_weight, changeover_weight_f32, changeover_weight_derivative, changeover_weight_derivative_f32 (r, r_crit); mutual_hill_radius, mutual_hill_radius_f32 (a1, a2, mu1, mu2, mu_central)

=item gravity: accelerations, accelerations_f32 (mu, pos, softening, acc); energy, energy_f32 (mu, pos, vel, softening)

=item composition (mu, pos, vel, acc, softening, dt, steps): yoshida4, yoshida4_f32, triple_jump6, triple_jump6_f32, triple_jump8, triple_jump8_f32, suzuki4, suzuki4_f32, suzuki6, suzuki6_f32

=item invariants: momentum, momentum_f32 (mu, vel); angular_momentum, angular_momentum_f32, moment_of_inertia_rate, moment_of_inertia_rate_f32 (mu, pos, vel); center_of_mass, center_of_mass_f32 (mu, pos, vel; returns pos and vel); to_center_of_mass_frame, to_center_of_mass_frame_f32 (mu, pos, vel; both updated); moment_of_inertia, moment_of_inertia_f32 (mu, pos); inertia_tensor, inertia_tensor_f32 (mu, pos; returns three rows)

=item jacobi: to_jacobi, to_jacobi_f32, from_jacobi, from_jacobi_f32 (mu, pos, vel, out_pos, out_vel; the out arrays are written); kepler_drift, kepler_drift_f32 (gm, pos, vel, dt; returns pos and vel); wisdom_holman, wisdom_holman_f32 (mu, pos, vel, acc, jpos, jvel, dt, steps)

=item leapfrog (mu, pos, vel, acc, softening, dt, steps): leapfrog_kdk, leapfrog_kdk_f32, leapfrog_dkd, leapfrog_dkd_f32; leapfrog_kdk_compensated, leapfrog_kdk_compensated_f32 (mu, pos, vel, acc, corr, softening, dt, steps; corr is [pos_c, vel_c])

=item timescales: min_free_fall_time, min_free_fall_time_f32 (mu, pos); min_crossing_time, min_crossing_time_f32 (pos, vel); hill_radius, hill_radius_f32 (a, e, mu_body, mu_central); virial_ratio, virial_ratio_f32 (mu, pos, vel, softening); pair_semi_major_axis, pair_semi_major_axis_f32, pair_eccentricity, pair_eccentricity_f32 (mu_pair, dr, dv); min_pair_period, min_pair_period_f32 (mu, pos, vel)

=back

=head1 ERRORS

A non-zero C code throws a subclass of L<Math::RiceMath::Nbody::Error> with the
fields of the C detail. A missing library throws C<LibraryNotFound>.

=cut
