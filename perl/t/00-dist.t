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

# Given the CPAN workflow file, when read, then it tags, checks MetaCPAN and uploads only on tag pushes.
# The file is outside perl/, so the check runs only in a repository checkout.
if ( -e File::Spec->catfile( $root, File::Spec->updir, '.git' ) ) {
    my $workflow
        = File::Spec->catfile( $root, File::Spec->updir, '.github', 'workflows', 'cpan.yml' );
    ok( -f $workflow, 'cpan.yml exists' );
    open my $wf, '<', $workflow or croak "$workflow: $!";
    my $yaml = do { local $/ = undef; <$wf> };
    close $wf or croak "close: $!";
    like(
        $yaml,
        qr{tags:\s*\[\s*'v\*',\s*'perl-v\*'\s*\]}msx,
        'cpan.yml triggers on v* and perl-v* tags'
    );
    like( $yaml, qr{^\s*workflow_dispatch:}msx, 'cpan.yml has a workflow_dispatch trigger' );
    like(
        $yaml,
        qr{fastapi[.]metacpan[.]org/v1/release/Math-RiceMath-Nbody-}msx,
        'cpan.yml checks MetaCPAN for duplicates'
    );
    my ( $test_part, $publish ) = $yaml =~ m{\A (.*?) ^ [ ]{2} publish: \n (.*) \z}msx;
    ok( defined $publish, 'cpan.yml has a publish job' );
    $publish //= q{};
    like( $publish, qr{environment:\s+cpan}msx,               'publish job uses environment cpan' );
    like( $publish, qr{github[.]event_name\s*==\s*'push'}msx, 'publish job requires a push event' );
    like(
        $publish,
        qr{startsWith\(github[.]ref,\s*'refs/tags/v'\)}msx,
        'publish job requires a v* tag'
    );
    like(
        $publish,
        qr{startsWith\(github[.]ref,\s*'refs/tags/perl-v'\)}msx,
        'publish job requires a perl-v* tag'
    );
    like( $publish, qr{cpan-upload}msx, 'publish job runs cpan-upload' );
    unlike( $test_part // q{}, qr{cpan-upload}msx, 'the test job never uploads' );
}

done_testing;

1;
