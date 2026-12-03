package Math::RiceMath::Nbody::Error;

use strict;
use warnings;

our $VERSION = '0.1.0';

use overload '""' => sub { $_[0]->message }, 'bool' => sub { 1 }, fallback => 1;

my @FIELDS = qw(status kind kind_name field reason position message set
    expected found index expected_value found_value);

for my $name (@FIELDS) {
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- installs the accessors
    no strict 'refs';
    *{ __PACKAGE__ . "::$name" } = sub { return $_[0]{$name} };
}

sub new {
    my ( $class, %arg ) = @_;
    return bless {%arg}, $class;
}

sub throw {
    my $class = shift;
    ## no critic (ErrorHandling::RequireCarping) -- the exception is an object
    die $class->new(@_);
}

# One subclass per C kind (1 to 5) and the library failure.
our %CLASS_OF_KIND = (
    1 => 'InvalidInput',
    2 => 'NoValue',
    3 => 'NullPointer',
    4 => 'Panic',
    5 => 'UnknownError',
);

for my $suffix ( values %CLASS_OF_KIND, 'LibraryNotFound' ) {
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- installs the subclass
    no strict 'refs';
    @{ __PACKAGE__ . "::${suffix}::ISA" } = (__PACKAGE__);
}

sub class_for_kind {
    my ( undef, $kind ) = @_;
    my $suffix = $CLASS_OF_KIND{ $kind || 0 } || 'UnknownError';
    return __PACKAGE__ . "::$suffix";
}

1;

__END__

=head1 NAME

Math::RiceMath::Nbody::Error - exception classes of Math::RiceMath::Nbody

=head1 SYNOPSIS

    use Math::RiceMath::Nbody qw(norm);
    eval { norm( [ 1, 2 ] ) };
    if ( ref $@ && $@->isa('Math::RiceMath::Nbody::Error::InvalidInput') ) {
        print $@->field, ' ', $@->reason, "\n";
    }

=head1 DESCRIPTION

A failed C call throws an object of one subclass of this class. The object
stringifies to its message.

=head1 SUBCLASSES

C<InvalidInput>, C<NoValue>, C<NullPointer>, C<Panic> and C<UnknownError> (the C
kinds 1 to 5) and C<LibraryNotFound> (all under C<Math::RiceMath::Nbody::Error::>).

=head1 METHODS

=over 4

=item throw(%fields)

Dies with a new object.

=item status, kind, kind_name, field, reason, position, message

The C code, the kind, the kind name, the name of the core field, the reason text,
the zero-based position of the C argument (or undef) and the message.

=item expected, found, index, expected_value, found_value

The number fields that the C detail marks as set; undef for the others.

=item class_for_kind(kind)

The class name for a C kind.

=item new(%fields)

Makes an object without throwing it.

=back

=head1 LICENSE

MIT OR Apache-2.0

=cut
