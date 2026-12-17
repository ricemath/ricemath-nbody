package Guard;

use strict;
use warnings;
use Carp      qw(croak);
use File::Spec ();
use FindBin   ();

# Each check returns undef when the item is present, or the reason it is absent.
my %check = (
    platypus => sub {
        return eval { require FFI::Platypus; 1 } ? undef : 'FFI::Platypus is not installed';
    },
    library => sub {
        my $found = eval {
            require Math::RiceMath::Nbody::FFI;
            Math::RiceMath::Nbody::FFI::find_library();
        };
        return undef if defined $found;
        my $why = ref $@ && $@->can('message') ? $@->message : 'FFI::Platypus is not installed';
        return "the C library is not found ($why)";
    },
    repo => sub {
        my $git = File::Spec->catfile( $FindBin::Bin, ( File::Spec->updir ) x 2, '.git' );
        return -e $git ? undef : 'repository checkout required (no .git above perl/)';
    },
);

# Returns undef when every named item is present. Otherwise returns the reasons for a skip.
# Under RICEMATH_REQUIRE_PERL_DEPS (set by tools/gate.sh) a missing item is an error, not a skip.
sub missing {
    my @reasons;
    for my $item (@_) {
        my $check = $check{$item} or croak "unknown guard item $item";
        my $reason = $check->();
        push @reasons, $reason if defined $reason;
    }
    return if !@reasons;
    my $why = join '; ', @reasons;
    croak "required by the gate but missing: $why" if $ENV{RICEMATH_REQUIRE_PERL_DEPS};
    return $why;
}

1;
