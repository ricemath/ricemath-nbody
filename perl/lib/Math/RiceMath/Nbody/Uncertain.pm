package Math::RiceMath::Nbody::Uncertain;

use strict;
use warnings;

our $VERSION = 'v0.1.2';

use Carp                         ();
use Math::RiceMath::Nbody::Error ();
use Math::RiceMath::Nbody::FFI   ();

# Input names and output names of the functions that accept a record { value, std_dev }.
my %INPUT = (
    hill_radius                  => [qw(a e mu_body mu_central)],
    changeover_weight            => [qw(r r_crit)],
    changeover_weight_derivative => [qw(r r_crit)],
    mutual_hill_radius           => [qw(a1 a2 mu1 mu2 mu_central)],
    henon_units_hm86             => [qw(total_mass virial_radius g)],
);
my @UNIT = qw(length mass time);

# Slots of one output: value, std_dev, note, then one gradient entry for each input.
sub accepts {
    my ($name) = @_;
    return exists $INPUT{$name};
}

sub has_record {
    my @args = @_;
    return scalar grep { ref $_ } @args;
}

sub _pointer {
    my ( $keep, $bytes ) = @_;
    require FFI::Platypus::Buffer;
    push @{$keep}, $bytes;
    return FFI::Platypus::Buffer::scalar_to_pointer( $keep->[-1] );
}

# A plain number is an exact input; a record has value and std_dev; an object of another library
# (it has correlations that this call cannot keep) is refused.
sub _split {
    my ( $name, $input, $arg ) = @_;
    return ( $arg, 0 ) if !ref $arg;
    Carp::croak( "$name: argument $input is an object of class "
            . ref($arg)
            . ', its correlations would be lost; pass { value => ..., std_dev => ... }' )
        if Scalar::Util::blessed($arg);
    Carp::croak("$name: argument $input is not a number or a record { value, std_dev }")
        if ref $arg ne 'HASH' || !exists $arg->{value} || !exists $arg->{std_dev};
    return ( $arg->{value}, $arg->{std_dev} );
}

sub _throw {
    my ( $name, $code, $detail ) = @_;
    my $kind      = Math::RiceMath::Nbody::FFI::kind($code);
    my %kind_name = ( 6 => 'bad_std_dev', 7 => 'bad_correlation', 8 => 'unavailable' );
    my $kind_name = $kind_name{$kind} // Math::RiceMath::Nbody::FFI::kind_name($code);
    my $position  = ( $code >> 8 ) ? ( $code >> 8 ) - 1 : undef;
    my %field     = (
        status    => $code,
        kind      => $kind,
        set       => $detail->set,
        field     => unpack( 'Z*', $detail->field ),
        reason    => unpack( 'Z*', $detail->reason ),
        kind_name => $kind_name,
        position  => $position,
    );
    $field{message} = "$name: $field{reason} (field $field{field}, status $code)";
    return Math::RiceMath::Nbody::Error->class_for_kind($kind)->throw(%field);
}

# Calls the _propagate form of the C library; the inputs are independent (no correlation matrix).
sub call {
    my ( $name, $suffix, @args ) = @_;
    require Scalar::Util;
    my @names = @{ $INPUT{$name} };
    Carp::croak( "$name: expected " . scalar(@names) . ' arguments' ) if @args != @names;
    my $pack = $suffix ? 'f' : 'd';
    my ( @value, @sd );
    for my $k ( 0 .. $#names ) {
        my ( $v, $s ) = _split( $name, $names[$k], $args[$k] );
        push @value, $v;
        push @sd,    $s;
    }
    my $n_out = $name eq 'henon_units_hm86' ? 3 : 1;
    my @keep;
    my $size = length pack $pack, 0;
    my @ptr  = (
        _pointer( \@keep, pack $pack . q{*}, @value ),
        _pointer( \@keep, pack $pack . q{*}, @sd ),
        undef,
        _pointer( \@keep, "\0" x ( $size * $n_out ) ),
        _pointer( \@keep, "\0" x ( $size * $n_out ) ),
        _pointer( \@keep, "\0" x ( 4 * $n_out ) ),
        _pointer( \@keep, "\0" x ( $size * $n_out * @names ) ),
    );
    Math::RiceMath::Nbody::FFI::ffi();
    my $detail = Math::RiceMath::Nbody::Detail->new;
    my $code   = Math::RiceMath::Nbody::FFI::call(
        "rm_nbody_${name}${suffix}_propagate",
        [ ('opaque') x 7 ],
        [ @ptr, $detail ]
    );
    _throw( $name, $code, $detail ) if $code;
    my @out_value = unpack $pack . q{*}, $keep[2];
    my @out_sd    = unpack $pack . q{*}, $keep[3];
    my @note      = unpack q{l*}, $keep[4];
    my @grad      = unpack $pack . q{*}, $keep[5];
    my ( @row, %unavailable, @warning );

    for my $i ( 0 .. $n_out - 1 ) {
        my $note = $note[$i];
        my $out  = $name eq 'henon_units_hm86' ? $UNIT[$i] : $name;
        if ( ( $note & 255 ) == 2 ) {
            $unavailable{$out} = 'the std_dev is not finite';
            push @row, undef;
            next;
        }
        if ( $note & 255 ) {
            my $w = "near_limit: $names[ ( $note >> 8 ) - 1 ]";
            push @warning, $w if !grep { $_ eq $w } @warning;
        }
        my @g   = @grad[ $i * @names .. ( $i + 1 ) * @names - 1 ];
        my %one = ( value => $out_value[$i], std_dev => $out_sd[$i], gradient => \@g );
        push @row, \%one;
    }
    Carp::carp($_) for @warning;
    my %result = %{ $row[0] // {} };
    if ( $n_out == 3 ) {
        %result = map { $UNIT[$_] => $row[$_] } 0 .. 2;
    }
    $result{warnings}    = \@warning;
    $result{unavailable} = \%unavailable if %unavailable;
    return \%result;
}

1;

__END__

=head1 NAME

Math::RiceMath::Nbody::Uncertain - internal: numbers with an uncertainty for the plain functions

=head1 DESCRIPTION

Internal. A function of C<Math::RiceMath::Nbody> that has an uncertain form calls this module when
an argument is a hash reference C<< { value => ..., std_dev => ... } >>. See the module
documentation of C<Math::RiceMath::Nbody>.

=cut
