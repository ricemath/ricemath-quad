package Math::RiceMath::Quad;

use strict;
use warnings;

our $VERSION = '0.1.0';

use Exporter 'import';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Quad - Perl binding of the ricemath-quad C library

=head1 SYNOPSIS

    use Math::RiceMath::Quad ();
    print $Math::RiceMath::Quad::VERSION, "\n";

=head1 DESCRIPTION

This module binds the C library that the C<capi/> crate builds, with
L<FFI::Platypus>. Later releases add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
