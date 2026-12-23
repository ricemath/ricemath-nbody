package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/lib";
use Guard ();

BEGIN {
    my $why = Guard::missing(qw(platypus library repo));
    plan skip_all => $why if defined $why;
}
use File::Spec            ();
use FindBin               ();
use Math::RiceMath::Nbody ();

plan skip_all => 'repository checkout required'
    if !-e File::Spec->catfile( $FindBin::Bin, ( File::Spec->updir ) x 2, '.git' );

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
my ($code) = $doc =~ / ^ ```perl \n ( package [ ] main; .*? ) ^ ``` $ /gmsx;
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

# Given each function section, when its example runs, then the output is the block after it.
# The run needs FFI::Platypus and the shared C library. Without them the test is skipped, and
# go/pages_test.go compares each output block with the replay of the same call in Go.
my @examples;
my $perl_block = qr/ ^ ```perl \n ( (?: (?! ``` ) [^\n]* \n )* ) ^ ``` \n \n /msx;
my $note_line  = qr/ (?: <!-- [^\n]* --> \n )? /msx;
my $text_block = qr/ ```text \n (.*?) ^ ``` $ /msx;
while ( $doc =~ /$perl_block $note_line $text_block/gmsx ) {
    push @examples, [ $1, $2 ];
}
is( scalar @examples, 46, 'the page has three programs and 43 function examples' );
my @sections = $doc =~ / ^ \#\#\# [ ] ` (\w+) ` $ /gmsx;
is( scalar @sections, 43, 'the page has 43 function sections' );
my $library_ready = eval { require FFI::Platypus; 1 }
    && ( $ENV{RICEMATH_NBODY_LIB}
    || -e File::Spec->catfile( $root, 'target', 'release', 'libricemath_nbody_capi.so' )
    || -e File::Spec->catfile( $root, 'target', 'release', 'libricemath_nbody_capi.dylib' ) );
SKIP: {
    skip 'FFI::Platypus or the shared C library is missing', scalar @examples if !$library_ready;
    my $number = 0;
    for my $example (@examples) {
        $number++;
        my ( $source, $want ) = @{$example};
        my $file = File::Spec->catfile( File::Spec->tmpdir, "ricemath_doc_example_$$.pl" );
        open my $out, '>', $file or croak "$file: $!";
        print {$out} $source or croak "write $file: $!";
        close $out           or croak "close $file: $!";
        open my $pipe, '-|', $^X, '-I' . File::Spec->catdir( $root, 'perl', 'lib' ), $file
            or croak "run example: $!";
        my $got = do { local $/ = undef; <$pipe> };
        close $pipe or croak "example $number failed";
        unlink $file;
        is( $got, $want, "page example $number prints the block after it" );
    }
}

done_testing;

1;
