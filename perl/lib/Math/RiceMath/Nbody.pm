package Math::RiceMath::Nbody;

use strict;
use warnings;

our $VERSION = '0.1.0';

use Exporter 'import';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Nbody - Perl binding of the ricemath-nbody C library

=head1 SYNOPSIS

    use Math::RiceMath::Nbody ();
    print "version $Math::RiceMath::Nbody::VERSION\n";

=head1 DESCRIPTION

This module binds the C library built by the C<capi/> crate with FFI::Platypus.
This first part holds the distribution only; later parts add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
