package Math::RiceMath::Nbody::FFI;

use strict;
use warnings;

our $VERSION = '0.1.0';

use File::Basename ();
use File::Spec     ();
use FFI::Platypus 2.00;
use Math::RiceMath::Nbody::Error ();

# The detail struct of the C header, field for field.
{

    package Math::RiceMath::Nbody::Detail;
    use FFI::Platypus::Record;
    record_layout_1(
        int32        => 'code',
        uint32       => 'set',
        uint64       => 'expected',
        uint64       => 'found',
        uint64       => 'index',
        double       => 'expected_value',
        double       => 'found_value',
        'string(32)' => 'field',
        'string(128)' => 'reason',
    );
}

sub library_path {
    my $env = $ENV{RICEMATH_NBODY_LIB};
    return $env if defined $env && length $env;
    my $dir  = File::Basename::dirname(__FILE__);
    my $root = File::Spec->catdir( $dir, ('..') x 5 );
    my $file = $^O eq 'darwin' ? 'libricemath_nbody_capi.dylib' : 'libricemath_nbody_capi.so';
    return File::Spec->catfile( $root, 'target', 'release', $file );
}

my ( $ffi, %function );

sub ffi {
    return $ffi if $ffi;
    my $path = library_path();
    if ( !-f $path ) {
        Math::RiceMath::Nbody::Error::LibraryNotFound->throw(
            message => "library not found: set RICEMATH_NBODY_LIB or build target/release (looked at $path)",
        );
    }
    $ffi = FFI::Platypus->new( api => 2, lib => $path );
    return $ffi;
}

# Returns the code of the C function; the type list ends with the detail pointer.
sub call {
    my ( $name, $types, $args ) = @_;
    my $key = join ' ', $name, @{$types};
    $function{$key} ||= ffi()->function( $name => [ @{$types}, 'record(Math::RiceMath::Nbody::Detail)*' ] => 'int' );
    return $function{$key}->call( @{$args} );
}

sub kind { return ffi()->function( rm_nbody_error_kind => ['int'] => 'int' )->call( $_[0] ) }

sub kind_name {
    return ffi()->function( rm_nbody_error_kind_name => ['int'] => 'string' )->call( $_[0] );
}

1;

__END__

=head1 NAME

Math::RiceMath::Nbody::FFI - internal FFI::Platypus plumbing

=head1 DESCRIPTION

Internal. Finds the C library (C<RICEMATH_NBODY_LIB>, else C<target/release>
under the repository root), declares the detail record and calls the C functions.

=head1 FUNCTIONS

=over 4

=item library_path

The path of the library that is looked for.

=item ffi

The FFI::Platypus object; dies with C<LibraryNotFound> when the library is missing.

=item call(name, types, args)

Calls a C function; the last C argument is the detail record.

=item kind(code), kind_name(code)

The kind of a status code and its name.

=back

=head1 LICENSE

MIT OR Apache-2.0

=cut
