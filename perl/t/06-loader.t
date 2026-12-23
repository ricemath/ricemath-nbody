package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Path                 qw(make_path);
use File::Spec                 ();
use File::Temp                 qw(tempdir);
use Math::RiceMath::Nbody::FFI ();

my ( @libraries, $specific, $modern, $broken, @requests );
{
    ## no critic (Modules::ProhibitMultiplePackages) -- fake Alien provider exercises both supported APIs
    package Alien::RiceMath;

    sub can {
        my ( $class, $method ) = @_;
        return if $method eq 'library_for' && !$modern;
        return $class->SUPER::can($method);
    }

    sub dynamic_libs {
        Carp::croak('Alien failed') if $broken;
        push @requests, 'dynamic_libs';
        return @libraries;
    }

    sub library_for {
        my ( undef, $name ) = @_;
        Carp::croak('Alien failed') if $broken;
        push @requests, $name;
        return $specific;
    }
}

sub touch_file {
    my ($path) = @_;
    open my $fh, '>', $path or croak "create $path: $!";
    close $fh or croak "close $path: $!";
    return $path;
}

my $temp = tempdir( CLEANUP => 1, TMPDIR => 1 );
local $INC{'Alien/RiceMath.pm'} = __FILE__;
local $ENV{RICEMATH_NBODY_LIB}  = undef;

for my $os (qw(linux darwin MSWin32)) {
    my @names = Math::RiceMath::Nbody::FFI::library_names($os);
    my $other = touch_file( File::Spec->catfile( $temp, 'libricemath_other_capi.so' ) );
    my $share = File::Spec->catdir( $temp, 'auto', 'share', 'dist', 'Math-RiceMath-Nbody' );
    make_path($share);
    my $fallback = touch_file( File::Spec->catfile( $share, $names[0] ) );
    local @INC = ( $temp, @INC );
    for my $name (@names) {
        my $own = touch_file( File::Spec->catfile( $temp, $name ) );

        # Given another library first, when the legacy Alien API runs, then the matching file wins.
        $modern    = 0;
        $broken    = 0;
        @requests  = ();
        @libraries = ( undef, $other, "$temp/missing/$name", $own );
        is( Math::RiceMath::Nbody::FFI::find_library($os), $own, "$os selects $name" );
        is( \@requests, ['dynamic_libs'],                        'legacy Alien API is used' );

        # Given only another module, when Alien is checked, then the share step is used.
        @libraries = ($other);
        is( Math::RiceMath::Nbody::FFI::find_library($os),
            $fallback, "$os rejects another module and continues to share" );

        # Given library_for, when the loader runs, then it requests the nbody library directly.
        $modern   = 1;
        $specific = $own;
        @requests = ();
        is( Math::RiceMath::Nbody::FFI::find_library($os), $own, "$os uses library_for" );
        is( \@requests, ['ricemath_nbody_capi'], 'specific API receives the library name' );
        for my $invalid ( undef, $other, "$temp/missing/$name" ) {
            $specific = $invalid;
            is( Math::RiceMath::Nbody::FFI::find_library($os),
                $fallback, 'invalid specific result continues to share' );
        }

        # Given either Alien API dies, when the loader runs, then the share step still works.
        $broken = 1;
        for my $api ( 0, 1 ) {
            $modern = $api;
            is( Math::RiceMath::Nbody::FFI::find_library($os),
                $fallback, 'Alien failure continues to share' );
        }

        # Given an explicit library, when Alien would die, then the explicit file wins.
        local $ENV{RICEMATH_NBODY_LIB} = $own;
        is( Math::RiceMath::Nbody::FFI::find_library($os),
            $own, 'environment override precedes Alien' );
    }
}

done_testing;

1;
