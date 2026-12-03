package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec            ();
use FindBin               ();
use Math::RiceMath::Nbody ();

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "close $path: $!";
    return $text;
}

# Given the document and example, when checked, then their code and output agree line by line.
my $root   = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir );
my $doc    = read_text( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my $script = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );
my ($code) = $doc =~ / ^ ```perl \n (.*?) ^ ``` $ /gmsx;
is( $code, read_text($script), 'document Perl block equals example.pl' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ( undef, $after ) = split /\Q$marker\E\n/x, $doc, 2;
my ($expected) = ( $after // q{} ) =~ /\A ```text \n (.*?) ^ ``` $/msx;
ok( defined $expected && length $expected, 'document has a nonempty expected output block' );
open my $run, '-|', $^X, '-I' . File::Spec->catdir( $root, 'perl', 'lib' ), $script
    or croak "run example: $!";
my @actual = <$run>;
ok( close($run), 'example exits successfully' );
my @expected      = split /(?<=\n)/x, $expected // q{};
my $prefix        = defined $expected ? substr( $doc, 0, index( $doc, $expected ) ) : q{};
my $document_line = 1 + ( $prefix =~ tr/\n/\n/ );
is( scalar @actual, scalar @expected, 'output line count' );

for my $index ( 0 .. $#expected ) {
    my $line = $document_line + $index;
    is( $actual[$index], $expected[$index],
        'example output line ' . ( $index + 1 ) . " (docs/perl.md line $line)" );
}

# Given the export list, when the API table is checked, then every public name has a row.
my %documented;
while ( $doc =~ /^ [|][ ] ` (\w+) ` [ ] [|][ ] ` (\w+) ` [ ] [|]/gmsx ) {
    @documented{ $1, $2 } = ( 1, 1 );
}
for my $name (@Math::RiceMath::Nbody::EXPORT_OK) {
    ok( $documented{$name}, "$name is in the API table" );
}

done_testing;

1;
