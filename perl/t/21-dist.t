package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use CPAN::Meta         ();
use Config             ();
use Cwd                qw(getcwd);
use ExtUtils::Manifest ();
use File::Copy         qw(copy);
use File::Find         ();
use File::Path         qw(make_path);
use File::Spec         ();
use File::Temp         qw(tempdir);
use FindBin            ();

## no critic (Variables::ProhibitPackageVars) -- Config exposes the configured make command
my $make = $Config::Config{make} || 'make';
my ($available) = grep { -f $_ && -x _ }
    map { File::Spec->catfile( $_, $make ) } File::Spec->path;
$available = $make if File::Spec->file_name_is_absolute($make) && -x $make;
plan skip_all => "make is missing ($make)" if !$available;
plan skip_all => 'repository checkout required'
    if !-e File::Spec->catfile( $FindBin::Bin, ( File::Spec->updir ) x 2, '.git' );

# Given a temporary copy outside the checkout, when packaged, then distcheck and dist succeed.
my $source = File::Spec->rel2abs( File::Spec->catdir( $FindBin::Bin, File::Spec->updir ) );
my $temp   = tempdir( CLEANUP => 1, TMPDIR => 1 );
my $dist   = File::Spec->catdir( $temp, 'perl' );
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            my $target
                = File::Spec->catfile( $dist, File::Spec->abs2rel( $File::Find::name, $source ) );
            if ( -d $File::Find::name ) {
                make_path($target);
            }
            elsif ( -f $File::Find::name ) {
                copy( $File::Find::name, $target ) or croak "copy: $!";
            }
            return;
        },
    },
    $source
);
my $cwd = getcwd();
chdir $dist or croak "chdir $dist: $!";
my $success = eval {
    local $SIG{ALRM} = sub { croak 'distribution check exceeded 45 seconds' };
    alarm 45;
    ok( -f 'examples/example.pl', 'distribution includes the checked example' );
    is( [ ExtUtils::Manifest::manicheck() ], [], 'every MANIFEST entry exists' );
    is( [ ExtUtils::Manifest::filecheck() ], [], 'MANIFEST includes every source file' );
    is( system( $^X, 'Makefile.PL' ),        0,  'perl Makefile.PL succeeds' );

    # Given generated metadata, when read, then Alien is a runtime prerequisite.
    my $meta    = CPAN::Meta->load_file('MYMETA.json');
    my $runtime = $meta->prereqs->{runtime}{requires};
    ok( exists $runtime->{'Alien::RiceMath'}, 'Alien::RiceMath is a runtime prerequisite' );
    is( system( $available, 'distcheck' ), 0, 'make distcheck succeeds' );
    is( system( $available, 'dist' ),      0, 'make dist succeeds' );
    my @tarballs = glob 'Math-RiceMath-Nbody-*.tar.gz';
    is( \@tarballs, ['Math-RiceMath-Nbody-v0.1.2.tar.gz'], 'the v0.1.2 tarball was created' );
    ok( -s $tarballs[0], 'distribution tarball is nonempty' ) if @tarballs;
    alarm 0;
    1;
};
my $error = $@;
alarm 0;
chdir $cwd or croak "restore working directory: $!";
croak $error if !$success;

# Given the LICENSE file of the distribution, when read, then it has the full Apache 2.0 text and the MIT text.
my $licence_path = File::Spec->catfile( $FindBin::Bin, File::Spec->updir, 'LICENSE' );
open my $licence_fh, '<', $licence_path or croak "open $licence_path: $!";
my @licence_lines = <$licence_fh>;
close $licence_fh or croak "close $licence_path: $!";
chomp @licence_lines;
my $apache_text = 'TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION';
my $mit_text    = 'Permission is hereby granted, free of charge';
my @apache_hits = grep { $_ eq $apache_text } @licence_lines;
my @mit_hits    = grep { index( $_, $mit_text ) == 0 } @licence_lines;
ok( scalar @apache_hits, 'LICENSE has the full Apache 2.0 terms' );
ok( scalar @mit_hits,    'LICENSE has the full MIT text' );

done_testing;

1;
