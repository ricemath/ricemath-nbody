package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Cwd        ();
use File::Find ();
use File::Spec ();
use FindBin    ();

my $root = Cwd::abs_path( File::Spec->catdir( $FindBin::Bin, File::Spec->updir ) );

my %on_disk;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $root );
            $rel =~ s{\\}{/}gmsx;
            return if $rel =~ m{\A (?: META[.](?:yml|json) | MYMETA[.].* ) \z}msx;
            return if $rel =~ m{\A (?: Makefile | Makefile[.]old | pm_to_blib ) \z}msx;
            return if $rel =~ m{\A (?: blib | _eumm | Math-RiceMath-Nbody-v[\d.]+ ) /}msx;
            return if $rel =~ m{[.]tar[.]gz \z}msx;
            $on_disk{$rel} = 1;
        },
    },
    $root
);

open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or croak "MANIFEST: $!";
my %listed;
while ( my $line = <$fh> ) {
    chomp $line;
    $line =~ s{\s{2,}.*\z}{}msx;
    next if $line eq q{};
    $listed{$line} = 1;
}
close $fh or croak "close: $!";

for my $file ( sort keys %on_disk ) {
    ok( $listed{$file}, "$file is in MANIFEST" );
}
for my $file ( sort keys %listed ) {
    ok( -f File::Spec->catfile( $root, $file ), "MANIFEST line $file exists" );
}

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
require Math::RiceMath::Nbody;
if ( -f $cargo ) {
    open my $cf, '<', $cargo or croak "Cargo.toml: $!";
    my $cargo_version;
    while ( my $line = <$cf> ) {
        if ( $line =~ m{\A version \s* = \s* "([^"]+)"}msx ) {
            $cargo_version = $1;
            last;
        }
    }
    close $cf or croak "close: $!";
    ( my $perl_version = $Math::RiceMath::Nbody::VERSION ) =~ s{\A v}{}msx;
    is( $perl_version, $cargo_version, 'VERSION equals Cargo.toml version' );
}
ok( Math::RiceMath::Nbody->can('import'), 'the module loads' );

done_testing;

1;
