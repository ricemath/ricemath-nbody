package Math::RiceMath::Nbody::X13;

use strict;
use warnings;

our $VERSION = 'v0.1.2';

use Carp ();
use Exporter 'import';
use Math::RiceMath::Nbody            ();
use Math::RiceMath::Nbody::Uncertain ();

our @EXPORT_OK = qw(
    accelerations_tiled_nhp07 accelerations_tiled_nhp07_f32
    accelerations_tree_bh86 accelerations_tree_bh86_f32
    henon_units_hm86 henon_units_hm86_f32
    to_henon_hm86 to_henon_hm86_f32
    to_physical to_physical_f32
    from_physical from_physical_f32
);

# The argument marshalling and the error classes are those of the main module.
my %helper = map { $_ => Math::RiceMath::Nbody->can("_$_") } qw(input pointer copy_back throw);

sub _call_new {
    my ($suffix) = @_;
    return {
        types  => [],
        args   => [],
        keep   => [],
        back   => [],
        pack   => $suffix ? 'f'     : 'd',
        scalar => $suffix ? 'float' : 'double'
    };
}

sub _size {
    my ( $call, $value ) = @_;
    Carp::croak('a count must be a non-negative integer')
        if !defined $value || $value !~ /\A\d+\z/x;
    push @{ $call->{types} }, 'size_t';
    push @{ $call->{args} },  $value;
    return;
}

# Output cells of the unit functions: three scalars.
sub _out3 {
    my ($call) = @_;
    return $helper{pointer}->( $call, "\0" x ( 3 * length pack $call->{pack}, 0 ) );
}

# Run the C function; the caller has pushed every argument but the detail record.
sub _run {
    my ( $name, $suffix, $call ) = @_;
    Math::RiceMath::Nbody::FFI::ffi();
    my $detail = Math::RiceMath::Nbody::Detail->new;
    push @{ $call->{args} }, $detail;
    my $code = Math::RiceMath::Nbody::FFI::call( "rm_nbody_$name$suffix",
        $call->{types}, $call->{args} );
    $helper{copy_back}->($call);
    return ( $code, $detail );
}

sub _finish {
    my ( $name, $code, $detail ) = @_;
    $helper{throw}->( $name, $code, $detail ) if $code;
    return;
}

sub _node_size {
    my ($suffix) = @_;
    return Math::RiceMath::Nbody::FFI::ffi()
        ->function( "rm_nbody_tree_node_size$suffix" => [] => 'size_t' )
        ->call;
}

# Args: mu, pos, softening, tile, acc.
sub _tiled {
    my ( $suffix, @args ) = @_;
    Carp::croak('accelerations_tiled_nhp07: expected 5 arguments') if @args != 5;
    my ( $mu, $pos, $softening, $tile, $acc ) = @args;
    my $call = _call_new($suffix);
    $helper{input}->( $call, 'm', $mu );
    $helper{input}->( $call, 'v', $pos );
    $helper{input}->( $call, 's', $softening );
    _size( $call, $tile );
    $helper{input}->( $call, 'w', $acc );
    my ( $code, $detail ) = _run( 'accelerations_tiled_nhp07', $suffix, $call );
    return _finish( 'accelerations_tiled_nhp07', $code, $detail );
}

# Args: mu, pos, softening, theta, acc. The work memory is made here.
sub _tree {
    my ( $suffix, @args ) = @_;
    Carp::croak('accelerations_tree_bh86: expected 5 arguments') if @args != 5;
    my ( $mu, $pos, $softening, $theta, $acc ) = @args;
    Carp::croak('expected an array reference') if ref $mu ne 'ARRAY';
    my $n     = scalar @{$mu};
    my $cells = 16 * $n + 128;
    my $call  = _call_new($suffix);
    $helper{input}->( $call, 'm', $mu );
    $helper{input}->( $call, 'v', $pos );
    $helper{input}->( $call, 's', $softening );
    $helper{input}->( $call, 's', $theta );
    Math::RiceMath::Nbody::FFI::ffi();
    $helper{pointer}->( $call, "\0" x ( $cells * _node_size($suffix) ) );
    _size( $call, $cells );
    $helper{pointer}->( $call, "\0" x ( $n * length pack 'J', 0 ) );
    _size( $call, $n );
    $helper{input}->( $call, 'w', $acc );
    my ( $code, $detail ) = _run( 'accelerations_tree_bh86', $suffix, $call );
    return _finish( 'accelerations_tree_bh86', $code, $detail );
}

sub _unit {
    my ( $call, $slot ) = @_;
    my @v = unpack $call->{pack} . q{*}, $call->{keep}[$slot];
    return { length => $v[0], mass => $v[1], time => $v[2] };
}

# Returns { length, mass, time }.
sub _henon {
    my ( $suffix, @args ) = @_;
    Carp::croak('henon_units_hm86: expected 3 arguments') if @args != 3;
    return Math::RiceMath::Nbody::Uncertain::call( 'henon_units_hm86', $suffix, @args )
        if Math::RiceMath::Nbody::Uncertain::has_record(@args);
    my $call = _call_new($suffix);
    $helper{input}->( $call, 's', $_ ) for @args;
    my $slot = _out3($call);
    my ( $code, $detail ) = _run( 'henon_units_hm86', $suffix, $call );
    _finish( 'henon_units_hm86', $code, $detail );
    return _unit( $call, $slot );
}

# Args: mu, pos, vel; all three change in place.
sub _to_henon {
    my ( $suffix, @args ) = @_;
    Carp::croak('to_henon_hm86: expected 3 arguments') if @args != 3;
    my ( $mu, $pos, $vel ) = @args;
    Carp::croak('expected an array reference') if ref $mu ne 'ARRAY';
    my $call    = _call_new($suffix);
    my $mu_slot = $helper{pointer}->( $call, pack $call->{pack} . q{*}, @{$mu} );
    _size( $call, scalar @{$mu} );
    $helper{input}->( $call, 'w', $_ ) for $pos, $vel;
    my $slot = _out3($call);
    my ( $code, $detail ) = _run( 'to_henon_hm86', $suffix, $call );
    @{$mu} = unpack $call->{pack} . q{*}, $call->{keep}[$mu_slot];
    _finish( 'to_henon_hm86', $code, $detail );
    return _unit( $call, $slot );
}

sub _scale {
    my ( $name, $suffix, @args ) = @_;
    Carp::croak("$name: expected 3 arguments") if @args != 3;
    my ( $system, $pos, $vel ) = @args;
    Carp::croak("$name: expected { length, mass, time }") if ref $system ne 'HASH';
    my $call = _call_new($suffix);
    $helper{input}->( $call, 's', $system->{$_} ) for qw(length mass time);
    $helper{input}->( $call, 'w', $_ ) for $pos, $vel;
    my ( $code, $detail ) = _run( $name, $suffix, $call );
    return _finish( $name, $code, $detail );
}

sub accelerations_tiled_nhp07     { my @a = @_; return _tiled( q{},    @a ) }
sub accelerations_tiled_nhp07_f32 { my @a = @_; return _tiled( '_f32', @a ) }
sub accelerations_tree_bh86       { my @a = @_; return _tree( q{},    @a ) }
sub accelerations_tree_bh86_f32   { my @a = @_; return _tree( '_f32', @a ) }
sub henon_units_hm86              { my @a = @_; return _henon( q{},    @a ) }
sub henon_units_hm86_f32          { my @a = @_; return _henon( '_f32', @a ) }
sub to_henon_hm86                 { my @a = @_; return _to_henon( q{},    @a ) }
sub to_henon_hm86_f32             { my @a = @_; return _to_henon( '_f32', @a ) }
sub to_physical                   { my @a = @_; return _scale( 'to_physical',   q{},    @a ) }
sub to_physical_f32               { my @a = @_; return _scale( 'to_physical',   '_f32', @a ) }
sub from_physical                 { my @a = @_; return _scale( 'from_physical', q{},    @a ) }
sub from_physical_f32             { my @a = @_; return _scale( 'from_physical', '_f32', @a ) }

1;

__END__

=head1 NAME

Math::RiceMath::Nbody::X13 - tiled and tree force sums, and N-body units

=head1 SYNOPSIS

    use Math::RiceMath::Nbody::X13 qw(accelerations_tree_bh86 henon_units_hm86);

    my $acc = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
    accelerations_tree_bh86( [ 1, 0.5, 0.25 ], $pos, 0.01, 0.5, $acc );
    my $unit = henon_units_hm86( 2, 3, 1.5 );    # { length, mass, time }

=head1 DESCRIPTION

Calls the C library. Nothing is exported by default. Every function has a C<_f32> form for
single precision. A wrong value throws a L<Math::RiceMath::Nbody::Error> object.

=head1 FUNCTIONS

=head2 accelerations_tiled_nhp07

C<accelerations_tiled_nhp07($mu, $pos, $softening, $tile, $acc)>: all-pairs accelerations
in tiles; the result goes into C<$acc>. A C<$tile> of 0 is an error.

=head2 accelerations_tree_bh86

C<accelerations_tree_bh86($mu, $pos, $softening, $theta, $acc)>: Barnes-Hut accelerations.
The function makes its own work memory; the result goes into C<$acc>.

=head2 henon_units_hm86

C<henon_units_hm86($total_mass, $virial_radius, $g)>: returns C<{length, mass, time}>.

=head2 to_henon_hm86

C<to_henon_hm86($mu, $pos, $vel)>: scales the system in place to Henon units and returns
C<{length, mass, time}>.

=head2 to_physical

C<to_physical($system, $pos, $vel)>: changes C<$pos> and C<$vel> in place from system units;
C<$system> is C<{length, mass, time}>.

=head2 from_physical

C<from_physical($system, $pos, $vel)>: the inverse of C<to_physical>.

=head2 Single precision forms

C<accelerations_tiled_nhp07_f32>, C<accelerations_tree_bh86_f32>, C<henon_units_hm86_f32>,
C<to_henon_hm86_f32>, C<to_physical_f32> and C<from_physical_f32>.

=cut
