package Math::RiceMath::Quad;
use strict;
use warnings;
our $VERSION = '0.1.0';
use Exporter 'import';
use Math::RiceMath::Quad::FFI;
our @EXPORT_OK;
my @functions = (
    [   'adaptive_simpson',  'rm_quad_adaptive_simpson',
        [qw(f a b options)], [qw(f a b options)],
        'Integral'
    ],
    [ 'exp_sinh',       'rm_quad_exp_sinh', [qw(f a b options)], [qw(f a b options)], 'Integral' ],
    [ 'gauss_legendre', 'rm_quad_gauss_legendre', [qw(f a b n)],    [qw(f a b n)],    'Scalar' ],
    [ 'gauss_kronrod',  'rm_quad_gauss_kronrod',  [qw(f a b pair)], [qw(f a b pair)], 'Rule' ],
    [   'qag',                         'rm_quad_qag',
        [qw(f a b pair options work)], [qw(f a b pair work options)],
        'Integral'
    ],
    [ 'qags', 'rm_quad_qags', [qw(f a b options work)], [qw(f a b work options)], 'Integral' ],
    [   'qagp',                          'rm_quad_qagp',
        [qw(f a b points options work)], [qw(f a b points work options)],
        'Integral'
    ],
    [ 'qagi', 'rm_quad_qagi', [qw(f a b options work)], [qw(f a b work options)],     'Integral' ],
    [ 'romberg',     'rm_quad_romberg',     [qw(f a b options)], [qw(f a b options)], 'Integral' ],
    [ 'trapezoid',   'rm_quad_trapezoid',   [qw(y dx)],          [qw(y dx)],          'Scalar' ],
    [ 'trapezoid_x', 'rm_quad_trapezoid_x', [qw(x y)],           [qw(x y)],           'Scalar' ],
    [ 'simpson',     'rm_quad_simpson',     [qw(y dx)],          [qw(y dx)],          'Scalar' ],
    [ 'sinh_sinh',   'rm_quad_sinh_sinh',   [qw(f options)],     [qw(f options)],     'Integral' ],
    [ 'tanh_sinh',   'rm_quad_tanh_sinh',   [qw(f a b options)], [qw(f a b options)], 'Integral' ],
);

for my $row (@functions) {
    my ( $name, $cname, $public, $cargs, $kind ) = @{$row};
    for my $small ( 0, 1 ) {
        my $suffix = $small ? '_f32' : q{};
        my $export = $name . $suffix;
        push @EXPORT_OK, $export;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- generate the public API from one table
        *{$export} = sub {
            my %values;
            @values{ @{$public} } = @_;
            return Math::RiceMath::Quad::FFI::invoke( $cname . $suffix,
                $cargs, $kind, $small, @values{ @{$cargs} } );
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

=head1 DESCRIPTION

Functions accept positional arguments shown below. Options are a hash reference
(epsabs, epsrel, max_evaluations); undef uses C defaults. Work is 50, 200 or
1000. Pair is 1 through 6 for GK15, GK21, GK31, GK41, GK51 and GK61.
Arrays are array references. Scalar rules return a number; other rules return
hash references with all C result fields. Integral status is separate from
an error code. Each _f32 function uses C float inputs and outputs.

=head1 FUNCTIONS

=over

=item adaptive_simpson(f, a, b, options), adaptive_simpson_f32

=item exp_sinh(f, a, b, options), exp_sinh_f32

=item gauss_legendre(f, a, b, n), gauss_legendre_f32

=item gauss_kronrod(f, a, b, pair), gauss_kronrod_f32

=item qag(f, a, b, pair, options, work), qag_f32

=item qags(f, a, b, options, work), qags_f32

=item qagp(f, a, b, points, options, work), qagp_f32

=item qagi(f, a, b, options, work), qagi_f32

=item romberg(f, a, b, options), romberg_f32

=item trapezoid(y, dx), trapezoid_f32

=item trapezoid_x(x, y), trapezoid_x_f32

=item simpson(y, dx), simpson_f32

=item sinh_sinh(f, options), sinh_sinh_f32

=item tanh_sinh(f, a, b, options), tanh_sinh_f32

=back

=head1 ERRORS

Nonzero C codes throw L<Math::RiceMath::Quad::Error> subclasses with the full
code in status, the kind and name, zero-based C argument position, field,
reason and only the number fields marked by the C detail. Missing libraries
throw LibraryNotFound. A callback exception is caught before returning to C,
then rethrown unchanged after C returns. Calls own independent detail records.

=head1 LICENSE

MIT OR Apache-2.0

=cut
