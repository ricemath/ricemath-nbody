package main;

use strict;
use warnings;
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/lib";
use Guard ();
BEGIN {
    my $why = Guard::missing( qw(platypus) );
    plan skip_all => $why if defined $why;
}
use Math::RiceMath::Nbody ();
use Math::RiceMath::Nbody::FFI;

# Given an operating system name, when the names are listed, then they match the platform.
is( [ Math::RiceMath::Nbody::FFI::library_names('MSWin32') ],
    [ 'ricemath_nbody_capi.dll', 'libricemath_nbody_capi.dll' ],
    'Windows names'
);
is( [ Math::RiceMath::Nbody::FFI::library_names('darwin') ],
    ['libricemath_nbody_capi.dylib'],
    'macOS name'
);
is( [ Math::RiceMath::Nbody::FFI::library_names('linux') ],
    ['libricemath_nbody_capi.so'],
    'Linux name'
);

# Given a strict version, when checked, then version accepts it.
require version;
ok( version::is_strict($Math::RiceMath::Nbody::VERSION), 'VERSION is strict' );
is( $Math::RiceMath::Nbody::VERSION, 'v0.1.1', 'VERSION value' );

# Given RICEMATH_NBODY_LIB names a missing file, when the library is found, then it throws.
{
    local $ENV{RICEMATH_NBODY_LIB} = '/nonexistent/ricemath/libricemath_nbody_capi.so';
    my $error = dies { Math::RiceMath::Nbody::FFI::find_library() };
    ok( $error && ref $error && $error->isa('Math::RiceMath::Nbody::Error::LibraryNotFound'),
        'LibraryNotFound is thrown' );
    like( $error->message, qr/RICEMATH_NBODY_LIB/msx, 'message names the variable' );
}

# Given a native library, when core functions run, then they return finite numbers.
my $found = eval { Math::RiceMath::Nbody::FFI::find_library() };
if ( !defined $found ) {
    diag('no native library found; the live FFI calls are skipped');
}
else {
    my $mu     = [ 1, 0.1 ];
    my $pos    = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
    my $vel    = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
    my $energy = Math::RiceMath::Nbody::energy( $mu, $pos, $vel, 0 );
    ok( $energy == $energy, 'energy is a number' );
    is( Math::RiceMath::Nbody::norm( [ 3, 4, 0 ] ),             5,  'norm of 3 4 0' );
    is( Math::RiceMath::Nbody::dot( [ 1, 2, 3 ], [ 4, 5, 6 ] ), 32, 'dot product' );
}

done_testing;

1;
