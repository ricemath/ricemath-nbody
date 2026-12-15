package Math::RiceMath::Nbody::FFI;

use strict;
use warnings;

our $VERSION = 'v0.1.1';

use File::Basename               ();
use File::Spec                   ();
use Math::RiceMath::Nbody::Error ();

my $declared;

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

sub library_path {
    my $env = $ENV{RICEMATH_NBODY_LIB};
    return $env if defined $env && length $env;
    my $root = File::Spec->catdir( File::Basename::dirname(__FILE__), ('..') x 5 );
    my $file = $^O eq 'darwin' ? 'libricemath_nbody_capi.dylib' : 'libricemath_nbody_capi.so';
    return File::Spec->catfile( $root, 'target', 'release', $file );
}

my ( $ffi, %function );

sub ffi {
    return $ffi if $ffi;
    _declare();
    my $path = library_path();
    -f $path
        or Math::RiceMath::Nbody::Error::LibraryNotFound->throw( message =>
            "library not found: set RICEMATH_NBODY_LIB or build target/release (looked at $path)" );
    return $ffi = FFI::Platypus->new( api => 2, lib => $path );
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

Internal. Finds the C library (C<RICEMATH_NBODY_LIB>, else C<target/release>) and declares
the detail record.

=cut
