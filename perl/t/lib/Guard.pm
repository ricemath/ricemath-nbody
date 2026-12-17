package Guard;

use strict;
use warnings;
use Carp       qw(croak);
use File::Spec ();
use FindBin    ();

# Each check returns undef when the item is present, or the reason it is absent.
my %check = (
    platypus => sub {
        return if eval { require FFI::Platypus; 1 };
        return 'FFI::Platypus is not installed';
    },
    library => sub {
        my $found = eval {
            require Math::RiceMath::Nbody::FFI;
            Math::RiceMath::Nbody::FFI::find_library();
        };
        return if defined $found;
        my $why = ref $@ && $@->can('message') ? $@->message : 'FFI::Platypus is not installed';
        return
              'the ricemath C library is not found: set RICEMATH_NBODY_LIB to the library file;'
            . ' get the library from https://github.com/ricemath/ricemath-nbody/releases'
            . " ($why)";
    },
    repo => sub {
        my $git = File::Spec->catfile( $FindBin::Bin, ( File::Spec->updir ) x 2, '.git' );
        return -e $git ? undef : 'repository checkout required (no .git above perl/)';
    },
);

# Returns undef when every named item is present. Otherwise returns the reasons for a skip.
# Under RICEMATH_REQUIRE_PERL_DEPS (set by tools/gate.sh) a missing item is an error, not a skip.
sub missing {
    my (@items) = @_;
    my @reasons;
    for my $item (@items) {
        my $check  = $check{$item} or croak "unknown guard item $item";
        my $reason = $check->();
        push @reasons, $reason if defined $reason;
    }
    return if !@reasons;
    my $why = join '; ', @reasons;
    croak "required by the gate but missing: $why" if $ENV{RICEMATH_REQUIRE_PERL_DEPS};
    return $why;
}

1;

=head1 NAME

Guard - skip a Perl test with a reason when a needed item is absent

=head1 SYNOPSIS

    use Guard;
    my $why = Guard::missing(qw(platypus library));
    plan skip_all => $why if defined $why;

=head1 DESCRIPTION

C<missing> checks the named items (C<platypus>, C<library>, C<repo>) and returns the
reasons they are absent, or undef when all are present. Under C<RICEMATH_REQUIRE_PERL_DEPS>
a missing item is a croak instead, so that tools/gate.sh never skips.

=cut
