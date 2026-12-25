package main;
use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Spec;
use FindBin qw($Bin);

# Given the C header, when the module source is read, then each C function has a Perl function,
# except the names in %exception, each with its reason. This test needs no native library.
my $header = File::Spec->catfile( $Bin, File::Spec->updir, File::Spec->updir,
    qw(capi include ricemath_quad.h) );
my $source = File::Spec->catfile( $Bin, File::Spec->updir, qw(lib Math RiceMath Quad.pm) );
skip_all('the C header is not in this tarball') if !-f $header;

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "close: $!";
    return $text;
}

my %exception = (
    code_name                  => 'C helper for message text; Perl throws error classes',
    error_kind                 => 'C helper; Perl throws error classes',
    error_kind_name            => 'C helper; Perl throws error classes',
    status_name                => 'C helper for message text; Perl reads the status field',
    version                    => 'C helper; the module has its own $VERSION',
    gauss_legendre_order       => 'C table helper; the order list is in the documentation',
    gauss_legendre_order_count => 'C table helper; the order list is in the documentation',
    pair_points                => 'C table helper; the pair sizes are in the documentation',
    options_default            => 'Perl fills the defaults when options is undef',
    options_default_f32        => 'Perl fills the defaults when options is undef',
);

my %have;
$have{$_} = 1 for slurp($source) =~ m{^\s+\[\s*'(\w+)',}gmsx;
$have{ $_ . '_f32' } = 1 for keys %have;
my %want_set;
$want_set{$_} = 1 for slurp($header) =~ m{\brm_quad_(\w+)\(}gmsx;
my @want = sort keys %want_set;
ok( scalar @want > 50, 'the header lists functions' );
my @missing = grep { !$have{$_} && !$exception{$_} } @want;
is( \@missing, [], 'every function of the C header is in Perl or has an exception' );
done_testing;
1;
