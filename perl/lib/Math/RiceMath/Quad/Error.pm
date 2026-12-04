package Math::RiceMath::Quad::Error;
use strict;
use warnings;
use overload
    '""'     => sub { $_[0]->{reason} || $_[0]->{kind_name} || 'quadrature error' },
    fallback => 1;
sub throw { my ( $class, $fields ) = @_; die bless $fields, $class; }    ## no critic (ErrorHandling::RequireCarping) -- throw a typed exception

sub from_detail {
    my ( $class, $code, $detail, $lib ) = @_;
    my $kind   = $lib->function( 'rm_quad_error_kind',      ['sint32'], 'sint32' )->call($code);
    my $name   = $lib->function( 'rm_quad_error_kind_name', ['sint32'], 'string' )->call($code);
    my %fields = (
        status    => $code,
        kind      => $kind,
        kind_name => $name,
        field     => $detail->field,
        reason    => $detail->reason,
        position  => $code >= 256 ? ( $code >> 8 ) - 1 : undef
    );
    $fields{$_} =~ s{\x00.*\z}{}msx for qw(field reason);
    my @numbers = qw(expected found index expected_value found_value);
    for my $i ( 0 .. $#numbers ) {
        my $key = $numbers[$i];
        $fields{$key} = $detail->$key if $detail->set & ( 1 << $i );
    }
    my %classes = (
        2 => 'NonFiniteValue',
        3 => 'InvalidInput',
        5 => 'NullPointer',
        6 => 'Panic',
        7 => 'UnknownError'
    );
    return ( __PACKAGE__ . '::' . ( $classes{$kind} // 'UnknownError' ) )->throw( \%fields );
}

# Named accessors preserve absent optional numeric fields as undef.
for my $field (
    qw(status kind kind_name field reason position expected found index expected_value found_value))
{
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- install the fixed accessor set
    *{$field} = sub { return $_[0]->{$field}; };
}
for my $name (qw(NonFiniteValue InvalidInput NullPointer Panic UnknownError LibraryNotFound)) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- establish the fixed exception hierarchy
    @{ __PACKAGE__ . '::' . $name . '::ISA' } = (__PACKAGE__);
}
1;
__END__
=head1 NAME

Math::RiceMath::Quad::Error - Typed C return codes and optional error detail

=head1 DESCRIPTION

Accessors expose status (the complete C code), kind, kind_name, field, reason,
position and the five optional number fields. An unset number returns undef.
Subclasses are NonFiniteValue, InvalidInput, NullPointer, Panic, UnknownError
and LibraryNotFound. Stringification gives the C reason or kind name.

=cut
