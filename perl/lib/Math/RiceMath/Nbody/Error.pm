package Math::RiceMath::Nbody::Error;

use strict;
use warnings;

our $VERSION = '0.1.0';

use overload '""' => sub { $_[0]->message }, 'bool' => sub { 1 }, fallback => 1;

my @FIELDS = qw(status kind kind_name field reason position message set
    expected found index expected_value found_value);

# One subclass per C kind (1 to 5) and the library failure.
our %CLASS_OF_KIND = ( 1 => 'InvalidInput', 2 => 'NoValue', 3 => 'NullPointer', 4 => 'Panic', 5 => 'UnknownError' );

## no critic (TestingAndDebugging::ProhibitNoStrict) -- installs accessors and subclasses
no strict 'refs';
for my $name (@FIELDS) {
    *{ __PACKAGE__ . "::$name" } = sub { return $_[0]{$name} };
}
@{ __PACKAGE__ . "::${_}::ISA" } = (__PACKAGE__) for values %CLASS_OF_KIND, 'LibraryNotFound';
use strict 'refs';

sub new {
    my ( $class, %arg ) = @_;
    return bless {%arg}, $class;
}

sub throw {
    my $class = shift;
    ## no critic (ErrorHandling::RequireCarping) -- the exception is an object
    die $class->new(@_);
}

sub class_for_kind {
    my ( undef, $kind ) = @_;
    return __PACKAGE__ . q{::} . ( $CLASS_OF_KIND{ $kind || 0 } || 'UnknownError' );
}

1;

__END__

=head1 NAME

Math::RiceMath::Nbody::Error - exception classes of Math::RiceMath::Nbody

=head1 DESCRIPTION

A failed C call throws one subclass: C<InvalidInput>, C<NoValue>, C<NullPointer>,
C<Panic>, C<UnknownError> (C kinds 1 to 5) or C<LibraryNotFound>. It stringifies to
its message.

=head1 METHODS

C<throw>, C<new>, C<class_for_kind>, and the accessors C<status>, C<kind>,
C<kind_name>, C<field>, C<reason>, C<position>, C<message>, C<expected>, C<found>,
C<index>, C<expected_value>, C<found_value> (undef when the C detail does not set them).

=head1 LICENSE

MIT OR Apache-2.0

=cut
