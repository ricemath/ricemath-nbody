package Math::RiceMath::Nbody::FFI;

use strict;
use warnings;

our $VERSION = 'v0.1.2';

use File::Basename               ();
use File::Spec                   ();
use Math::RiceMath::Nbody::Error ();

my $declared;
my $RELEASES = 'https://github.com/ricemath/ricemath-nbody/releases';

# Loaded on first use, so that the module compiles without FFI::Platypus.
sub _declare {
    return if $declared;
    require FFI::Platypus;
    FFI::Platypus->VERSION('2.00');
    require FFI::Platypus::Record;
    {

        ## no critic (Modules::ProhibitMultiplePackages) -- the C detail record needs its own layout class
        package Math::RiceMath::Nbody::Detail;
        FFI::Platypus::Record->import;
        Math::RiceMath::Nbody::Detail::record_layout_1(
            sint32        => 'code',
            uint32        => 'set',
            uint64        => 'expected',
            uint64        => 'found',
            uint64        => 'index',
            double        => 'expected_value',
            double        => 'found_value',
            'string(32)'  => 'field',
            'string(128)' => 'reason',
        );
    }
    $declared = 1;
    return;
}

sub library_names {
    my ($os) = @_;
    $os //= $^O;
    return ( 'ricemath_nbody_capi.dll', 'libricemath_nbody_capi.dll' ) if $os eq 'MSWin32';
    return ('libricemath_nbody_capi.dylib')                            if $os eq 'darwin';
    return ('libricemath_nbody_capi.so');
}

sub _first_in {
    my ( $dirs, $names ) = @_;
    for my $dir ( @{$dirs} ) {
        next if !defined $dir || $dir eq q{};
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $dir, $name );
            return $path if -f $path;
        }
    }
    return;
}

sub _alien_path {
    my ($names) = @_;
    my @libs = eval {
        require Alien::RiceMath;
        Alien::RiceMath->can('library_for')
            ? Alien::RiceMath->library_for('ricemath_nbody_capi')
            : Alien::RiceMath->dynamic_libs;
    };
    my %accepted = map { $_ => 1 } @{$names};
    for my $path (@libs) {
        next         if !defined $path || !-f $path;
        return $path if $accepted{ File::Basename::basename($path) };
    }
    return;
}

sub _checklib_path {
    my $found = eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => 'ricemath_nbody_capi' );
    };
    return $found if defined $found && -f $found;
    return;
}

sub _system_dirs {
    my ($os) = @_;
    my @dirs;
    my $sep = $os eq 'MSWin32' ? q{;} : q{:};
    for my $var (qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH)) {
        push @dirs, split /\Q$sep\E/msx, $ENV{$var} // q{};
    }
    push @dirs, split /\Q$sep\E/msx, $ENV{PATH} // q{} if $os eq 'MSWin32';
    push @dirs, qw(/usr/local/lib /usr/lib /opt/homebrew/lib);
    return @dirs;
}

# Returns the first library file found in the documented order, or undef.
sub find_library {
    my ($os) = @_;
    $os //= $^O;
    my @names = library_names($os);
    my $env   = $ENV{RICEMATH_NBODY_LIB};
    if ( defined $env && length $env ) {
        return $env if -f $env;
        Math::RiceMath::Nbody::Error::LibraryNotFound->throw(
            message => "RICEMATH_NBODY_LIB names a missing file ($env); see $RELEASES" );
    }
    my $found = _alien_path( \@names );
    return $found if defined $found;
    my @share = map { File::Spec->catdir( $_, 'auto', 'share', 'dist', 'Math-RiceMath-Nbody' ) }
        grep { !ref } @INC;
    $found = _first_in( \@share, \@names );
    return $found if defined $found;
    $found = _checklib_path();
    return $found if defined $found;
    $found = _first_in( [ _system_dirs($os) ], \@names );
    return $found if defined $found;
    my $root = File::Spec->catdir( File::Basename::dirname(__FILE__), ('..') x 5 );
    return _first_in( [ File::Spec->catdir( $root, 'target', 'release' ) ], \@names );
}

sub library_path {
    my $found = find_library();
    return $found if defined $found;
    Math::RiceMath::Nbody::Error::LibraryNotFound->throw(
              message => 'library not found: set RICEMATH_NBODY_LIB or install the C library '
            . join( q{ or }, library_names() )
            . " (prebuilt archives: $RELEASES)" );
    return;
}

my ( $ffi, %function );

sub ffi {
    return $ffi if $ffi;
    _declare();
    return $ffi = FFI::Platypus->new( api => 2, lib => library_path() );
}

# Returns the code of the C function; the type list ends with the detail pointer.
sub call {
    my ( $name, $types, $args ) = @_;
    my $key = join ' ', $name, @{$types};
    $function{$key} ||= ffi()
        ->function( $name => [ @{$types}, 'record(Math::RiceMath::Nbody::Detail)*' ] => 'int' );
    return $function{$key}->call( @{$args} );
}

sub kind {
    my ($code) = @_;
    return ffi()->function( rm_nbody_error_kind => ['int'] => 'int' )->call($code);
}

sub kind_name {
    my ($code) = @_;
    return ffi()->function( rm_nbody_error_kind_name => ['int'] => 'string' )->call($code);
}

1;

__END__

=head1 NAME

Math::RiceMath::Nbody::FFI - internal FFI::Platypus plumbing

=head1 DESCRIPTION

Internal. Finds the C library and declares the detail record. The search order is
C<RICEMATH_NBODY_LIB>, C<Alien::RiceMath>, the installed share directory, C<FFI::CheckLib>,
the system directories, and last C<target/release>.

=cut
