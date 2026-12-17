package Math::RiceMath::Nbody::Hybrid;

use strict;
use warnings;

our $VERSION = 'v0.1.2';

use Carp ();
use Exporter 'import';
use Math::RiceMath::Nbody ();

our @EXPORT_OK = qw(hybrid_c99 hybrid_c99_f32 hybrid_dll98 hybrid_dll98_f32);

# The argument marshalling and the error classes are those of the main module.
my %helper = map { $_ => Math::RiceMath::Nbody->can("_$_") } qw(input pointer copy_back throw);

# Each count of a C argument must fit its integer type: type => largest value.
my %LIMIT = ( uint8 => 255, uint32 => 4_294_967_295 );

sub _count {
    my ( $call, $type, $value ) = @_;
    Carp::croak("a count must be an integer in 0 .. $LIMIT{$type}")
        if !defined $value || $value !~ /\A\d+\z/x || $value > $LIMIT{$type};
    push @{ $call->{types} }, $type;
    push @{ $call->{args} },  $value;
    return;
}

# Args: mu, pos, vel, r_crit, [q, v, close], dt, steps, then substeps or shells.
sub _run {
    my ( $method, $suffix, @args ) = @_;
    my $name = "hybrid_$method";
    Carp::croak("$name: expected 8 arguments") if @args != 8;
    my ( $mu, $pos, $vel, $r_crit, $work, $dt, $steps, $method_args ) = @args;
    Carp::croak("$name: expected work [q, v, close]")
        if ref $work ne 'ARRAY' || @{$work} != 3 || ref $work->[2] ne 'ARRAY';
    my $call = {
        types  => [],
        args   => [],
        keep   => [],
        back   => [],
        pack   => $suffix ? 'f'     : 'd',
        scalar => $suffix ? 'float' : 'double'
    };
    $helper{input}->( $call, 'm', $mu );
    $helper{input}->( $call, 'w', $_ ) for $pos, $vel;
    $helper{input}->( $call, 'm', $r_crit );
    $helper{input}->( $call, 'w', $_ ) for @{$work}[ 0, 1 ];
    my $flags = $work->[2];
    my $slot  = $helper{pointer}->( $call, pack 'C*', map { $_ ? 1 : 0 } @{$flags} );
    push @{ $call->{types} }, 'size_t';
    push @{ $call->{args} },  scalar @{$flags};
    $helper{input}->( $call, 's', $dt );
    _count( $call, 'uint32', $steps );

    if ( $method eq 'c99' ) {
        _count( $call, 'uint32', $method_args );
    }
    else {
        Carp::croak("$name: expected shells [levels, substeps, ratio]")
            if ref $method_args ne 'ARRAY' || @{$method_args} != 3;
        _count( $call, 'uint8', $_ ) for @{$method_args}[ 0, 1 ];
        $helper{input}->( $call, 's', $method_args->[2] );
    }
    Math::RiceMath::Nbody::FFI::ffi();
    my $detail = Math::RiceMath::Nbody::Detail->new;
    push @{ $call->{args} }, $detail;
    my $code = Math::RiceMath::Nbody::FFI::call( "rm_nbody_$name$suffix",
        $call->{types}, $call->{args} );
    $helper{copy_back}->($call);
    @{$flags} = map { $_ ? 1 : 0 } unpack 'C*', $call->{keep}[$slot];
    $helper{throw}->( $name, $code, $detail ) if $code;
    return;
}

sub hybrid_c99       { my @args = @_; return _run( 'c99',   q{},    @args ) }
sub hybrid_c99_f32   { my @args = @_; return _run( 'c99',   '_f32', @args ) }
sub hybrid_dll98     { my @args = @_; return _run( 'dll98', q{},    @args ) }
sub hybrid_dll98_f32 { my @args = @_; return _run( 'dll98', '_f32', @args ) }

1;

__END__

=head1 NAME

Math::RiceMath::Nbody::Hybrid - hybrid encounter-switching integrators

=head1 SYNOPSIS

    use Math::RiceMath::Nbody::Hybrid qw(hybrid_c99 hybrid_dll98);

    my $mu     = [ 1, 0 ];
    my $pos    = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel    = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $r_crit = [ 0.1, 0.1 ];
    my $work   = [ [ map { [ 0, 0, 0 ] } 1, 2 ], [ map { [ 0, 0, 0 ] } 1, 2 ], [ 0, 0 ] ];

    hybrid_c99( $mu, $pos, $vel, $r_crit, $work, 0.1, 10, 8 );
    hybrid_dll98( $mu, $pos, $vel, $r_crit, $work, 0.1, 10, [ 3, 3, 0.5 ] );

=head1 DESCRIPTION

Integrators for a system with one dominant central body, body 0, that switch to a finer
method when two other bodies come close. They call the C library. Nothing is exported by
default.

=head1 FUNCTIONS

Every function changes C<pos> and C<vel> in place and returns nothing. C<work> is
C<[q, v, close]>: two lists of vectors and one list of flags, each with one entry for each
body. A wrong value throws a L<Math::RiceMath::Nbody::Error> object. A wrong argument
shape or a count outside its integer type stops the call with C<croak>.

=head2 hybrid_c99

C<hybrid_c99($mu, $pos, $vel, $r_crit, $work, $dt, $steps, $substeps)>: the changeover
method. C<substeps> is in 1 to 65535.

=head2 hybrid_c99_f32

Single precision form of C<hybrid_c99>.

=head2 hybrid_dll98

C<hybrid_dll98($mu, $pos, $vel, $r_crit, $work, $dt, $steps, [$levels, $substeps, $ratio])>:
the nested time-step method. C<levels> is at most 8, C<substeps> at least 1, C<ratio> above
0 and below 1.

=head2 hybrid_dll98_f32

Single precision form of C<hybrid_dll98>.

=cut
