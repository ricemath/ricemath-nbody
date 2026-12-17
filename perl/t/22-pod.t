package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/lib";
use Guard ();
BEGIN {
    my $why = Guard::missing( qw(platypus) );
    plan skip_all => $why if defined $why;
}
use File::Find            ();
use File::Spec            ();
use File::Temp            qw(tempfile);
use FindBin               ();
use Pod::Checker          ();
use Math::RiceMath::Nbody ();

# The test runs in the repository and in an unpacked tarball: both have lib/ and Changes
# one level above t/.
my $base = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
my $lib  = File::Spec->catdir( $base,         'lib' );
my $main = File::Spec->catfile( $lib, qw(Math RiceMath Nbody.pm) );

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "close $path: $!";
    return $text;
}

# Given every .pm file under lib/, when Pod::Checker runs, then it finds no error and no warning.
my @modules;
File::Find::find(
    { wanted => sub { push @modules, $File::Find::name if /[.]pm \z/x }, no_chdir => 1 }, $lib );
ok( scalar @modules, 'lib/ has .pm files' );
for my $file ( sort @modules ) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    open my $null, '>', File::Spec->devnull or croak "devnull: $!";
    $checker->parse_from_file( $file, $null );
    close $null or croak "close devnull: $!";
    is( [ $checker->num_errors, $checker->num_warnings ],
        [ 0,                    0 ],
        "$file has no POD error and no warning"
    );
}

# Given the main module, when its =head1 lines are read, then the 13 sections are in order.
my $text     = read_text($main);
my @required = (
    'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
    'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
    'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
    'COPYRIGHT AND LICENSE',
);
my @found = $text =~ /^ =head1 [ ]+ (.+?) [ ]* $/gmx;
is( \@found, \@required, 'the 13 =head1 sections are in order' );
like( $text, qr{ \Qhttps://justanyone.com\E }x, 'the license section links to justanyone.com' );

# Given @EXPORT_OK, when the POD is read, then each function has a non-empty =head2 section.
my %body;
for my $chunk ( split /^ (?= =head2 [ ] ) /mx, $text ) {
    my ( $name, $rest ) = $chunk =~ / \A =head2 [ ]+ (\w+) [ ]* \n ( .* ) /sx or next;
    $rest =~ s/ ^ =head1 .* //msx;
    $body{$name} = $rest;
}
my @exports = @Math::RiceMath::Nbody::EXPORT_OK;
ok( scalar @exports, 'the module has exports' );
for my $name (@exports) {
    ok( defined $body{$name} && $body{$name} =~ /\S/x, "$name has a =head2 section with text" );
}

# Given the SYNOPSIS, when the code block runs, then it exits 0 and prints something.
my ($synopsis)
    = $text =~ / ^ =head1 [ ] SYNOPSIS \n \n ( (?: [ ]{4} [^\n]* \n | \n )+? ) (?= ^ \S ) /msx;
ok( defined $synopsis && length $synopsis, 'the SYNOPSIS has a code block' );
$synopsis //= q{};
$synopsis =~ s/ ^ [ ]{4} //gmx;
unlike(
    $synopsis,
    qr/ \A \s* (?: (?: use | print ) [^\n]* \n \s* )*? print [^\n]* [\$] VERSION /x,
    'the SYNOPSIS does not only print VERSION'
);
like( $synopsis, qr/ \b printf \b | \b print \b /x, 'the SYNOPSIS prints results' );

sub run_perl {
    my ($code) = @_;
    my ( $fh, $name ) = tempfile( SUFFIX => '.pl', TMPDIR => 1, UNLINK => 1 );
    print {$fh} $code or croak "write $name: $!";
    close $fh         or croak "close $name: $!";
    open my $pipe, '-|', $^X, '-I' . $lib, $name or croak "run: $!";
    my $output = do { local $/ = undef; <$pipe> };
    my $ok     = close $pipe;
    return ( $ok, $output // q{} );
}

# The run needs the native library. A bare machine without it skips the run.
my ($have_lib)
    = run_perl(
    'use Math::RiceMath::Nbody qw(energy); energy([1],[[0,0,0]],[[0,0,0]],0); print "ok\n";');
SKIP: {
    skip 'no native ricemath-nbody-capi library on this machine', 2 if !$have_lib;
    my ( $ok, $output ) = run_perl($synopsis);
    ok( $ok,            'the SYNOPSIS exits 0' );
    ok( length $output, 'the SYNOPSIS prints a non-empty result' );
}

# Given Changes, when it is read, then it mentions the current version without a leading v.
my $changes = read_text( File::Spec->catfile( $base, 'Changes' ) );
( my $version = $Math::RiceMath::Nbody::VERSION ) =~ s/ \A v //x;
like( $changes, qr/ \b v? \Q$version\E \b /x, "Changes mentions $version" );

done_testing;

1;
