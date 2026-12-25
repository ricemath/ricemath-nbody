package Math::RiceMath::Nbody;

use strict;
use warnings;

our $VERSION = 'v0.1.2';

use Carp ();
use Exporter 'import';
use Math::RiceMath::Nbody::Error     ();
use Math::RiceMath::Nbody::FFI       ();
use Math::RiceMath::Nbody::Uncertain ();

# Args: s scalar, i step count, m flat list, v and w row lists (w written back), x vector.
# Out: o1 scalar, o2 time and distance, o3 vector, o7 merged body, pair, coll.
my $COMP = 'm:mu w:pos w:vel w:acc s:softening s:dt i:steps';

# Part 3: c is the pair of compensation arrays [pos_c, vel_c]; o6 and o9 are one C buffer each.
my $SYS   = 'm:mu v:pos v:vel';
my $JAC   = 'm:mu v:pos v:vel w:out_pos w:out_vel';
my $LEAP  = 'm:mu w:pos w:vel w:acc c:corr s:softening s:dt i:steps';
my $WH    = 'm:mu w:pos w:vel w:acc w:jpos w:jvel s:dt i:steps';
my @PART3 = (
    [ momentum                 => 'm:mu v:vel',                     'o3' ],
    [ angular_momentum         => $SYS,                             'o3' ],
    [ center_of_mass           => $SYS,                             'cm' ],
    [ to_center_of_mass_frame  => 'm:mu w:pos w:vel',               q{} ],
    [ moment_of_inertia        => 'm:mu v:pos',                     'o1' ],
    [ moment_of_inertia_rate   => $SYS,                             'o1' ],
    [ inertia_tensor           => 'm:mu v:pos',                     'o9' ],
    [ to_jacobi                => $JAC,                             q{} ],
    [ from_jacobi              => $JAC,                             q{} ],
    [ kepler_drift             => 's:gm x:pos x:vel s:dt',          'o6' ],
    [ wisdom_holman            => $WH,                              q{} ],
    [ leapfrog_kdk             => $COMP,                            q{} ],
    [ leapfrog_dkd             => $COMP,                            q{} ],
    [ leapfrog_kdk_compensated => $LEAP,                            q{} ],
    [ min_free_fall_time       => 'm:mu v:pos',                     'o1' ],
    [ min_crossing_time        => 'v:pos v:vel',                    'o1' ],
    [ hill_radius              => 's:a s:e s:mu_body s:mu_central', 'o1' ],
    [ virial_ratio             => 'm:mu v:pos v:vel s:softening',   'o1' ],
    [ pair_semi_major_axis     => 's:mu_pair x:dr x:dv',            'o1' ],
    [ pair_eccentricity        => 's:mu_pair x:dr x:dv',            'o1' ],
    [ min_pair_period          => $SYS,                             'o1' ],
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
    ( map { [ $_, $COMP, q{} ] } qw(yoshida4 yoshida6 triple_jump6 triple_jump8 suzuki4 suzuki6) ),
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
    o9 => sub {
        [ map { [ @{ $_[0][0] }[ 3 * $_ .. 3 * $_ + 2 ] ] } 0 .. 2 ]
    },
    cm   => sub { { pos => [ @{ $_[0][0] } ], vel => [ @{ $_[0][1] } ] } },
    pair => sub { { i   => $_[0][0][0], j => $_[0][1][0], distance => $_[0][2][0] } },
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

        # A record is looked for only when an argument is not a plain number.
        return Math::RiceMath::Nbody::Uncertain::call( $name, $suffix, @_ )
            if Math::RiceMath::Nbody::Uncertain::accepts($name)
            && Math::RiceMath::Nbody::Uncertain::has_record(@_);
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

Math::RiceMath::Nbody - Gravity and N-body calculations for Perl, from a verified Rust core

=head1 VERSION

This document describes version v0.1.2.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Nbody qw(energy closest_pair hill_radius);

    my $mu  = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];

    printf "energy %.6f\n", energy( $mu, $pos, $vel, 0 );
    my $pair = closest_pair($pos);
    printf "closest_pair %d %d %.6f\n", @{$pair}{qw(i j distance)};

    my $ok = eval { hill_radius( 1, 1, 0.1, 1 ); 1 };
    if ( !$ok ) {
        my $error = $@;
        die $error if !ref $error || !$error->isa('Math::RiceMath::Nbody::Error::InvalidInput');
        printf "hill_radius error: kind %s, field %s\n", $error->kind_name, $error->field;
    }

This program prints these lines:

    energy -0.050000
    closest_pair 0 1 1.000000
    hill_radius error: kind invalid_input, field e

=head1 DESCRIPTION

C<Math::RiceMath::Nbody> works out how bodies move when they pull on each other with
gravity. You give it the mass, the position and the speed of each body. It tells you
where the bodies go next. It can also measure the total energy and the total push of the
system. The module has 43 functions. Each function has a double precision name and a
single precision name that ends in C<_f32>.

The module has no formulas of its own. It calls the verified Rust core through the
C<ricemath-nbody-capi> C shared library. The binding uses L<FFI::Platypus>.
C<cpanm> installs the C library through L<Alien::RiceMath>. To use an existing
library, set C<RICEMATH_NBODY_LIB> to its absolute path before the first call.

A vector is an array reference of three numbers. A list of bodies is an array reference of
vectors.

=head1 INSTALLATION

Install the module with C<cpanm>. It installs the C library through the runtime
dependency L<Alien::RiceMath>:

    cpanm Math::RiceMath::Nbody

The module needs Perl 5.20 or newer, L<Alien::RiceMath>, and L<FFI::Platypus> 2.00 or
newer. To use an existing C library, set C<RICEMATH_NBODY_LIB> to its absolute path
before the first call. Prebuilt libraries are available from
L<https://github.com/ricemath/ricemath-nbody/releases>. With the variable set and
FFI::Platypus installed, C<make test> also works without Alien::RiceMath.

=head1 EXPORTS

The module exports nothing by default. Name the functions that you need:

    use Math::RiceMath::Nbody qw(energy closest_pair);

Every function that this document describes is in C<@EXPORT_OK>.

=head1 FUNCTIONS

Each function below has a double precision name and a single precision name that ends in C<_f32>.

=head2 kick

In plain words: Changes each velocity by the pull on the body over a time C<h>. You use it as one half of a leapfrog step.

Call: C<Math::RiceMath::Nbody::kick($vel, $acc, $h)> (import it with C<use Math::RiceMath::Nbody qw(kick);>). For single precision, call C<kick_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item kick argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, in length per time. Limits: Same length as C<acc>.

=item kick argument acc

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time^2. The pull on each body, in length per time^2. Limits: Same length as C<vel>.

=item kick argument h

Type: number. Unit: time. The time to apply the pull. Limits: Any number.

=back

Result: Nothing is returned. C<vel> holds the new velocities.

Errors: None for wrong values: the function does not check them. A wrong argument shape stops the call with C<croak> before it reaches the C library.

Example:

    use Math::RiceMath::Nbody qw(kick);

    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    my $h = 0.5;
    kick($vel, $acc, $h);
    printf "%.6g %.6g %.6g\n", @{$_} for @{$vel};

    0 0 0
    0 1 0

Method: Adds C<h> times C<acc> to each velocity.

=head2 kick_f32

Single precision form of C<kick>. Call C<kick_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<kick>.

=head2 drift

In plain words: Moves each body by its velocity over a time C<h>. You use it as the other half of a leapfrog step.

Call: C<Math::RiceMath::Nbody::drift($pos, $vel, $h)> (import it with C<use Math::RiceMath::Nbody qw(drift);>). For single precision, call C<drift_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item drift argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, in length. Limits: Same length as C<vel>.

=item drift argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, in length per time. Limits: Same length as C<pos>.

=item drift argument h

Type: number. Unit: time. The time to move. Limits: Any number.

=back

Result: Nothing is returned. C<pos> holds the new positions.

Errors: None for wrong values: the function does not check them. A wrong argument shape stops the call with C<croak> before it reaches the C library.

Example:

    use Math::RiceMath::Nbody qw(drift);

    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $h = 0.5;
    drift($pos, $vel, $h);
    printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};

    0 0 0
    1 0.5 0

Method: Adds C<h> times C<vel> to each position.

=head2 drift_f32

Single precision form of C<drift>. Call C<drift_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<drift>.

=head2 add

In plain words: Adds two vectors, part by part.

Call: C<Math::RiceMath::Nbody::add($a, $b)> (import it with C<use Math::RiceMath::Nbody qw(add);>). For single precision, call C<add_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item add argument a

Type: array reference of 3 numbers. Unit: any unit. The first vector C<[x, y, z]>. Limits: Three numbers.

=item add argument b

Type: array reference of 3 numbers. Unit: same as C<a>. The second vector C<[x, y, z]>. Limits: Three numbers.

=back

Result: A vector C<[x, y, z]>, in the unit of the inputs.

Errors: None for wrong values: the function does not check them. A wrong argument shape stops the call with C<croak> before it reaches the C library.

Example:

    use Math::RiceMath::Nbody qw(add);

    my $a = [ 1, 2, 3 ];
    my $b = [ 4, 5, 6 ];
    my $r = add($a, $b);
    printf "%.6g %.6g %.6g\n", @{$r};

    5 7 9

Method: Adds the parts one by one.

=head2 add_f32

Single precision form of C<add>. Call C<add_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<add>.

=head2 sub

In plain words: Subtracts the second vector from the first, part by part.

Call: C<Math::RiceMath::Nbody::sub($a, $b)> (import it with C<use Math::RiceMath::Nbody qw(sub);>). For single precision, call C<sub_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item sub argument a

Type: array reference of 3 numbers. Unit: any unit. The first vector C<[x, y, z]>. Limits: Three numbers.

=item sub argument b

Type: array reference of 3 numbers. Unit: same as C<a>. The vector to subtract C<[x, y, z]>. Limits: Three numbers.

=back

Result: A vector C<[x, y, z]>, in the unit of the inputs.

Errors: None for wrong values: the function does not check them. A wrong argument shape stops the call with C<croak> before it reaches the C library.

Example:

    use Math::RiceMath::Nbody qw(sub);

    my $a = [ 1, 2, 3 ];
    my $b = [ 4, 5, 6 ];
    my $r = Math::RiceMath::Nbody::sub($a, $b);
    printf "%.6g %.6g %.6g\n", @{$r};

    -3 -3 -3

Method: Subtracts the parts one by one.

=head2 sub_f32

Single precision form of C<sub>. Call C<sub_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<sub>.

=head2 scale

In plain words: Multiplies a vector by one number.

Call: C<Math::RiceMath::Nbody::scale($s, $a)> (import it with C<use Math::RiceMath::Nbody qw(scale);>). For single precision, call C<scale_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item scale argument s

Type: number. Unit: any unit. The factor. Limits: Any number.

=item scale argument a

Type: array reference of 3 numbers. Unit: any unit. The vector C<[x, y, z]>. Limits: Three numbers.

=back

Result: A vector C<[x, y, z]>, in the product of the two units.

Errors: None for wrong values: the function does not check them. A wrong argument shape stops the call with C<croak> before it reaches the C library.

Example:

    use Math::RiceMath::Nbody qw(scale);

    my $s = 2;
    my $a = [ 1, 2, 3 ];
    my $r = scale($s, $a);
    printf "%.6g %.6g %.6g\n", @{$r};

    2 4 6

Method: Multiplies each part by C<s>.

=head2 scale_f32

Single precision form of C<scale>. Call C<scale_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<scale>.

=head2 dot

In plain words: Gives the dot product of two vectors. It is large when the vectors point the same way.

Call: C<Math::RiceMath::Nbody::dot($a, $b)> (import it with C<use Math::RiceMath::Nbody qw(dot);>). For single precision, call C<dot_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item dot argument a

Type: array reference of 3 numbers. Unit: any unit. The first vector C<[x, y, z]>. Limits: Three numbers.

=item dot argument b

Type: array reference of 3 numbers. Unit: any unit. The second vector C<[x, y, z]>. Limits: Three numbers.

=back

Result: One number, in the product of the two units.

Errors: None for wrong values: the function does not check them. A wrong argument shape stops the call with C<croak> before it reaches the C library.

Example:

    use Math::RiceMath::Nbody qw(dot);

    my $a = [ 1, 2, 3 ];
    my $b = [ 4, 5, 6 ];
    my $r = dot($a, $b);
    printf "%.6g\n", $r;

    32

Method: Adds the products of the matching parts.

=head2 dot_f32

Single precision form of C<dot>. Call C<dot_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<dot>.

=head2 cross

In plain words: Gives the cross product of two vectors. The result is at right angles to both.

Call: C<Math::RiceMath::Nbody::cross($a, $b)> (import it with C<use Math::RiceMath::Nbody qw(cross);>). For single precision, call C<cross_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item cross argument a

Type: array reference of 3 numbers. Unit: any unit. The first vector C<[x, y, z]>. Limits: Three numbers.

=item cross argument b

Type: array reference of 3 numbers. Unit: any unit. The second vector C<[x, y, z]>. Limits: Three numbers.

=back

Result: A vector C<[x, y, z]>, in the product of the two units.

Errors: None for wrong values: the function does not check them. A wrong argument shape stops the call with C<croak> before it reaches the C library.

Example:

    use Math::RiceMath::Nbody qw(cross);

    my $a = [ 1, 2, 3 ];
    my $b = [ 4, 5, 6 ];
    my $r = cross($a, $b);
    printf "%.6g %.6g %.6g\n", @{$r};

    -3 6 -3

Method: Uses the usual formula with three products and three differences.

=head2 cross_f32

Single precision form of C<cross>. Call C<cross_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<cross>.

=head2 norm

In plain words: Gives the length of a vector.

Call: C<Math::RiceMath::Nbody::norm($a)> (import it with C<use Math::RiceMath::Nbody qw(norm);>). For single precision, call C<norm_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item norm argument a

Type: array reference of 3 numbers. Unit: any unit. The vector C<[x, y, z]>. Limits: Three numbers.

=back

Result: One number, in the unit of the input.

Errors: None for wrong values: the function does not check them. A wrong argument shape stops the call with C<croak> before it reaches the C library.

Example:

    use Math::RiceMath::Nbody qw(norm);

    my $a = [ 1, 2, 3 ];
    my $r = norm($a);
    printf "%.6g\n", $r;

    3.74166

Method: Takes the square root of the dot product of the vector with itself.

=head2 norm_f32

Single precision form of C<norm>. Call C<norm_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<norm>.

=head2 accelerations

In plain words: Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

Call: C<Math::RiceMath::Nbody::accelerations($mu, $pos, $softening, $acc)> (import it with C<use Math::RiceMath::Nbody qw(accelerations);>). For single precision, call C<accelerations_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item accelerations argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item accelerations argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=item accelerations argument softening

Type: number. Unit: length. A small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.

=item accelerations argument acc

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time^2. A work list of one C<[x, y, z]> triple for each body. Limits: The function writes into it. Its start values do not matter.

=back

Result: The pull on each body, written into C<acc>, in length per time^2.

Errors: A list has the wrong length. A value is not finite. C<mu> has a negative value. C<softening> is negative. Two bodies sit at the same place and C<softening> is 0. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(accelerations);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $softening = 0;
    my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    accelerations($mu, $pos, $softening, $acc);
    printf "%.6g %.6g %.6g\n", @{$_} for @{$acc};

    0.1 0 0
    -1 0 0

Method: Adds up the pull of every other body on each body, pair by pair.

=head2 accelerations_f32

Single precision form of C<accelerations>. Call C<accelerations_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<accelerations>.

=head2 energy

In plain words: Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

Call: C<Math::RiceMath::Nbody::energy($mu, $pos, $vel, $softening)> (import it with C<use Math::RiceMath::Nbody qw(energy);>). For single precision, call C<energy_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item energy argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item energy argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=item energy argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=item energy argument softening

Type: number. Unit: length. A small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.

=back

Result: One number: the total energy times C<G>, in length^5 per time^4. It is not in mass units.

Errors: A list has the wrong length. A value is not finite. C<mu> has a negative value. C<softening> is negative. Two bodies sit at the same place and C<softening> is 0. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(energy);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $softening = 0;
    my $r = energy($mu, $pos, $vel, $softening);
    printf "%.6g\n", $r;

    -0.05

Method: Adds the motion energy of each body to the pull energy of each pair.

=head2 energy_f32

Single precision form of C<energy>. Call C<energy_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<energy>.

=head2 momentum

In plain words: Tells you the total push of the system in each direction. You need it to check that a run does not drift.

Call: C<Math::RiceMath::Nbody::momentum($mu, $vel)> (import it with C<use Math::RiceMath::Nbody qw(momentum);>). For single precision, call C<momentum_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item momentum argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item momentum argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=back

Result: Three numbers C<[x, y, z]>: the total momentum times C<G>, in length^4 per time^3.

Errors: Wrong list length, or a value that is not finite or is below its limit. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(momentum);

    my $mu = [ 1, 0.1 ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $r = momentum($mu, $vel);
    printf "%.6g %.6g %.6g\n", @{$r};

    0 0.1 0

Method: Adds the mass times the velocity of every body.

=head2 momentum_f32

Single precision form of C<momentum>. Call C<momentum_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<momentum>.

=head2 angular_momentum

In plain words: Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

Call: C<Math::RiceMath::Nbody::angular_momentum($mu, $pos, $vel)> (import it with C<use Math::RiceMath::Nbody qw(angular_momentum);>). For single precision, call C<angular_momentum_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item angular_momentum argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item angular_momentum argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=item angular_momentum argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=back

Result: Three numbers C<[x, y, z]>: the spin times C<G>, in length^5 per time^3.

Errors: Wrong list length, or a value that is not finite or is below its limit. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(angular_momentum);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $r = angular_momentum($mu, $pos, $vel);
    printf "%.6g %.6g %.6g\n", @{$r};

    0 0 0.1

Method: Adds the mass times the cross product of position and velocity of every body.

=head2 angular_momentum_f32

Single precision form of C<angular_momentum>. Call C<angular_momentum_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<angular_momentum>.

=head2 center_of_mass

In plain words: Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

Call: C<Math::RiceMath::Nbody::center_of_mass($mu, $pos, $vel)> (import it with C<use Math::RiceMath::Nbody qw(center_of_mass);>). For single precision, call C<center_of_mass_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item center_of_mass argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item center_of_mass argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=item center_of_mass argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=back

Result: Two triples: the balance point, then its velocity.

Errors: Wrong list length, or a value that is not finite or is below its limit. There is no balance point when the total mass is 0. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(center_of_mass);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $r = center_of_mass($mu, $pos, $vel);
    printf "%.6g %.6g %.6g\n", @{$r->{pos}};
    printf "%.6g %.6g %.6g\n", @{$r->{vel}};

    0.0909091 0 0
    0 0.0909091 0

Method: Takes the mass-weighted average of the positions and of the velocities.

=head2 center_of_mass_f32

Single precision form of C<center_of_mass>. Call C<center_of_mass_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<center_of_mass>.

=head2 to_center_of_mass_frame

In plain words: Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

Call: C<Math::RiceMath::Nbody::to_center_of_mass_frame($mu, $pos, $vel)> (import it with C<use Math::RiceMath::Nbody qw(to_center_of_mass_frame);>). For single precision, call C<to_center_of_mass_frame_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item to_center_of_mass_frame argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item to_center_of_mass_frame argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item to_center_of_mass_frame argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=back

Result: Nothing is returned. C<pos> and C<vel> hold the shifted values.

Errors: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(to_center_of_mass_frame);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    to_center_of_mass_frame($mu, $pos, $vel);
    printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};
    printf "%.6g %.6g %.6g\n", @{$_} for @{$vel};

    -0.0909091 0 0
    0.909091 0 0
    0 -0.0909091 0
    0 0.909091 0

Method: Subtracts the balance point from each position and its velocity from each velocity.

=head2 to_center_of_mass_frame_f32

Single precision form of C<to_center_of_mass_frame>. Call C<to_center_of_mass_frame_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<to_center_of_mass_frame>.

=head2 moment_of_inertia

In plain words: Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

Call: C<Math::RiceMath::Nbody::moment_of_inertia($mu, $pos)> (import it with C<use Math::RiceMath::Nbody qw(moment_of_inertia);>). For single precision, call C<moment_of_inertia_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item moment_of_inertia argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item moment_of_inertia argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=back

Result: One number, in length^5 per time^2.

Errors: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(moment_of_inertia);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $r = moment_of_inertia($mu, $pos);
    printf "%.6g\n", $r;

    0.0909091

Method: Adds the mass times the squared distance from the balance point.

=head2 moment_of_inertia_f32

Single precision form of C<moment_of_inertia>. Call C<moment_of_inertia_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<moment_of_inertia>.

=head2 moment_of_inertia_rate

In plain words: Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

Call: C<Math::RiceMath::Nbody::moment_of_inertia_rate($mu, $pos, $vel)> (import it with C<use Math::RiceMath::Nbody qw(moment_of_inertia_rate);>). For single precision, call C<moment_of_inertia_rate_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item moment_of_inertia_rate argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item moment_of_inertia_rate argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=item moment_of_inertia_rate argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=back

Result: One number, in length^5 per time^3.

Errors: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(moment_of_inertia_rate);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $r = moment_of_inertia_rate($mu, $pos, $vel);
    printf "%.6g\n", $r;

    0

Method: Adds twice the mass times the dot product of position and velocity, both about the balance point.

=head2 moment_of_inertia_rate_f32

Single precision form of C<moment_of_inertia_rate>. Call C<moment_of_inertia_rate_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<moment_of_inertia_rate>.

=head2 inertia_tensor

In plain words: Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

Call: C<Math::RiceMath::Nbody::inertia_tensor($mu, $pos)> (import it with C<use Math::RiceMath::Nbody qw(inertia_tensor);>). For single precision, call C<inertia_tensor_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item inertia_tensor argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item inertia_tensor argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=back

Result: A 3 by 3 table, in length^5 per time^2.

Errors: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(inertia_tensor);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $r = inertia_tensor($mu, $pos);
    printf "%.6g %.6g %.6g\n", @{$_} for @{$r};

    0 0 0
    0 0.0909091 0
    0 0 0.0909091

Method: Builds the table from the offsets of the bodies from the balance point.

=head2 inertia_tensor_f32

Single precision form of C<inertia_tensor>. Call C<inertia_tensor_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<inertia_tensor>.

=head2 leapfrog_kdk

In plain words: Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

Call: C<Math::RiceMath::Nbody::leapfrog_kdk($mu, $pos, $vel, $acc, $softening, $dt, $steps)> (import it with C<use Math::RiceMath::Nbody qw(leapfrog_kdk);>). For single precision, call C<leapfrog_kdk_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item leapfrog_kdk argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item leapfrog_kdk argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item leapfrog_kdk argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item leapfrog_kdk argument acc

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time^2. A work list of one C<[x, y, z]> triple for each body. Limits: The function writes into it. Its start values do not matter.

=item leapfrog_kdk argument softening

Type: number. Unit: length. A small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.

=item leapfrog_kdk argument dt

Type: number. Unit: time units. The length of one time step. Limits: It is finite. It may be 0 or negative.

=item leapfrog_kdk argument steps

Type: integer 0 to 4294967295. Unit: count. How many steps to take, a whole number from 0 up. Limits: none

=back

Result: Nothing is returned. C<pos> and C<vel> hold the state after the steps.

Errors: A list has the wrong length. A value is not finite. C<mu> has a negative value. C<softening> is negative. Two bodies sit at the same place and C<softening> is 0. A force is not finite. After an error the lists may hold a part-way result. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(leapfrog_kdk);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    my $softening = 0;
    my $dt = 0.01;
    my $steps = 10;
    leapfrog_kdk($mu, $pos, $vel, $acc, $softening, $dt, $steps);
    printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};

    0.00049967 1.64987e-05 0
    0.995003 0.099835 0

Method: Kick-drift-kick leapfrog: second order, one force calculation for each step.

=head2 leapfrog_kdk_f32

Single precision form of C<leapfrog_kdk>. Call C<leapfrog_kdk_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<leapfrog_kdk>.

=head2 leapfrog_dkd

In plain words: Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

Call: C<Math::RiceMath::Nbody::leapfrog_dkd($mu, $pos, $vel, $acc, $softening, $dt, $steps)> (import it with C<use Math::RiceMath::Nbody qw(leapfrog_dkd);>). For single precision, call C<leapfrog_dkd_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item leapfrog_dkd argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item leapfrog_dkd argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item leapfrog_dkd argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item leapfrog_dkd argument acc

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time^2. A work list of one C<[x, y, z]> triple for each body. Limits: The function writes into it. Its start values do not matter.

=item leapfrog_dkd argument softening

Type: number. Unit: length. A small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.

=item leapfrog_dkd argument dt

Type: number. Unit: time units. The length of one time step. Limits: It is finite. It may be 0 or negative.

=item leapfrog_dkd argument steps

Type: integer 0 to 4294967295. Unit: count. How many steps to take, a whole number from 0 up. Limits: none

=back

Result: Nothing is returned. C<pos> and C<vel> hold the state after the steps.

Errors: A list has the wrong length. A value is not finite. C<mu> has a negative value. C<softening> is negative. Two bodies sit at the same place and C<softening> is 0. A force is not finite. After an error the lists may hold a part-way result. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(leapfrog_dkd);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    my $softening = 0;
    my $dt = 0.01;
    my $steps = 10;
    leapfrog_dkd($mu, $pos, $vel, $acc, $softening, $dt, $steps);
    printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};

    0.000499651 1.67477e-05 0
    0.995003 0.0998325 0

Method: Drift-kick-drift leapfrog: second order, one force calculation for each step.

=head2 leapfrog_dkd_f32

Single precision form of C<leapfrog_dkd>. Call C<leapfrog_dkd_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<leapfrog_dkd>.

=head2 leapfrog_kdk_compensated

In plain words: Moves the bodies forward like C<leapfrog_kdk>, and it cuts the small rounding loss in long runs. You need it for very many steps.

Call: C<Math::RiceMath::Nbody::leapfrog_kdk_compensated($mu, $pos, $vel, $acc, $corr, $softening, $dt, $steps)> (import it with C<use Math::RiceMath::Nbody qw(leapfrog_kdk_compensated);>). For single precision, call C<leapfrog_kdk_compensated_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item leapfrog_kdk_compensated argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item leapfrog_kdk_compensated argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item leapfrog_kdk_compensated argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item leapfrog_kdk_compensated argument acc

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time^2. A work list of one C<[x, y, z]> triple for each body. Limits: The function writes into it. Its start values do not matter.

=item leapfrog_kdk_compensated argument softening

Type: number. Unit: length. A small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.

=item leapfrog_kdk_compensated argument corr

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length / length per time. Two work lists of one C<[x, y, z]> triple for each body. Limits: They hold the rounding loss. Start them at 0 and keep them between calls.

=item leapfrog_kdk_compensated argument dt

Type: number. Unit: time units. The length of one time step. Limits: It is finite. It may be 0 or negative.

=item leapfrog_kdk_compensated argument steps

Type: integer 0 to 4294967295. Unit: count. How many steps to take, a whole number from 0 up. Limits: none

=back

Result: Nothing is returned. C<pos>, C<vel> and C<corr> hold the new state.

Errors: A list has the wrong length. A value is not finite. C<mu> has a negative value. C<softening> is negative. Two bodies sit at the same place and C<softening> is 0. A force is not finite. After an error the lists may hold a part-way result. A C<corr> list has the wrong length or a value that is not finite. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(leapfrog_kdk_compensated);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    my $corr = [ [ [ 0, 0, 0 ], [ 0, 0, 0 ] ], [ [ 0, 0, 0 ], [ 0, 0, 0 ] ] ];
    my $softening = 0;
    my $dt = 0.01;
    my $steps = 10;
    leapfrog_kdk_compensated($mu, $pos, $vel, $acc, $corr, $softening, $dt, $steps);
    printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};

    0.00049967 1.64987e-05 0
    0.995003 0.099835 0

Method: Kick-drift-kick leapfrog that keeps a running correction for each sum.

=head2 leapfrog_kdk_compensated_f32

Single precision form of C<leapfrog_kdk_compensated>. Call C<leapfrog_kdk_compensated_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<leapfrog_kdk_compensated>.

=head2 yoshida4

In plain words: Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

Call: C<Math::RiceMath::Nbody::yoshida4($mu, $pos, $vel, $acc, $softening, $dt, $steps)> (import it with C<use Math::RiceMath::Nbody qw(yoshida4);>). For single precision, call C<yoshida4_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item yoshida4 argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item yoshida4 argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item yoshida4 argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item yoshida4 argument acc

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time^2. A work list of one C<[x, y, z]> triple for each body. Limits: The function writes into it. Its start values do not matter.

=item yoshida4 argument softening

Type: number. Unit: length. A small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.

=item yoshida4 argument dt

Type: number. Unit: time units. The length of one time step. Limits: It is finite. It may be 0 or negative.

=item yoshida4 argument steps

Type: integer 0 to 4294967295. Unit: count. How many steps to take, a whole number from 0 up. Limits: none

=back

Result: Nothing is returned. C<pos> and C<vel> hold the state after the steps.

Errors: A list has the wrong length. A value is not finite. C<mu> has a negative value. C<softening> is negative. Two bodies sit at the same place and C<softening> is 0. A force is not finite. After an error the lists may hold a part-way result. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(yoshida4);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    my $softening = 0;
    my $dt = 0.01;
    my $steps = 10;
    yoshida4($mu, $pos, $vel, $acc, $softening, $dt, $steps);
    printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};

    0.000499667 1.6665e-05 0
    0.995003 0.0998333 0

Method: Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

=head2 yoshida4_f32

Single precision form of C<yoshida4>. Call C<yoshida4_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<yoshida4>.

=head2 yoshida6

In plain words: Moves the bodies forward with a sixth-order method that uses 7 force calculations for each step, fewer than C<triple_jump6> (9).

Call: C<Math::RiceMath::Nbody::yoshida6($mu, $pos, $vel, $acc, $softening, $dt, $steps)> (import it with C<use Math::RiceMath::Nbody qw(yoshida6);>). For single precision, call C<yoshida6_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item yoshida6 argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item yoshida6 argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item yoshida6 argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item yoshida6 argument acc

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time^2. A work list of one C<[x, y, z]> triple for each body. Limits: The function writes into it. Its start values do not matter.

=item yoshida6 argument softening

Type: number. Unit: length. A small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.

=item yoshida6 argument dt

Type: number. Unit: time units. The length of one time step. Limits: It is finite. It may be 0 or negative.

=item yoshida6 argument steps

Type: integer 0 to 4294967295. Unit: count. How many steps to take, a whole number from 0 up. Limits: none

=back

Result: Nothing is returned. C<pos> and C<vel> hold the state after the steps.

Errors: A list has the wrong length. A value is not finite. C<mu> has a negative value. C<softening> is negative. Two bodies sit at the same place and C<softening> is 0. A force is not finite. After an error the lists may hold a part-way result. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(yoshida6);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    my $softening = 0;
    my $dt = 0.01;
    my $steps = 10;
    yoshida6($mu, $pos, $vel, $acc, $softening, $dt, $steps);
    printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};

    0.000499667 1.6665e-05 0
    0.995003 0.0998334 0

Method: Sixth-order composition of seven sub-steps (solution A of Yoshida, 1990). Some weights are negative.

=head2 yoshida6_f32

Single precision form of C<yoshida6>. Call C<yoshida6_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<yoshida6>.

=head2 triple_jump6

In plain words: Moves the bodies forward with a still more exact method, at more work for each step.

Call: C<Math::RiceMath::Nbody::triple_jump6($mu, $pos, $vel, $acc, $softening, $dt, $steps)> (import it with C<use Math::RiceMath::Nbody qw(triple_jump6);>). For single precision, call C<triple_jump6_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item triple_jump6 argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item triple_jump6 argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item triple_jump6 argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item triple_jump6 argument acc

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time^2. A work list of one C<[x, y, z]> triple for each body. Limits: The function writes into it. Its start values do not matter.

=item triple_jump6 argument softening

Type: number. Unit: length. A small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.

=item triple_jump6 argument dt

Type: number. Unit: time units. The length of one time step. Limits: It is finite. It may be 0 or negative.

=item triple_jump6 argument steps

Type: integer 0 to 4294967295. Unit: count. How many steps to take, a whole number from 0 up. Limits: none

=back

Result: Nothing is returned. C<pos> and C<vel> hold the state after the steps.

Errors: A list has the wrong length. A value is not finite. C<mu> has a negative value. C<softening> is negative. Two bodies sit at the same place and C<softening> is 0. A force is not finite. After an error the lists may hold a part-way result. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(triple_jump6);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    my $softening = 0;
    my $dt = 0.01;
    my $steps = 10;
    triple_jump6($mu, $pos, $vel, $acc, $softening, $dt, $steps);
    printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};

    0.000499667 1.6665e-05 0
    0.995003 0.0998334 0

Method: Sixth-order triple-jump composition built on C<yoshida4>.

=head2 triple_jump6_f32

Single precision form of C<triple_jump6>. Call C<triple_jump6_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<triple_jump6>.

=head2 triple_jump8

In plain words: Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

Call: C<Math::RiceMath::Nbody::triple_jump8($mu, $pos, $vel, $acc, $softening, $dt, $steps)> (import it with C<use Math::RiceMath::Nbody qw(triple_jump8);>). For single precision, call C<triple_jump8_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item triple_jump8 argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item triple_jump8 argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item triple_jump8 argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item triple_jump8 argument acc

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time^2. A work list of one C<[x, y, z]> triple for each body. Limits: The function writes into it. Its start values do not matter.

=item triple_jump8 argument softening

Type: number. Unit: length. A small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.

=item triple_jump8 argument dt

Type: number. Unit: time units. The length of one time step. Limits: It is finite. It may be 0 or negative.

=item triple_jump8 argument steps

Type: integer 0 to 4294967295. Unit: count. How many steps to take, a whole number from 0 up. Limits: none

=back

Result: Nothing is returned. C<pos> and C<vel> hold the state after the steps.

Errors: A list has the wrong length. A value is not finite. C<mu> has a negative value. C<softening> is negative. Two bodies sit at the same place and C<softening> is 0. A force is not finite. After an error the lists may hold a part-way result. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(triple_jump8);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    my $softening = 0;
    my $dt = 0.01;
    my $steps = 10;
    triple_jump8($mu, $pos, $vel, $acc, $softening, $dt, $steps);
    printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};

    0.000499667 1.6665e-05 0
    0.995003 0.0998334 0

Method: Eighth-order triple-jump composition built on C<triple_jump6>.

=head2 triple_jump8_f32

Single precision form of C<triple_jump8>. Call C<triple_jump8_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<triple_jump8>.

=head2 suzuki4

In plain words: Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

Call: C<Math::RiceMath::Nbody::suzuki4($mu, $pos, $vel, $acc, $softening, $dt, $steps)> (import it with C<use Math::RiceMath::Nbody qw(suzuki4);>). For single precision, call C<suzuki4_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item suzuki4 argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item suzuki4 argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item suzuki4 argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item suzuki4 argument acc

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time^2. A work list of one C<[x, y, z]> triple for each body. Limits: The function writes into it. Its start values do not matter.

=item suzuki4 argument softening

Type: number. Unit: length. A small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.

=item suzuki4 argument dt

Type: number. Unit: time units. The length of one time step. Limits: It is finite. It may be 0 or negative.

=item suzuki4 argument steps

Type: integer 0 to 4294967295. Unit: count. How many steps to take, a whole number from 0 up. Limits: none

=back

Result: Nothing is returned. C<pos> and C<vel> hold the state after the steps.

Errors: A list has the wrong length. A value is not finite. C<mu> has a negative value. C<softening> is negative. Two bodies sit at the same place and C<softening> is 0. A force is not finite. After an error the lists may hold a part-way result. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(suzuki4);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    my $softening = 0;
    my $dt = 0.01;
    my $steps = 10;
    suzuki4($mu, $pos, $vel, $acc, $softening, $dt, $steps);
    printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};

    0.000499667 1.6665e-05 0
    0.995003 0.0998334 0

Method: Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

=head2 suzuki4_f32

Single precision form of C<suzuki4>. Call C<suzuki4_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<suzuki4>.

=head2 suzuki6

In plain words: Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

Call: C<Math::RiceMath::Nbody::suzuki6($mu, $pos, $vel, $acc, $softening, $dt, $steps)> (import it with C<use Math::RiceMath::Nbody qw(suzuki6);>). For single precision, call C<suzuki6_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item suzuki6 argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item suzuki6 argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item suzuki6 argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item suzuki6 argument acc

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time^2. A work list of one C<[x, y, z]> triple for each body. Limits: The function writes into it. Its start values do not matter.

=item suzuki6 argument softening

Type: number. Unit: length. A small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.

=item suzuki6 argument dt

Type: number. Unit: time units. The length of one time step. Limits: It is finite. It may be 0 or negative.

=item suzuki6 argument steps

Type: integer 0 to 4294967295. Unit: count. How many steps to take, a whole number from 0 up. Limits: none

=back

Result: Nothing is returned. C<pos> and C<vel> hold the state after the steps.

Errors: A list has the wrong length. A value is not finite. C<mu> has a negative value. C<softening> is negative. Two bodies sit at the same place and C<softening> is 0. A force is not finite. After an error the lists may hold a part-way result. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(suzuki6);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    my $softening = 0;
    my $dt = 0.01;
    my $steps = 10;
    suzuki6($mu, $pos, $vel, $acc, $softening, $dt, $steps);
    printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};

    0.000499667 1.6665e-05 0
    0.995003 0.0998334 0

Method: Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

=head2 suzuki6_f32

Single precision form of C<suzuki6>. Call C<suzuki6_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<suzuki6>.

=head2 to_jacobi

In plain words: Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

Call: C<Math::RiceMath::Nbody::to_jacobi($mu, $pos, $vel, $out_pos, $out_vel)> (import it with C<use Math::RiceMath::Nbody qw(to_jacobi);>). For single precision, call C<to_jacobi_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item to_jacobi argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body. The first value is above 0.

=item to_jacobi argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=item to_jacobi argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=item to_jacobi argument out_pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. A work list for the result, one triple for each body. Limits: C<out_vel>: the same for velocity.

=back

Result: Nothing is returned. C<out_pos> and C<out_vel> hold the new coordinates. Entry 0 is the balance point of the whole system.

Errors: A list has the wrong length. A value is not finite. C<mu> has a negative value, or its first value is not above 0. The result is not finite. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(to_jacobi);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $out_pos = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    my $out_vel = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    to_jacobi($mu, $pos, $vel, $out_pos, $out_vel);
    printf "%.6g %.6g %.6g\n", @{$_} for @{$out_pos};
    printf "%.6g %.6g %.6g\n", @{$_} for @{$out_vel};

    0.0909091 0 0
    1 0 0
    0 0.0909091 0
    0 1 0

Method: Builds each coordinate from the balance point of the earlier bodies.

=head2 to_jacobi_f32

Single precision form of C<to_jacobi>. Call C<to_jacobi_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<to_jacobi>.

=head2 from_jacobi

In plain words: Turns the Jacobi coordinates back into the position and velocity of each body.

Call: C<Math::RiceMath::Nbody::from_jacobi($mu, $pos, $vel, $out_pos, $out_vel)> (import it with C<use Math::RiceMath::Nbody qw(from_jacobi);>). For single precision, call C<from_jacobi_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item from_jacobi argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body. The first value is above 0.

=item from_jacobi argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The Jacobi positions from C<to_jacobi>. Limits: C<vel>: the Jacobi velocities.

=item from_jacobi argument out_pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. A work list for the result, one triple for each body. Limits: C<out_vel>: the same for velocity.

=back

Result: Nothing is returned. C<out_pos> and C<out_vel> hold the body coordinates.

Errors: A list has the wrong length. A value is not finite. C<mu> has a negative value, or its first value is not above 0. The result is not finite. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(from_jacobi);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $out_pos = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    my $out_vel = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    from_jacobi($mu, $pos, $vel, $out_pos, $out_vel);
    printf "%.6g %.6g %.6g\n", @{$_} for @{$out_pos};
    printf "%.6g %.6g %.6g\n", @{$_} for @{$out_vel};

    -0.0909091 0 0
    0.909091 0 0
    0 -0.0909091 0
    0 0.909091 0

Method: Rebuilds the bodies one by one with the balance point of the earlier bodies.

=head2 from_jacobi_f32

Single precision form of C<from_jacobi>. Call C<from_jacobi_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<from_jacobi>.

=head2 kepler_drift

In plain words: Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

Call: C<Math::RiceMath::Nbody::kepler_drift($gm, $pos, $vel, $dt)> (import it with C<use Math::RiceMath::Nbody qw(kepler_drift);>). For single precision, call C<kepler_drift_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item kepler_drift argument gm

Type: number. Unit: length^3 per time^2. The gravity constant times the sum of the two masses. Limits: It is finite and above 0.

=item kepler_drift argument pos

Type: array reference of 3 numbers. Unit: length. The start position of one body relative to the other. Limits: It is finite and not all zero.

=item kepler_drift argument vel

Type: array reference of 3 numbers. Unit: length per time. The start relative velocity. Limits: It is finite.

=item kepler_drift argument dt

Type: number. Unit: time units. The time to move on. Limits: It is finite. It may be negative.

=back

Result: Two triples: the new relative position and the new relative velocity.

Errors: C<gm> is not above 0, or a value is not finite, or C<pos> is zero. The solver does not converge in 50 steps, or the result is too big for the type. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(kepler_drift);

    my $gm = 1;
    my $pos = [ 1, 0, 0 ];
    my $vel = [ 0, 1, 0 ];
    my $dt = 0.5;
    my $r = kepler_drift($gm, $pos, $vel, $dt);
    printf "%.6g %.6g %.6g\n", @{$r->{pos}};
    printf "%.6g %.6g %.6g\n", @{$r->{vel}};

    0.877583 0.479426 0
    -0.479426 0.877583 0

Method: Solves the universal Kepler equation with Newton steps and applies the f and g functions.

=head2 kepler_drift_f32

Single precision form of C<kepler_drift>. Call C<kepler_drift_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<kepler_drift>.

=head2 wisdom_holman

In plain words: Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

Call: C<Math::RiceMath::Nbody::wisdom_holman($mu, $pos, $vel, $acc, $jpos, $jvel, $dt, $steps)> (import it with C<use Math::RiceMath::Nbody qw(wisdom_holman);>). For single precision, call C<wisdom_holman_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item wisdom_holman argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body. The first value is above 0.

=item wisdom_holman argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item wisdom_holman argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>. The function updates it.

=item wisdom_holman argument acc

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time^2. A work list of one C<[x, y, z]> triple for each body. Limits: The function writes into it. Its start values do not matter.

=item wisdom_holman argument jpos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. Work lists for Jacobi positions and velocities, one triple for each body. Limits: none

=item wisdom_holman argument jvel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. Work lists for Jacobi positions and velocities, one triple for each body. Limits: none

=item wisdom_holman argument dt

Type: number. Unit: time units. The length of one time step. Limits: It is finite. It may be 0 or negative.

=item wisdom_holman argument steps

Type: integer 0 to 4294967295. Unit: count. How many steps to take, a whole number from 0 up. Limits: none

=back

Result: Nothing is returned. C<pos> and C<vel> hold the state after the steps.

Errors: A list has the wrong length. A value is not finite. C<mu> has a negative value, or its first value is not above 0. The result is not finite. The lists may hold a part-way result. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(wisdom_holman);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    my $jpos = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    my $jvel = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
    my $dt = 0.01;
    my $steps = 10;
    wisdom_holman($mu, $pos, $vel, $acc, $jpos, $jvel, $dt, $steps);
    printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};

    0.000499667 1.6665e-05 0
    0.995003 0.0998334 0

Method: Kick-drift-kick splitting: orbit steps by C<kepler_drift>, small pulls between the bodies as kicks.

=head2 wisdom_holman_f32

Single precision form of C<wisdom_holman>. Call C<wisdom_holman_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<wisdom_holman>.

=head2 closest_pair

In plain words: Tells you which two bodies are nearest to each other. You need it to find a close meeting.

Call: C<Math::RiceMath::Nbody::closest_pair($pos)> (import it with C<use Math::RiceMath::Nbody qw(closest_pair);>). For single precision, call C<closest_pair_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item closest_pair argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list holds at least two bodies.

=back

Result: The two body numbers C<(i, j)> with C<i> below C<j>, and their distance. The first pair wins a tie.

Errors: A value is not finite, or there are fewer than two bodies, or the distance is not finite. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(closest_pair);

    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $r = closest_pair($pos);
    printf "%d %d %.6g\n", @{$r}{qw(i j distance)};

    0 1 1

Method: Compares the squared distance of every pair.

=head2 closest_pair_f32

Single precision form of C<closest_pair>. Call C<closest_pair_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<closest_pair>.

=head2 linear_closest_approach

In plain words: Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

Call: C<Math::RiceMath::Nbody::linear_closest_approach($r1, $v1, $r2, $v2, $dt)> (import it with C<use Math::RiceMath::Nbody qw(linear_closest_approach);>). For single precision, call C<linear_closest_approach_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item linear_closest_approach argument r1

Type: array reference of 3 numbers. Unit: length. The positions of the two bodies. Limits: Each is finite.

=item linear_closest_approach argument r2

Type: array reference of 3 numbers. Unit: length. The positions of the two bodies. Limits: Each is finite.

=item linear_closest_approach argument v1

Type: array reference of 3 numbers. Unit: length per time. Their velocities. Limits: Each is finite.

=item linear_closest_approach argument v2

Type: array reference of 3 numbers. Unit: length per time. Their velocities. Limits: Each is finite.

=item linear_closest_approach argument dt

Type: number. Unit: time. The length of time to look at. Limits: It is finite and at least 0.

=back

Result: Two numbers: the time of the closest pass, and the distance then.

Errors: A value is not finite, C<dt> is below 0, or the result is not finite. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(linear_closest_approach);

    my $r1 = [ 0, 0, 0 ];
    my $v1 = [ 1, 0, 0 ];
    my $r2 = [ 3, 0, 0 ];
    my $v2 = [ 0, 0, 0 ];
    my $dt = 5;
    my $r = linear_closest_approach($r1, $v1, $r2, $v2, $dt);
    printf "%.6g %.6g\n", @{$r}{qw(time distance)};

    3 0

Method: Finds the minimum of the distance on a straight path, within the time window.

=head2 linear_closest_approach_f32

Single precision form of C<linear_closest_approach>. Call C<linear_closest_approach_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<linear_closest_approach>.

=head2 linear_collision_time

In plain words: Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

Call: C<Math::RiceMath::Nbody::linear_collision_time($r1, $v1, $r2, $v2, $radius_sum, $dt)> (import it with C<use Math::RiceMath::Nbody qw(linear_collision_time);>). For single precision, call C<linear_collision_time_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item linear_collision_time argument r1

Type: array reference of 3 numbers. Unit: length. The positions of the centres. Limits: Each is finite.

=item linear_collision_time argument r2

Type: array reference of 3 numbers. Unit: length. The positions of the centres. Limits: Each is finite.

=item linear_collision_time argument v1

Type: array reference of 3 numbers. Unit: length per time. Their velocities. Limits: Each is finite.

=item linear_collision_time argument v2

Type: array reference of 3 numbers. Unit: length per time. Their velocities. Limits: Each is finite.

=item linear_collision_time argument radius_sum

Type: number. Unit: length. The sum of the two radii. Limits: It is finite and at least 0.

=item linear_collision_time argument dt

Type: number. Unit: time. The length of time to look at. Limits: It is finite and at least 0.

=back

Result: The time of the first touch, or no value (C<undef>) when they do not touch within C<dt>.

Errors: A value is not finite, C<radius_sum> or C<dt> is below 0, or the time is not finite. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(linear_collision_time);

    my $r1 = [ 0, 0, 0 ];
    my $v1 = [ 1, 0, 0 ];
    my $r2 = [ 3, 0, 0 ];
    my $v2 = [ 0, 0, 0 ];
    my $radius_sum = 1;
    my $dt = 5;
    my $t = linear_collision_time($r1, $v1, $r2, $v2, $radius_sum, $dt);
    print defined $t ? sprintf( "%.6g", $t ) : "none", "\n";

    2

Method: Solves the quadratic equation for the distance between the centres on a straight path.

=head2 linear_collision_time_f32

Single precision form of C<linear_collision_time>. Call C<linear_collision_time_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<linear_collision_time>.

=head2 merge_pair

In plain words: Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

Call: C<Math::RiceMath::Nbody::merge_pair($mu1, $r1, $v1, $mu2, $r2, $v2)> (import it with C<use Math::RiceMath::Nbody qw(merge_pair);>). For single precision, call C<merge_pair_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item merge_pair argument mu1

Type: number. Unit: length^3 per time^2. The mass of each body times C<G>. Limits: Each is finite and at least 0. At least one is above 0.

=item merge_pair argument mu2

Type: number. Unit: length^3 per time^2. The mass of each body times C<G>. Limits: Each is finite and at least 0. At least one is above 0.

=item merge_pair argument r1

Type: array reference of 3 numbers. Unit: length. The positions. Limits: Each is finite.

=item merge_pair argument r2

Type: array reference of 3 numbers. Unit: length. The positions. Limits: Each is finite.

=item merge_pair argument v1

Type: array reference of 3 numbers. Unit: length per time. The velocities. Limits: Each is finite.

=item merge_pair argument v2

Type: array reference of 3 numbers. Unit: length per time. The velocities. Limits: Each is finite.

=back

Result: Three values: the joined mass times C<G>, the new position and the new velocity.

Errors: A value is not finite, a mass is below 0, or both masses are 0. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(merge_pair);

    my $mu1 = 1;
    my $r1 = [ 0, 0, 0 ];
    my $v1 = [ 0, 0, 0 ];
    my $mu2 = 0.1;
    my $r2 = [ 1, 0, 0 ];
    my $v2 = [ 0, 1, 0 ];
    my $r = merge_pair($mu1, $r1, $v1, $mu2, $r2, $v2);
    printf "%.6g\n", $r->{mu};
    printf "%.6g %.6g %.6g\n", @{$r->{pos}};
    printf "%.6g %.6g %.6g\n", @{$r->{vel}};

    1.1
    0.0909091 0 0
    0 0.0909091 0

Method: Takes the mass-weighted average of the positions and of the velocities.

=head2 merge_pair_f32

Single precision form of C<merge_pair>. Call C<merge_pair_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<merge_pair>.

=head2 changeover_weight

In plain words: Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

Call: C<Math::RiceMath::Nbody::changeover_weight($r, $r_crit)> (import it with C<use Math::RiceMath::Nbody qw(changeover_weight);>). For single precision, call C<changeover_weight_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item changeover_weight argument r

Type: number. Unit: length. The distance between the bodies. Limits: It is finite and at least 0.

=item changeover_weight argument r_crit

Type: number. Unit: length. The distance where the weight reaches 1. Limits: It is finite and above 0.

=back

Result: One number from 0 to 1. It is 0 up to C<0.1 * r_crit> and 1 from C<r_crit>.

Errors: A value is not finite, C<r> is below 0, or C<r_crit> is not above 0. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(changeover_weight);

    my $r = 0.5;
    my $r_crit = 1;
    my $r = changeover_weight($r, $r_crit);
    printf "%.6g\n", $r;

    0.396687

Method: Uses a smooth polynomial of the fifth degree between the two distances.

=head2 changeover_weight_f32

Single precision form of C<changeover_weight>. Call C<changeover_weight_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<changeover_weight>.

=head2 changeover_weight_derivative

In plain words: Tells you how fast C<changeover_weight> changes with distance. You need it when a force must stay consistent across the changeover.

Call: C<Math::RiceMath::Nbody::changeover_weight_derivative($r, $r_crit)> (import it with C<use Math::RiceMath::Nbody qw(changeover_weight_derivative);>). For single precision, call C<changeover_weight_derivative_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item changeover_weight_derivative argument r

Type: number. Unit: length. The distance between the bodies. Limits: It is finite and at least 0.

=item changeover_weight_derivative argument r_crit

Type: number. Unit: length. The distance where the weight reaches 1. Limits: It is finite and above 0.

=back

Result: One number: the slope, per length unit.

Errors: A value is not finite, C<r> is below 0, C<r_crit> is not above 0, or the result is not finite. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(changeover_weight_derivative);

    my $r = 0.5;
    my $r_crit = 1;
    my $r = changeover_weight_derivative($r, $r_crit);
    printf "%.6g\n", $r;

    2.03221

Method: Takes the exact slope of the same polynomial.

=head2 changeover_weight_derivative_f32

Single precision form of C<changeover_weight_derivative>. Call C<changeover_weight_derivative_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<changeover_weight_derivative>.

=head2 mutual_hill_radius

In plain words: Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

Call: C<Math::RiceMath::Nbody::mutual_hill_radius($a1, $a2, $mu1, $mu2, $mu_central)> (import it with C<use Math::RiceMath::Nbody qw(mutual_hill_radius);>). For single precision, call C<mutual_hill_radius_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item mutual_hill_radius argument a1

Type: number. Unit: length. The orbit sizes (semi-major axes) of the two bodies. Limits: Each is finite and above 0.

=item mutual_hill_radius argument a2

Type: number. Unit: length. The orbit sizes (semi-major axes) of the two bodies. Limits: Each is finite and above 0.

=item mutual_hill_radius argument mu1

Type: number. Unit: length^3 per time^2. The mass of each body times C<G>. Limits: Each is finite and at least 0.

=item mutual_hill_radius argument mu2

Type: number. Unit: length^3 per time^2. The mass of each body times C<G>. Limits: Each is finite and at least 0.

=item mutual_hill_radius argument mu_central

Type: number. Unit: length^3 per time^2. The mass of the central body times C<G>. Limits: It is finite and above 0.

=back

Result: One length.

Errors: A value is not finite, an orbit size is not above 0, a mass is below 0, C<mu_central> is not above 0, or the result is not finite. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(mutual_hill_radius);

    my $a1 = 1;
    my $a2 = 1.5;
    my $mu1 = 0.001;
    my $mu2 = 0.0005;
    my $mu_central = 1;
    my $r = mutual_hill_radius($a1, $a2, $mu1, $mu2, $mu_central);
    printf "%.6g\n", $r;

    0.0992126

Method: Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

=head2 mutual_hill_radius_f32

Single precision form of C<mutual_hill_radius>. Call C<mutual_hill_radius_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<mutual_hill_radius>.

=head2 min_free_fall_time

In plain words: Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

Call: C<Math::RiceMath::Nbody::min_free_fall_time($mu, $pos)> (import it with C<use Math::RiceMath::Nbody qw(min_free_fall_time);>). For single precision, call C<min_free_fall_time_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item min_free_fall_time argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item min_free_fall_time argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=back

Result: One time. It is 0 when two bodies sit at the same place.

Errors: Wrong list length, or a value that is not finite or is below its limit. No pair has a positive total mass, or a pair time is not finite. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(min_free_fall_time);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $r = min_free_fall_time($mu, $pos);
    printf "%.6g\n", $r;

    0.953463

Method: Takes the smallest pair time over all pairs with mass.

=head2 min_free_fall_time_f32

Single precision form of C<min_free_fall_time>. Call C<min_free_fall_time_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<min_free_fall_time>.

=head2 min_crossing_time

In plain words: Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

Call: C<Math::RiceMath::Nbody::min_crossing_time($pos, $vel)> (import it with C<use Math::RiceMath::Nbody qw(min_crossing_time);>). For single precision, call C<min_crossing_time_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item min_crossing_time argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list holds at least one body.

=item min_crossing_time argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<pos>.

=back

Result: One time.

Errors: A list is empty, has the wrong length, or holds a value that is not finite. No pair has a speed difference. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(min_crossing_time);

    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $r = min_crossing_time($pos, $vel);
    printf "%.6g\n", $r;

    1

Method: Divides the distance of each pair by its relative speed and keeps the smallest.

=head2 min_crossing_time_f32

Single precision form of C<min_crossing_time>. Call C<min_crossing_time_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<min_crossing_time>.

=head2 hill_radius

In plain words: Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

Call: C<Math::RiceMath::Nbody::hill_radius($a, $e, $mu_body, $mu_central)> (import it with C<use Math::RiceMath::Nbody qw(hill_radius);>). For single precision, call C<hill_radius_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item hill_radius argument a

Type: number. Unit: length. The orbit size (semi-major axis). Limits: It is finite and above 0.

=item hill_radius argument e

Type: number. Unit: none (a plain number). The orbit shape (eccentricity). Limits: It is finite, at least 0 and below 1.

=item hill_radius argument mu_body

Type: number. Unit: length^3 per time^2. The body mass times C<G>. Limits: It is finite and at least 0.

=item hill_radius argument mu_central

Type: number. Unit: length^3 per time^2. The central mass times C<G>. Limits: It is finite and above 0.

=back

Result: One length. It is 0 for a body with no mass.

Errors: A value is not finite, or one is outside its range. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(hill_radius);

    my $a = 1;
    my $e = 0.1;
    my $mu_body = 0.001;
    my $mu_central = 1;
    my $r = hill_radius($a, $e, $mu_body, $mu_central);
    printf "%.6g\n", $r;

    0.0624025

Method: Uses the closest distance C<a * (1 - e)> times the cube root of the mass ratio over three.

=head2 hill_radius_f32

Single precision form of C<hill_radius>. Call C<hill_radius_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<hill_radius>.

=head2 virial_ratio

In plain words: Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

Call: C<Math::RiceMath::Nbody::virial_ratio($mu, $pos, $vel, $softening)> (import it with C<use Math::RiceMath::Nbody qw(virial_ratio);>). For single precision, call C<virial_ratio_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item virial_ratio argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item virial_ratio argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=item virial_ratio argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=item virial_ratio argument softening

Type: number. Unit: length. A small length that keeps close pairs from giving huge forces. Limits: It is finite and at least 0. Use the same value for the whole run.

=back

Result: One number without unit.

Errors: Wrong list length, or a value that is not finite or is below its limit. Two bodies sit at the same place and C<softening> is 0, or the pull energy is not above 0. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(virial_ratio);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $softening = 0;
    my $r = virial_ratio($mu, $pos, $vel, $softening);
    printf "%.6g\n", $r;

    1

Method: Divides twice the motion energy by the size of the pull energy.

=head2 virial_ratio_f32

Single precision form of C<virial_ratio>. Call C<virial_ratio_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<virial_ratio>.

=head2 pair_semi_major_axis

In plain words: Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

Call: C<Math::RiceMath::Nbody::pair_semi_major_axis($mu_pair, $dr, $dv)> (import it with C<use Math::RiceMath::Nbody qw(pair_semi_major_axis);>). For single precision, call C<pair_semi_major_axis_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item pair_semi_major_axis argument mu_pair

Type: number. Unit: length^3 per time^2. The gravity constant times the sum of the two masses. Limits: It is finite and above 0.

=item pair_semi_major_axis argument dr

Type: array reference of 3 numbers. Unit: length. The relative position of the two bodies. Limits: It is finite and not all zero.

=item pair_semi_major_axis argument dv

Type: array reference of 3 numbers. Unit: length per time. The relative velocity. Limits: It is finite.

=back

Result: One length. It is positive for a bound pair and negative for a free pair.

Errors: A value is not finite, C<mu_pair> is not above 0, or C<dr> is zero. The result is not finite. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(pair_semi_major_axis);

    my $mu_pair = 1.1;
    my $dr = [ 1, 0, 0 ];
    my $dv = [ 0, 1, 0 ];
    my $r = pair_semi_major_axis($mu_pair, $dr, $dv);
    printf "%.6g\n", $r;

    0.916667

Method: Uses the energy of the pair: one over two over r minus speed squared over C<mu_pair>.

=head2 pair_semi_major_axis_f32

Single precision form of C<pair_semi_major_axis>. Call C<pair_semi_major_axis_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<pair_semi_major_axis>.

=head2 pair_eccentricity

In plain words: Tells you how stretched the orbit of two bodies is. 0 is a circle.

Call: C<Math::RiceMath::Nbody::pair_eccentricity($mu_pair, $dr, $dv)> (import it with C<use Math::RiceMath::Nbody qw(pair_eccentricity);>). For single precision, call C<pair_eccentricity_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item pair_eccentricity argument mu_pair

Type: number. Unit: length^3 per time^2. The gravity constant times the sum of the two masses. Limits: It is finite and above 0.

=item pair_eccentricity argument dr

Type: array reference of 3 numbers. Unit: length. The relative position of the two bodies. Limits: It is finite and not all zero.

=item pair_eccentricity argument dv

Type: array reference of 3 numbers. Unit: length per time. The relative velocity. Limits: It is finite.

=back

Result: One number without unit.

Errors: A value is not finite, C<mu_pair> is not above 0, or C<dr> is zero. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(pair_eccentricity);

    my $mu_pair = 1.1;
    my $dr = [ 1, 0, 0 ];
    my $dv = [ 0, 1, 0 ];
    my $r = pair_eccentricity($mu_pair, $dr, $dv);
    printf "%.6g\n", $r;

    0.0909091

Method: Takes the length of the eccentricity vector of the pair.

=head2 pair_eccentricity_f32

Single precision form of C<pair_eccentricity>. Call C<pair_eccentricity_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<pair_eccentricity>.

=head2 min_pair_period

In plain words: Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

Call: C<Math::RiceMath::Nbody::min_pair_period($mu, $pos, $vel)> (import it with C<use Math::RiceMath::Nbody qw(min_pair_period);>). For single precision, call C<min_pair_period_f32> with the same arguments: it rounds the inputs to C<f32>.

Inputs:

=over 4

=item min_pair_period argument mu

Type: array reference of numbers. Unit: length^3 per time^2. The mass of each body times the gravity constant C<G>. Limits: Each value is finite and at least 0. The list holds at least one body.

=item min_pair_period argument pos

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length. The position of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=item min_pair_period argument vel

Type: array reference of vectors (each an array reference of 3 numbers). Unit: length per time. The velocity of each body, one C<[x, y, z]> triple for each body. Limits: Each part is finite. The list is as long as C<mu>.

=back

Result: One time.

Errors: Wrong list length, or a value that is not finite or is below its limit. No bound pair has a positive total mass. The call throws C<Math::RiceMath::Nbody::Error::InvalidInput> when an input is wrong. Correct the input that the C<field> accessor names. It throws C<Math::RiceMath::Nbody::Error::NoValue> when the inputs are valid but no finite result exists. Change the values. Catch it with C<eval> and test it with C<< ->isa >>.

Example:

    use Math::RiceMath::Nbody qw(min_pair_period);

    my $mu = [ 1, 0.1 ];
    my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $r = min_pair_period($mu, $pos, $vel);
    printf "%.6g\n", $r;

    5.25776

Method: Computes the Kepler period of each bound pair and keeps the smallest.

=head2 min_pair_period_f32

Single precision form of C<min_pair_period>. Call C<min_pair_period_f32> with the same arguments. It rounds the inputs to C<f32>, and it returns the single precision results as Perl numbers. The limits and the errors are the same as for C<min_pair_period>.

=head1 ERRORS

A non-zero C code throws a subclass of L<Math::RiceMath::Nbody::Error> with the fields of
the C detail. All binding exception classes inherit from C<Math::RiceMath::Nbody::Error>
and stringify to their message. Catch a call with C<eval>, save C<$@> at once, and use
C<< ->isa >> to check its class.

=over 4

=item C<Math::RiceMath::Nbody::Error::InvalidInput>

Thrown for C kind 1: invalid input.

=item C<Math::RiceMath::Nbody::Error::NoValue>

Thrown for C kind 2: no finite result for valid inputs.

=item C<Math::RiceMath::Nbody::Error::NullPointer>

Thrown for C kind 3: a required pointer is null. Passing undef for an array gives this error.

=item C<Math::RiceMath::Nbody::Error::Panic>

Thrown for C kind 4: the core caught a panic.

=item C<Math::RiceMath::Nbody::Error::UnknownError>

Thrown for C kind 5, or for a kind that the module does not know.

=item C<Math::RiceMath::Nbody::Error::LibraryNotFound>

Thrown when the shared library path does not exist. It has a message and no C detail fields.

=back

For a C error, the accessors are C<status>, C<kind>, C<kind_name>, C<position> (the
zero-based C argument position, including length arguments, or undef), C<field> (the core
field name), C<reason>, C<message> and C<set>. The accessors C<expected>, C<found>,
C<index>, C<expected_value> and C<found_value> are defined only when their bit in C<set>
is present. This C version sets none. For example, an invalid eccentricity in
C<hill_radius> gives status 513, kind 1, position 1 and field C<e>.

Wrong argument counts, wrong array reference shapes and vectors with other than three
components croak before the call enters C. A missing L<FFI::Platypus> or a shared library
that exists but cannot load may raise a loader error. Do not assume that every exception
is a binding error object. The call copies changed arrays back, even on a C error, so the
arrays can be partly changed. Each call owns its buffers and its detail record. The module
has no global error state.

=head1 NUMBER TYPES AND ACCURACY

Every function has an C<f64> name and an C<f32> name. The C<f32> name rounds the inputs to
single precision and returns the single precision results as Perl numbers. Perl numbers
are double precision, so the module widens a single precision result to a Perl number.

A vector is an array reference of three numbers. A list of bodies is an array reference of
vectors. The argument C<steps> is an unsigned 32-bit integer: use a whole number from 0 to
4294967295.

The tests compare each result with reference values that high-precision tools made:
mpmath at 60 digits, and numpy and scipy in double precision. Each test row accepts an
error of C<k * eps * scale>. Here C<eps> is the smallest step of the number type, C<scale>
is the size of the values in that row, and C<k> is a factor for that row. The high-order
steps, such as C<triple_jump8>, can lose digits in sensitive systems. The checks measure
agreement with the stated formulas. They do not measure long-run energy conservation or
speed. The replay test compares the Perl results with the results of the native C run, in
the same number type.

=head1 SEE ALSO

L<Math::RiceMath::Nbody::Error>, L<Math::RiceMath::Nbody::FFI>, L<Math::RiceMath>,
L<FFI::Platypus>

L<https://github.com/ricemath/ricemath-nbody/blob/HEAD/docs/perl.md>

L<https://ricemath.com/>

=head1 SUPPORT

Report a fault or ask a question on the issues page:
L<https://github.com/ricemath/ricemath-nbody/issues>

Read this documentation online at L<https://metacpan.org/pod/Math::RiceMath::Nbody>.

=head1 AUTHOR

Kevin J. Rice <info@ricemath.com>

=head1 COPYRIGHT AND LICENSE

Copyright (c) Kevin J. Rice. See L<https://justanyone.com>.

This library is free software. You can use it under the terms of MIT OR Apache-2.0.

=cut
