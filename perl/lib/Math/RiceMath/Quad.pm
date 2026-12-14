package Math::RiceMath::Quad;
use strict;
use warnings;
our $VERSION = 'v0.1.1';
use Exporter 'import';
use Math::RiceMath::Quad::FFI;
our @EXPORT_OK;
my @functions = (
    [ 'adaptive_simpson', 'rm_quad_adaptive_simpson', 'f a b options',             'Integral' ],
    [ 'exp_sinh',         'rm_quad_exp_sinh',         'f a b options',             'Integral' ],
    [ 'gauss_legendre',   'rm_quad_gauss_legendre',   'f a b n',                   'Scalar' ],
    [ 'gauss_kronrod',    'rm_quad_gauss_kronrod',    'f a b pair',                'Rule' ],
    [ 'qag',              'rm_quad_qag',              'f a b pair options work',   'Integral' ],
    [ 'qags',             'rm_quad_qags',             'f a b options work',        'Integral' ],
    [ 'qagp',             'rm_quad_qagp',             'f a b points options work', 'Integral' ],
    [ 'qagi',             'rm_quad_qagi',             'f a b options work',        'Integral' ],
    [ 'romberg',          'rm_quad_romberg',          'f a b options',             'Integral' ],
    [ 'trapezoid',        'rm_quad_trapezoid',        'y dx',                      'Scalar' ],
    [ 'trapezoid_x',      'rm_quad_trapezoid_x',      'x y',                       'Scalar' ],
    [ 'simpson',          'rm_quad_simpson',          'y dx',                      'Scalar' ],
    [ 'sinh_sinh',        'rm_quad_sinh_sinh',        'f options',                 'Integral' ],
    [ 'tanh_sinh',        'rm_quad_tanh_sinh',        'f a b options',             'Integral' ],
);

for my $row (@functions) {
    my ( $name, $cname, $arguments, $kind ) = @{$row};
    my @public = split /\s+/msx, $arguments;
    $arguments =~ s{options \s+ work}{work options}msx;
    my @cargs = split /\s+/msx, $arguments;
    for my $small ( 0, 1 ) {
        my $suffix = $small ? '_f32' : q{};
        my $export = $name . $suffix;
        push @EXPORT_OK, $export;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- generate the public API from one table
        *{$export} = sub {
            my %values;
            @values{@public} = @_;
            return Math::RiceMath::Quad::FFI::invoke( $cname . $suffix,
                \@cargs, $kind, $small, @values{@cargs} );
        };
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Quad - Perl binding of the ricemath-quad C library

=head1 SYNOPSIS

    use Math::RiceMath::Quad qw(qags);
    my $r = qags(sub { $_[0] ** 2 }, 0, 1, {}, 50);

Options: hash reference with epsabs, epsrel, max_evaluations; undef uses defaults.
Work: 50, 200 or 1000. Pair: 1..6 selects GK15, GK21, GK31, GK41, GK51, GK61.
Arrays: array references. Scalar rules return numbers; other rules return hashes
of the C result fields. Each _f32 twin uses C float inputs and outputs.

=head1 FUNCTIONS

    adaptive_simpson(f, a, b, options), adaptive_simpson_f32
    exp_sinh(f, a, b, options), exp_sinh_f32
    gauss_legendre(f, a, b, n), gauss_legendre_f32
    gauss_kronrod(f, a, b, pair), gauss_kronrod_f32
    qag(f, a, b, pair, options, work), qag_f32
    qags(f, a, b, options, work), qags_f32
    qagp(f, a, b, points, options, work), qagp_f32
    qagi(f, a, b, options, work), qagi_f32
    romberg(f, a, b, options), romberg_f32
    trapezoid(y, dx), trapezoid_f32
    trapezoid_x(x, y), trapezoid_x_f32
    simpson(y, dx), simpson_f32
    sinh_sinh(f, options), sinh_sinh_f32
    tanh_sinh(f, a, b, options), tanh_sinh_f32

=head1 ERRORS

Nonzero C codes throw L<Math::RiceMath::Quad::Error> subclasses with status
(full code), kind, kind_name, position (zero-based C argument), field, reason
and marked numeric detail fields. Integral status is separate from error codes.
LibraryNotFound names both search locations. Callback exceptions are contained
until C returns, then rethrown unchanged. Each call owns its detail record.

=head1 LICENSE

MIT OR Apache-2.0

=cut
