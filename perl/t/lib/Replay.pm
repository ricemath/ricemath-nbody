package Replay;

use strict;
use warnings;
use Carp                  qw(croak);
use Scalar::Util          qw(blessed);
use Math::RiceMath::Nbody ();

# Input tokens: n body count, s scalar, i integer, m masses, a rows, x vector.
# Each row gives the input layout, public arguments, changed arrays, result fields,
# and integer positions in the flat Rust input (never rounded through f32).
my $SYS   = 'n m:mu a:pos a:vel';
my $INT   = 'n s:softening s:dt i:steps m:mu a:pos a:vel a:acc';
my %TABLE = (
    accelerations           => [ 'n s:softening m:mu a:pos',       'mu pos softening acc', 'acc' ],
    energy                  => [ 'n s:softening m:mu a:pos a:vel', 'mu pos vel softening' ],
    momentum                => [ 'n m:mu a:vel',                   'mu vel' ],
    angular_momentum        => [ $SYS,                             'mu pos vel' ],
    center_of_mass          => [ $SYS,                             'mu pos vel', q{}, 'pos vel' ],
    to_center_of_mass_frame => [ $SYS,                             'mu pos vel', 'pos vel' ],
    min_free_fall_time      => [ 'n m:mu a:pos',                   'mu pos' ],
    min_crossing_time       => [ 'n a:pos a:vel',                  'pos vel' ],
    hill_radius             => [ 's:a s:e s:mu_body s:mu_central', 'a e mu_body mu_central' ],
    virial_ratio            => [ 'n s:softening m:mu a:pos a:vel', 'mu pos vel softening' ],
    to_jacobi               => [ $SYS,                             'mu pos vel op ov', 'op ov' ],
    from_jacobi             => [ $SYS,                             'mu pos vel op ov', 'op ov' ],
    closest_pair            => [ 'n a:pos',                        'pos', q{}, 'i j distance' ],
    linear_closest_approach =>
        [ 'x:r1 x:v1 x:r2 x:v2 s:dt', 'r1 v1 r2 v2 dt', q{}, 'time distance' ],
    linear_collision_time =>
        [ 'x:r1 x:v1 x:r2 x:v2 s:radius_sum s:dt', 'r1 v1 r2 v2 radius_sum dt' ],
    merge_pair => [ 's:mu1 x:r1 x:v1 s:mu2 x:r2 x:v2', 'mu1 r1 v1 mu2 r2 v2', q{}, 'mu pos vel' ],
    changeover_weight            => [ 's:r s:r_crit', 'r r_crit' ],
    changeover_weight_derivative => [ 's:r s:r_crit', 'r r_crit' ],
    mutual_hill_radius     => [ 's:a1 s:a2 s:mu1 s:mu2 s:mu_central', 'a1 a2 mu1 mu2 mu_central' ],
    kick                   => [ 'n s:h a:vel a:acc',                  'vel acc h', 'vel' ],
    drift                  => [ 'n s:h a:pos a:vel',                  'pos vel h', 'pos' ],
    add                    => [ 'x:a x:b',                            'a b' ],
    sub                    => [ 'x:a x:b',                            'a b' ],
    scale                  => [ 's:s x:a',                            's a' ],
    dot                    => [ 'x:a x:b',                            'a b' ],
    cross                  => [ 'x:a x:b',                            'a b' ],
    norm                   => [ 'x:a',                                'a' ],
    moment_of_inertia      => [ 'n m:mu a:pos',                       'mu pos' ],
    moment_of_inertia_rate => [ $SYS,                                 'mu pos vel' ],
    inertia_tensor         => [ 'n m:mu a:pos',                       'mu pos' ],
    kepler_drift           => [ 's:gm s:dt x:pos x:vel', 'gm pos vel dt', q{}, 'pos vel' ],
    wisdom_holman          => [
        'n s:dt i:steps m:mu a:pos a:vel a:acc a:jpos a:jvel',
        'mu pos vel acc jpos jvel dt steps',
        'pos vel acc jpos jvel'
    ],
    leapfrog_kdk_compensated => [
        "$INT a:pos_c a:vel_c",
        'mu pos vel acc corr softening dt steps',
        'pos vel acc pos_c vel_c'
    ],
    pair_semi_major_axis => [ 's:mu_pair x:dr x:dv', 'mu_pair dr dv' ],
    pair_eccentricity    => [ 's:mu_pair x:dr x:dv', 'mu_pair dr dv' ],
    min_pair_period      => [ $SYS,                  'mu pos vel' ],
    (   map { $_ => [ $INT, 'mu pos vel acc softening dt steps', 'pos vel acc' ] }
            qw(leapfrog_kdk leapfrog_dkd yoshida4 yoshida6 triple_jump6 triple_jump8 suzuki4 suzuki6)
    ),
);

for my $spec ( values %TABLE ) {
    my ( $position, @integers ) = (0);
    for my $token ( split q{ }, $spec->[0] ) {
        push @integers, $position if $token eq 'n' || $token =~ /\Ai:/x;

        # All integer tokens precede the variable-length lists.
        $position++;
    }
    $spec->[4] = \@integers;
}

# These native calls encode logical argument positions; C counts length parameters.
my %LOGICAL = (
    kepler_drift             => 'gm pos vel dt',
    wisdom_holman            => 'mu pos vel acc jpos jvel dt steps',
    leapfrog_kdk_compensated => 'mu pos vel acc pos_c vel_c softening dt steps',
);

sub c_status {
    my ( $name, $status, $detail ) = @_;
    return $status if !exists $LOGICAL{$name} || !( $status >> 8 );
    my @logical = split q{ }, $LOGICAL{$name};
    my $index   = ( $status >> 8 ) - 1;
    croak "$name: inconsistent native logical argument $detail"
        if $index > $#logical || $logical[$index] ne $detail;
    my %kind     = map { reverse split /:/x } grep {/:/x} split q{ }, $TABLE{$name}[0];
    my $position = 0;
    for my $field (@logical) {
        return ( $status & 255 ) + 256 * ( $position + 1 ) if $field eq $detail;
        $position += $kind{$field} =~ /\A[ma]\z/x ? 2 : 1;
    }
    croak "$name: missing native logical argument $detail";
}

sub value_of {
    my ($hex) = @_;
    croak "invalid f64 bits: $hex" if $hex !~ /\A[0-9a-f]{16}\z/x;
    my $bits = unpack 'Q<', reverse pack 'H16', $hex;
    return unpack 'd<', pack 'Q<', $bits;
}

sub bits_of {
    my ($value) = @_;
    my $bits    = unpack 'Q<', pack 'd<', $value;
    return unpack 'H16', reverse pack 'Q<', $bits;
}

sub round_f32 {
    my ($value) = @_;
    my $bits    = unpack 'L<', pack 'f<', $value;
    return unpack 'f<', pack 'L<', $bits;
}

sub flat {
    my @values = @_;
    return map { ref $_ ? flat( @{$_} ) : defined $_ ? $_ : () } @values;
}

sub arrays {
    my ( $input, $count ) = @_;
    return [ map { [ splice @{$input}, 0, 3 ] } 1 .. $count ];
}

sub arguments {
    my ( $spec, @input ) = @_;
    my ( %v, $n );
    for my $token ( split q{ }, $spec->[0] ) {
        if ( $token eq 'n' ) { $n = shift @input; next; }
        my ( $kind, $name ) = split /:/x, $token;
        if    ( $kind eq 'a' ) { $v{$name} = arrays( \@input, $n ); }
        elsif ( $kind eq 'm' ) { $v{$name} = [ splice @input, 0, $n ]; }
        elsif ( $kind eq 'x' ) { $v{$name} = [ splice @input, 0, 3 ]; }
        else                   { $v{$name} = shift @input; }
    }
    croak 'unused Rust input values' if @input;
    if ( defined $n ) {
        $v{$_} ||= arrays( [ (0) x ( 3 * $n ) ], $n ) for qw(acc op ov);
    }
    $v{corr} = [ @v{qw(pos_c vel_c)} ];
    return ( [ @v{ split q{ }, $spec->[1] } ], [ @v{ split q{ }, $spec->[2] || q{} } ] );
}

sub invoke {
    my ( $fn, $args ) = @_;
    my ( $got, $error );
    {
        local $@ = undef;
        my $ok = eval { $got = $fn->( @{$args} ); 1 };
        $error = $@ if !$ok;
    }
    return ( 0, '-', $got, 0 ) if !defined $error;
    croak $error               if !blessed($error) || !$error->isa('Math::RiceMath::Nbody::Error');
    return ( $error->status, $error->field || '-', undef, $error->kind );
}

sub replay {
    my ($row) = @_;
    my ( $tag, $precision, $name, $label, $input, $expected, $status, $detail ) = @{$row};
    croak "unknown precision $precision" if $precision ne 'f32' && $precision ne 'f64';
    my $spec = $TABLE{$name} or croak "unknown function $name";
    my @in   = $input eq '-' ? () : map { value_of($_) } split /,/x, $input;
    if ( $precision eq 'f32' ) {
        my %integer = map { $_ => 1 } @{ $spec->[4] };
        $in[$_] = round_f32( $in[$_] ) for grep { !$integer{$_} } 0 .. $#in;
    }
    my ( $args, $changed ) = arguments( $spec, @in );
    my $public = $name . ( $precision eq 'f32' ? '_f32' : q{} );
    my $fn     = Math::RiceMath::Nbody->can($public) or croak "missing public sub $public";
    my ( $code, $field, $got, $kind ) = invoke( $fn, $args );
    $status = c_status( $name, $status, $detail );
    my @out;
    if ( !$code ) {
        @out
            = @{$changed} ? flat($changed)
            : $spec->[3]  ? flat( @{$got}{ split q{ }, $spec->[3] } )
            :               flat($got);
    }
    my $bits = @out ? join q{,}, map { bits_of($_) } @out : '-';
    my @diff;
    push @diff, "status $code, native $status"            if $code ne $status;
    push @diff, "kind $kind, native " . ( $status & 255 ) if $kind != ( $status & 255 );
    push @diff, "detail $field, native $detail"           if $field ne $detail;
    push @diff, "bits $bits, native $expected"            if $bits ne $expected;
    return @diff ? "$precision $name $label: " . join( '; ', @diff ) : ();
}

sub run {
    my ($path) = @_;
    open my $fh, '<', $path or croak "RICEMATH_NBODY_RESULTS ($path): $!";
    my @lines = <$fh>;
    close $fh or croak "close RICEMATH_NBODY_RESULTS: $!";
    my $report = {
        rows        => 0,
        end         => undef,
        errors      => 0,
        translated  => 0,
        differences => [],
        missing     => []
    };
    my %seen;
    for my $line (@lines) {
        chomp $line;
        if ( $line =~ /\AEND[ ](\d+)\z/x ) {
            croak 'duplicate END line' if defined $report->{end};
            $report->{end} = 0 + $1;
            next;
        }
        croak 'data after END line' if defined $report->{end};
        my @row = split /\t/x, $line, -1;
        croak 'expected an eight-field R line' if @row != 8 || $row[0] ne 'R';
        $report->{rows}++;
        $report->{translated}++ if c_status( $row[2], $row[6], $row[7] ) != $row[6];
        $seen{"$row[1] $row[2]"}++;
        my @diff = replay( \@row );
        $report->{errors} += @diff;
        push @{ $report->{differences} }, @diff if @{ $report->{differences} } < 10;
    }
    croak 'missing END line' if !defined $report->{end};

    # yoshida6 is not in the wasm fixture stream; perl/t/11-yoshida6.t replays its fixtures.
    for my $name ( grep { $_ ne 'yoshida6' } sort keys %TABLE ) {
        push @{ $report->{missing} }, "$_ $name" for grep { !$seen{"$_ $name"} } qw(f64 f32);
    }
    my %known = map { $_ => 1 } keys %TABLE;
    push @{ $report->{missing} }, $_
        for grep { my $name = $_; $name =~ s/_f32\z//x; !$known{$name} }
        @Math::RiceMath::Nbody::EXPORT_OK;
    return $report;
}

1;

__END__

=head1 NAME

Replay - Test helper for exact native fixture replay through the Perl public API

=head1 DESCRIPTION

C<run> reads the native result stream and reports row counts, missing functions,
status translations, and the first ten differences in status, kind, field or bits.
C<c_status> translates logical argument positions into C parameter positions,
counting length parameters, for the three native calls that use logical positions.

=cut
