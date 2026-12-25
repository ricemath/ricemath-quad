package Math::RiceMath::Quad;
use strict;
use warnings;
our $VERSION = 'v0.1.2';
use Exporter 'import';
use Math::RiceMath::Quad::FFI;
our @EXPORT_OK;
my @functions = (
    [ 'adaptive_simpson',   'rm_quad_adaptive_simpson',   'f a b options',             'Integral' ],
    [ 'exp_sinh',           'rm_quad_exp_sinh',           'f a b options',             'Integral' ],
    [ 'gauss_legendre',     'rm_quad_gauss_legendre',     'f a b n',                   'Scalar' ],
    [ 'gauss_kronrod',      'rm_quad_gauss_kronrod',      'f a b pair',                'Rule' ],
    [ 'qag',                'rm_quad_qag',                'f a b pair options work',   'Integral' ],
    [ 'qags',               'rm_quad_qags',               'f a b options work',        'Integral' ],
    [ 'qagp',               'rm_quad_qagp',               'f a b points options work', 'Integral' ],
    [ 'qagi',               'rm_quad_qagi',               'f a b options work',        'Integral' ],
    [ 'cauchy_pv',          'rm_quad_cauchy_pv',          'f a b c options work',      'Integral' ],
    [ 'cauchy_pv_infinite', 'rm_quad_cauchy_pv_infinite', 'f c options work',          'Integral' ],
    [ 'romberg',            'rm_quad_romberg',            'f a b options',             'Integral' ],
    [ 'trapezoid',          'rm_quad_trapezoid',          'y dx',                      'Scalar' ],
    [ 'trapezoid_x',        'rm_quad_trapezoid_x',        'x y',                       'Scalar' ],
    [ 'simpson',            'rm_quad_simpson',            'y dx',                      'Scalar' ],
    [ 'sinh_sinh',          'rm_quad_sinh_sinh',          'f options',                 'Integral' ],
    [ 'tanh_sinh',          'rm_quad_tanh_sinh',          'f a b options',             'Integral' ],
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
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- API table
        *{$export} = sub {
            my %values;
            @values{@public} = @_;
            return Math::RiceMath::Quad::FFI::invoke( $cname . $suffix,
                \@cargs, $kind, $small, @values{@cargs} );
        };
    }
}
# The functions below take a spec of "name:type" words in C argument order (see invoke_spec).
my @extended = (
    [ 'epsilon_limit',            'epsilon_limit',            'terms:vec n:n',                                'Extrapolation' ],
    [ 'simpson_x',                'simpson_x',                'x:vec y:vec n:n',                              'Scalar' ],
    [ 'trapezoid_x_u',            'trapezoid_x_u',            'x:vec y:vec u_y:vec n:n',                      'Uncertain' ],
    [ 'simpson_x_u',              'simpson_x_u',              'x:vec y:vec u_y:vec n:n w:work',               'Uncertain' ],
    [ 'trapezoid_xy_u',           'trapezoid_xy_u',           'x:vec u_x:vec y:vec u_y:vec n:n',              'Uncertain' ],
    [ 'integral_u_cov',           'integral_u_cov',           'weights:vec y:vec cov:mat n:n',                'Uncertain' ],
    [ 'integral_u_with_common',   'integral_u_with_common',   'weights:vec y:vec u_y:vec n:n u_common:real',  'Uncertain' ],
    [ 'peak_area_with_baseline',  'peak_area_with_baseline',  'x:vec y:vec u_y:vec n:n i_start:size i_end:size n_base:size', 'Uncertain' ],
    [ 'weights_trapezoid_x',      'weights_trapezoid_x',      'x:vec n:n',                                    'Buffer' ],
    [ 'weights_simpson_x',        'weights_simpson_x',        'x:vec n:n',                                    'Buffer' ],
    [ 'weights_between',          'weights_between',          'x:vec n:n a:real b:real',                      'Buffer' ],
    [ 'cumulative_trapezoid_x',   'cumulative_trapezoid_x',   'x:vec y:vec n:n',                              'Buffer' ],
    [ 'cumulative_simpson_x',     'cumulative_simpson_x',     'x:vec y:vec n:n',                              'Buffer' ],
    [ 'cumulative_trapezoid',     'cumulative_trapezoid',     'y:vec n:n dx:real',                            'Buffer' ],
    [ 'ooura_sin',                'ooura_sin',                'f:cb omega:real options:opt',                  'Integral' ],
    [ 'ooura_cos',                'ooura_cos',                'f:cb omega:real options:opt',                  'Integral' ],
    [ 'filon_sin',                'filon_sin',                'f:cb a:real b:real omega:real options:opt',    'Integral' ],
    [ 'filon_cos',                'filon_cos',                'f:cb a:real b:real omega:real options:opt',    'Integral' ],
    [ 'cubature',                 'cubature',                 'f:cbn dimension:dim lower:vec upper:vec limit:u32 options:opt', 'Integral' ],
    [ 'triangle_sym2',            'triangle_sym2',            'f:cbn vertices:verts2',                        'Scalar' ],
    [ 'tetrahedron_sym2',         'tetrahedron_sym2',         'f:cbn vertices:verts3',                        'Scalar' ],
    [ 'triangle_gauss',           'triangle_gauss',           'f:cbn vertices:verts2 order:u32',              'Scalar' ],
    [ 'tetrahedron_gauss',        'tetrahedron_gauss',        'f:cbn vertices:verts3 order:u32',              'Scalar' ],
);

for my $row (@extended) {
    my ( $name, $cname, $spec, $kind ) = @{$row};
    $spec =~ s{\bw:work}{work:work}msx;
    for my $small ( 0, 1 ) {
        my $suffix = $small ? '_f32' : q{};
        my $export = $name . $suffix;
        push @EXPORT_OK, $export;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- API table
        *{$export} = sub {
            return Math::RiceMath::Quad::FFI::invoke_spec( 'rm_quad_' . $cname . $suffix,
                $spec, $kind, $small, @_ );
        };
    }
}
1;
__END__
=encoding utf8

=head1 NAME

Math::RiceMath::Quad - Numerical integration (quadrature) for Perl, on top of a verified Rust core

=head1 VERSION

This document describes version v0.1.2 of Math::RiceMath::Quad.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Quad qw(qags gauss_legendre trapezoid);

    my $square = sub { my ($x) = @_; return $x * $x; };

    my $r = qags( $square, 0, 1, undef, 50 );
    printf "qags: %.12g\n", $r->{value};
    printf "gauss_legendre: %.12g\n", gauss_legendre( $square, 0, 1, 8 );
    printf "trapezoid: %.12g\n", trapezoid( [ 0, 1, 4, 9, 16 ], 1 );

=head1 DESCRIPTION

Math::RiceMath::Quad adds up the area under a curve. This is numerical integration, also called
quadrature. The module gives you adaptive, fixed point, infinite range and sampled data rules. Each
rule has a single precision twin with the suffix C<_f32>.

The module does no sums in Perl. It calls the verified Rust core through the C<ricemath-quad-capi>
C shared library. It uses L<FFI::Platypus> to do this. Prebuilt binaries are at
L<https://github.com/ricemath/ricemath-quad/releases>. You can also set the environment variable
C<RICEMATH_QUAD_LIB> to the absolute path of the shared library.

=head1 INSTALLATION

First install the prebuilt C<ricemath-quad-capi> shared library from
L<https://github.com/ricemath/ricemath-quad/releases>. Or set C<RICEMATH_QUAD_LIB> to the absolute
path of the library.

Then install the module:

    cpanm Math::RiceMath::Quad

The module needs Perl 5.20 or newer and L<FFI::Platypus> 2.00 or newer.

=head1 EXPORTS

The module exports nothing by default. Name each function that you need in the C<use> line. Every
name in C<@Math::RiceMath::Quad::EXPORT_OK> is a public function:

    use Math::RiceMath::Quad qw(qags simpson_f32);

=head1 FUNCTIONS

In the notes below, X is the unit of the coordinate. Y is the unit of the values of C<f>. The result
of an integral has the unit X × Y.

Adaptive rules return an Integral hash reference. Its fields are C<value> (the integral estimate),
C<abserr> (the absolute error estimate), C<evaluations> (the callback count), C<steps> (the step
count) and C<status> (the stop code). C<value> and C<abserr> have units X × Y. The other fields are
integers. A status of 0 means convergence. A nonzero status is not an exception. The hash holds the
best estimate found. Read C<status> before you use C<value>. Read a field as C<< $r->{value} >>.

In each callback function below, C<f> is a code reference. It takes one coordinate in X and returns
one finite value in Y. C<options> is a hash reference or C<undef>. Its keys, limits and defaults are
in L</NUMBER TYPES AND ACCURACY>.

All functions can throw the library errors in L</ERRORS>. Callback functions throw
C<Math::RiceMath::Quad::Error::NonFiniteValue> if C<f> returns NaN or infinity. If C<f> dies, its
exception is rethrown unchanged. Invalid arguments throw
C<Math::RiceMath::Quad::Error::InvalidInput>.

=head2 qag

Adds up the area under a curve between two points, and tells you how sure it is of the answer. Use
it when the curve is smooth and you want to pick the size of the rule yourself.

Call form: C<qag($f, $a, $b, $pair, $options, $work)>. The single precision twin is C<qag_f32>. It
rounds real inputs to C<f32>.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Finite. Reverse order is
allowed and changes the sign.

C<pair>: integer. Unit: none. The rule size: 1, 2, 3, 4, 5 or 6 select GK15, GK21, GK31, GK41, GK51
or GK61. Limits: A bigger rule uses more points in each step.

C<work>: integer. Unit: count. The step capacity of the workspace. Limits: Exactly 50, 200 or 1000.

Returns: An Integral hash reference. Its fields are listed under L</FUNCTIONS>.

Errors: Invalid options or limits throw C<InvalidInput>. Callback errors are listed under
L</FUNCTIONS>.

Example:

    use Math::RiceMath::Quad qw(qag);
    my $r = qag( sub { my ($x) = @_; return $x * $x; }, 0, 1, 2, undef, 50 );
    printf "qag: %.12g\n", $r->{value};

=head2 qag_f32

Single precision: see L</qag> for inputs, limits, return type and errors. Real values use C<f32>.

Call form: C<qag_f32($f, $a, $b, $pair, $options, $work)>.

Example:

    use Math::RiceMath::Quad qw(qag_f32);
    my $r = qag_f32( sub { my ($x) = @_; return $x * $x; }, 0, 1, 2, undef, 50 );
    printf "qag_f32: %.12g\n", $r->{value};

=head2 qags

Adds up the area under a curve between two points, even when the curve jumps or blows up at one end.
Use it when the curve is rough near an end or has a sharp point.

Call form: C<qags($f, $a, $b, $options, $work)>. The single precision twin is C<qags_f32>. It rounds
real inputs to C<f32>.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Finite. Reverse order is
allowed and changes the sign.

C<work>: integer. Unit: count. The step capacity of the workspace. Limits: Exactly 50, 200 or 1000.

Returns: An Integral hash reference. Its fields are listed under L</FUNCTIONS>.

Errors: Invalid options or limits throw C<InvalidInput>. Callback errors are listed under
L</FUNCTIONS>.

Example:

    use Math::RiceMath::Quad qw(qags);
    my $r = qags( sub { my ($x) = @_; return log $x; }, 0, 1, undef, 50 );
    printf "qags: %.12g\n", $r->{value};

=head2 qags_f32

Single precision: see L</qags> for inputs, limits, return type and errors. Real values use C<f32>.

Call form: C<qags_f32($f, $a, $b, $options, $work)>.

Example:

    use Math::RiceMath::Quad qw(qags_f32);
    my $r = qags_f32( sub { my ($x) = @_; return log $x; }, 0, 1, undef, 50 );
    printf "qags_f32: %.12g\n", $r->{value};

=head2 qagp

Adds up the area under a curve when you know the points inside the interval where the curve is
rough. Supply the known break points in C<points>.

Call form: C<qagp($f, $a, $b, $points, $options, $work)>. The single precision twin is C<qagp_f32>.
It rounds real inputs to C<f32>.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Finite. Reverse order is
allowed and changes the sign.

C<points>: array reference. Unit: X. The rough points inside the interval. Limits: Finite, strictly
increasing, strictly inside the interval.

C<work>: integer. Unit: count. The step capacity of the workspace. Limits: Exactly 50, 200 or 1000.

Returns: An Integral hash reference. Its fields are listed under L</FUNCTIONS>.

Errors: Invalid options or limits throw C<InvalidInput>. Callback errors are listed under
L</FUNCTIONS>.

Example:

    use Math::RiceMath::Quad qw(qagp);
    my $r = qagp( sub { my ($x) = @_; return $x * $x; }, 0, 1, [0.5], undef, 50 );
    printf "qagp: %.12g\n", $r->{value};

=head2 qagp_f32

Single precision: see L</qagp> for inputs, limits, return type and errors. Real values use C<f32>.

Call form: C<qagp_f32($f, $a, $b, $points, $options, $work)>.

Example:

    use Math::RiceMath::Quad qw(qagp_f32);
    my $r = qagp_f32( sub { my ($x) = @_; return $x * $x; }, 0, 1, [0.5], undef, 50 );
    printf "qagp_f32: %.12g\n", $r->{value};

=head2 qagi

Adds up the area under a curve that goes on for ever. Use it when one end or both ends are infinite
and the curve falls to zero.

Call form: C<qagi($f, $a, $b, $options, $work)>. The single precision twin is C<qagi_f32>. It rounds
real inputs to C<f32>.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: At least one is infinite
(C<HUGE_VAL> or C<-HUGE_VAL>).

C<work>: integer. Unit: count. The step capacity of the workspace. Limits: Exactly 50, 200 or 1000.

Returns: An Integral hash reference. Its fields are listed under L</FUNCTIONS>.

Errors: Invalid options or limits throw C<InvalidInput>. Callback errors are listed under
L</FUNCTIONS>.

Example:

    use POSIX qw(HUGE_VAL);
    use Math::RiceMath::Quad qw(qagi);
    my $r = qagi( sub { my ($x) = @_; return exp( -$x ); }, 0, HUGE_VAL, undef, 50 );
    printf "qagi: %.12g\n", $r->{value};

=head2 qagi_f32

Single precision: see L</qagi> for inputs, limits, return type and errors. Real values use C<f32>.

Call form: C<qagi_f32($f, $a, $b, $options, $work)>.

Example:

    use POSIX qw(HUGE_VAL);
    use Math::RiceMath::Quad qw(qagi_f32);
    my $r = qagi_f32( sub { my ($x) = @_; return exp( -$x ); }, 0, HUGE_VAL, undef, 50 );
    printf "qagi_f32: %.12g\n", $r->{value};

=head2 cauchy_pv

Finds the Cauchy principal value of the integral of C<f(x) / (x - c)> on C<[a, b]>, where the pole
C<c> is inside the interval. C<f> is the integrand without the factor C<1 / (x - c)>.

Call form: C<cauchy_pv($f, $a, $b, $c, $options, $work)>. The single precision twin is
C<cauchy_pv_f32>. It rounds real inputs to C<f32>.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Finite, C<a E<lt> b>.

C<c>: number. Unit: X. The pole. Limits: Finite, not equal to C<a> or C<b>. A pole outside
C<[a, b]> gives the ordinary integral of C<f(x) / (x - c)>.

C<work>: integer. Unit: count. The step capacity of the workspace. Limits: Exactly 50, 200 or 1000.

Returns: An Integral hash reference. Its fields are listed under L</FUNCTIONS>. The value is in
units of C<f> times units of X.

Errors: Invalid options or limits throw C<InvalidInput>. A value of C<f> that is not finite throws
C<NonFiniteValue>. A Perl exception in the callback comes out of the call unchanged.

Example:

    use Math::RiceMath::Quad qw(cauchy_pv);
    my $r = cauchy_pv( sub { 1 }, 0, 1, 0.25, undef, 50 );
    printf "cauchy_pv: %.12g\n", $r->{value};

=head2 cauchy_pv_f32

Single precision: see L</cauchy_pv> for inputs, limits, return type and errors. Real values use C<f32>.

Call form: C<cauchy_pv_f32($f, $a, $b, $c, $options, $work)>.

Example:

    use Math::RiceMath::Quad qw(cauchy_pv_f32);
    my $r = cauchy_pv_f32( sub { 1 }, 0, 1, 0.25, undef, 50 );
    printf "cauchy_pv_f32: %.4g\n", $r->{value};

=head2 cauchy_pv_infinite

Finds the Cauchy principal value of the integral of C<f(x) / (x - c)> on the whole line.

Call form: C<cauchy_pv_infinite($f, $c, $options, $work)>. The single precision twin is
C<cauchy_pv_infinite_f32>.

C<c>: number. Unit: X. The pole. Limits: Finite.

C<work>: integer. Unit: count. The step capacity of the workspace. Limits: Exactly 50, 200 or 1000.

Returns: An Integral hash reference. Errors: as for L</cauchy_pv>.

Example:

    use Math::RiceMath::Quad qw(cauchy_pv_infinite);
    my $r = cauchy_pv_infinite( sub { my ($x) = @_; return 1 / ( 1 + $x * $x ); }, 0.5, undef, 50 );
    printf "cauchy_pv_infinite: %.12g\n", $r->{value};

=head2 cauchy_pv_infinite_f32

Single precision: see L</cauchy_pv_infinite>. Call form: C<cauchy_pv_infinite_f32($f, $c, $options, $work)>.

Example:

    use Math::RiceMath::Quad qw(cauchy_pv_infinite_f32);
    my $r = cauchy_pv_infinite_f32( sub { my ($x) = @_; return 1 / ( 1 + $x * $x ); }, 0, undef, 50 );
    printf "cauchy_pv_infinite_f32: %.4g\n", abs $r->{value};

=head2 tanh_sinh

Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never
asks C<f> for a value at the ends.

Call form: C<tanh_sinh($f, $a, $b, $options)>. The single precision twin is C<tanh_sinh_f32>. It
rounds real inputs to C<f32>.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Finite. Reverse order is
allowed and changes the sign.

Returns: An Integral hash reference. Its fields are listed under L</FUNCTIONS>.

Errors: Invalid options or limits throw C<InvalidInput>. Callback errors are listed under
L</FUNCTIONS>.

Example:

    use Math::RiceMath::Quad qw(tanh_sinh);
    my $r = tanh_sinh( sub { my ($x) = @_; return log $x; }, 0, 1, undef );
    printf "tanh_sinh: %.12g\n", $r->{value};

=head2 tanh_sinh_f32

Single precision: see L</tanh_sinh> for inputs, limits, return type and errors. Real values use C<f32>.

Call form: C<tanh_sinh_f32($f, $a, $b, $options)>.

Example:

    use Math::RiceMath::Quad qw(tanh_sinh_f32);
    my $r = tanh_sinh_f32( sub { my ($x) = @_; return log $x; }, 0, 1, undef );
    printf "tanh_sinh_f32: %.12g\n", $r->{value};

=head2 exp_sinh

Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the
area from 0 to infinity.

Call form: C<exp_sinh($f, $a, $b, $options)>. The single precision twin is C<exp_sinh_f32>. It
rounds real inputs to C<f32>.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Exactly one is infinite
(C<HUGE_VAL> or C<-HUGE_VAL>).

Returns: An Integral hash reference. Its fields are listed under L</FUNCTIONS>.

Errors: Invalid options or limits throw C<InvalidInput>. Callback errors are listed under
L</FUNCTIONS>.

Example:

    use POSIX qw(HUGE_VAL);
    use Math::RiceMath::Quad qw(exp_sinh);
    my $r = exp_sinh( sub { my ($x) = @_; return 1 / ( 1 + $x * $x ); }, 0, HUGE_VAL, undef );
    printf "exp_sinh: %.12g\n", $r->{value};

=head2 exp_sinh_f32

Single precision: see L</exp_sinh> for inputs, limits, return type and errors. Real values use C<f32>.

Call form: C<exp_sinh_f32($f, $a, $b, $options)>.

Example:

    use POSIX qw(HUGE_VAL);
    use Math::RiceMath::Quad qw(exp_sinh_f32);
    my $r = exp_sinh_f32( sub { my ($x) = @_; return 1 / ( 1 + $x * $x ); }, 0, HUGE_VAL, undef );
    printf "exp_sinh_f32: %.12g\n", $r->{value};

=head2 sinh_sinh

Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all
numbers.

Call form: C<sinh_sinh($f, $options)>. The single precision twin is C<sinh_sinh_f32>. It takes the
same arguments and rounds them to C<f32>.

Returns: An Integral hash reference. Its fields are listed under L</FUNCTIONS>.

Errors: Invalid options or limits throw C<InvalidInput>. Callback errors are listed under
L</FUNCTIONS>.

Example:

    use Math::RiceMath::Quad qw(sinh_sinh);
    my $r = sinh_sinh( sub { my ($x) = @_; return exp( -$x * $x ); }, undef );
    printf "sinh_sinh: %.12g\n", $r->{value};

=head2 sinh_sinh_f32

Single precision: see L</sinh_sinh> for inputs, limits, return type and errors. Real values use C<f32>.

Call form: C<sinh_sinh_f32($f, $options)>.

Example:

    use Math::RiceMath::Quad qw(sinh_sinh_f32);
    my $r = sinh_sinh_f32( sub { my ($x) = @_; return exp( -$x * $x ); }, undef );
    printf "sinh_sinh_f32: %.12g\n", $r->{value};

=head2 romberg

Adds up the area under a smooth curve with a few calls of C<f>. Use it when C<f> has a finite value
at both ends and no sharp points.

Call form: C<romberg($f, $a, $b, $options)>. The single precision twin is C<romberg_f32>. It rounds
real inputs to C<f32>.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Finite. Reverse order is
allowed and changes the sign.

Returns: An Integral hash reference. Its fields are listed under L</FUNCTIONS>.

Errors: Invalid options or limits throw C<InvalidInput>. Callback errors are listed under
L</FUNCTIONS>.

Example:

    use Math::RiceMath::Quad qw(romberg);
    my $r = romberg( sub { my ($x) = @_; return exp $x; }, 0, 1, undef );
    printf "romberg: %.12g\n", $r->{value};

=head2 romberg_f32

Single precision: see L</romberg> for inputs, limits, return type and errors. Real values use C<f32>.

Call form: C<romberg_f32($f, $a, $b, $options)>.

Example:

    use Math::RiceMath::Quad qw(romberg_f32);
    my $r = romberg_f32( sub { my ($x) = @_; return exp $x; }, 0, 1, undef );
    printf "romberg_f32: %.12g\n", $r->{value};

=head2 adaptive_simpson

Adds up the area under a curve and spends more calls of C<f> only where the curve bends. Use it when
the curve is flat in some places and bumpy in others.

Call form: C<adaptive_simpson($f, $a, $b, $options)>. The single precision twin is
C<adaptive_simpson_f32>. It rounds real inputs to C<f32>.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Finite. Reverse order is
allowed and changes the sign.

Returns: An Integral hash reference. Its fields are listed under L</FUNCTIONS>.

Errors: Invalid options or limits throw C<InvalidInput>. Callback errors are listed under
L</FUNCTIONS>.

Example:

    use POSIX qw(M_PI);
    use Math::RiceMath::Quad qw(adaptive_simpson);
    my $r = adaptive_simpson( sub { my ($x) = @_; return sin $x; }, 0, M_PI, undef );
    printf "adaptive_simpson: %.12g\n", $r->{value};

=head2 adaptive_simpson_f32

Single precision: see L</adaptive_simpson> for inputs, limits, return type and errors. Real values use C<f32>.

Call form: C<adaptive_simpson_f32($f, $a, $b, $options)>.

Example:

    use POSIX qw(M_PI);
    use Math::RiceMath::Quad qw(adaptive_simpson_f32);
    my $r = adaptive_simpson_f32( sub { my ($x) = @_; return sin $x; }, 0, M_PI, undef );
    printf "adaptive_simpson_f32: %.12g\n", $r->{value};

=head2 gauss_legendre

Adds up the area under a smooth curve with a fixed number of points. Use it when C<f> is smooth and
you know how many points you want.

Call form: C<gauss_legendre($f, $a, $b, $n)>. The single precision twin is C<gauss_legendre_f32>. It
rounds real inputs to C<f32>.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Finite. Reverse order is
allowed and changes the sign.

C<n>: integer. Unit: count. The number of points of the rule. Limits: One of 1 to 20, 24, 32, 40,
48, 64, 96, 128.

Returns: A number (X × Y). It is an ordinary Perl number.

Errors: Invalid limits or rule sizes throw C<InvalidInput>. Callback errors are listed under
L</FUNCTIONS>.

Example:

    use Math::RiceMath::Quad qw(gauss_legendre);
    my $v = gauss_legendre( sub { my ($x) = @_; return $x**5; }, 0, 1, 3 );
    printf "gauss_legendre: %.12g\n", $v;

=head2 gauss_legendre_f32

Single precision: see L</gauss_legendre> for inputs, limits, return type and errors. Real values use C<f32>.

Call form: C<gauss_legendre_f32($f, $a, $b, $n)>.

Example:

    use Math::RiceMath::Quad qw(gauss_legendre_f32);
    my $v = gauss_legendre_f32( sub { my ($x) = @_; return $x**5; }, 0, 1, 3 );
    printf "gauss_legendre_f32: %.12g\n", $v;

=head2 gauss_kronrod

Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use
it when you want one step and not a loop.

Call form: C<gauss_kronrod($f, $a, $b, $pair)>. The single precision twin is C<gauss_kronrod_f32>.
It rounds real inputs to C<f32>.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Finite. Reverse order is
allowed and changes the sign.

C<pair>: integer. Unit: none. The rule size: 1, 2, 3, 4, 5 or 6 select GK15, GK21, GK31, GK41, GK51
or GK61. Limits: A bigger rule uses more points in each step.

Returns: A hash reference. C<result> (number, X × Y) is the estimate. C<abserr> (number, X × Y) is
the error estimate, not a bound. C<resabs> (number, X × Y) estimates the integral of C<abs(f)>.
C<resasc> (number, X × Y) estimates the integral of the absolute deviation
of C<f> from its mean. C<evaluations> (integer)
counts the calls of C<f>.

Errors: Invalid limits or rule sizes throw C<InvalidInput>. Callback errors are listed under
L</FUNCTIONS>.

Example:

    use Math::RiceMath::Quad qw(gauss_kronrod);
    my $r = gauss_kronrod( sub { my ($x) = @_; return $x * $x; }, 0, 1, 2 );
    printf "gauss_kronrod: %.12g\n", $r->{result};

=head2 gauss_kronrod_f32

Single precision: see L</gauss_kronrod> for inputs, limits, return type and errors. Real values use C<f32>.

Call form: C<gauss_kronrod_f32($f, $a, $b, $pair)>.

Example:

    use Math::RiceMath::Quad qw(gauss_kronrod_f32);
    my $r = gauss_kronrod_f32( sub { my ($x) = @_; return $x * $x; }, 0, 1, 2 );
    printf "gauss_kronrod_f32: %.12g\n", $r->{result};

=head2 trapezoid

Adds up the area under a line of measured values that are the same distance apart. Use it for
readings taken every second, for example.

Call form: C<trapezoid($y, $dx)>. The single precision twin is C<trapezoid_f32>. It takes the same
arguments and rounds them to C<f32>.

C<y>: array reference. Unit: Y. The measured values. Limits: Finite and not empty.

C<dx>: number. Unit: X. The distance between two values. Limits: Finite. It can be negative or 0.

Returns: A number (X × Y). It is an ordinary Perl number.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> when C<y> is empty, a sample
is not finite or C<dx> is not finite. Correct the data.

Example:

    use Math::RiceMath::Quad qw(trapezoid);
    printf "trapezoid: %.12g\n", trapezoid( [ 0, 1, 4, 9, 16 ], 1 );

=head2 trapezoid_f32

Single precision: see L</trapezoid> for inputs, limits, return type and errors. Real values use C<f32>.

Call form: C<trapezoid_f32($y, $dx)>.

Example:

    use Math::RiceMath::Quad qw(trapezoid_f32);
    printf "trapezoid_f32: %.12g\n", trapezoid_f32( [ 0, 1, 4, 9, 16 ], 1 );

=head2 trapezoid_x

Adds up the area under a line of measured values when the distance between values changes. Use it
when each reading has its own time.

Call form: C<trapezoid_x($x, $y)>. The single precision twin is C<trapezoid_x_f32>. It takes the
same arguments and rounds them to C<f32>.

C<x>: array reference. Unit: X. The positions of the values. Limits: Finite. Same length as C<y>.

C<y>: array reference. Unit: Y. The measured values. Limits: Finite and not empty.
Same length as C<x>. Coordinates are used in the supplied order. They need not increase.

Returns: A number (X × Y). It is an ordinary Perl number.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> when an array is empty, the two arrays differ
in length or a value is not finite: correct the data.

Example:

    use Math::RiceMath::Quad qw(trapezoid_x);
    printf "trapezoid_x: %.12g\n", trapezoid_x( [ 0, 1, 3 ], [ 0, 1, 9 ] );

=head2 trapezoid_x_f32

Single precision: see L</trapezoid_x> for inputs, limits, return type and errors. Real values use C<f32>.

Call form: C<trapezoid_x_f32($x, $y)>.

Example:

    use Math::RiceMath::Quad qw(trapezoid_x_f32);
    printf "trapezoid_x_f32: %.12g\n", trapezoid_x_f32( [ 0, 1, 3 ], [ 0, 1, 9 ] );

=head2 simpson

Adds up the area under a line of measured values that are the same distance apart, with a rule that
follows curves better than C<trapezoid>. Use it when the data is smooth.

Call form: C<simpson($y, $dx)>. The single precision twin is C<simpson_f32>. It rounds real inputs
to C<f32>.

C<y>: array reference. Unit: Y. The measured values. Limits: Finite and not empty.

C<dx>: number. Unit: X. The distance between two values. Limits: Finite. It can be negative or 0.

Returns: A number (X × Y). It is an ordinary Perl number.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> when C<y> is empty, a sample
is not finite or C<dx> is not finite. Correct the data.

Example:

    use Math::RiceMath::Quad qw(simpson);
    printf "simpson: %.12g\n", simpson( [ 0, 1, 4, 9, 16 ], 1 );

=head2 simpson_f32

Single precision: see L</simpson> for inputs, limits, return type and errors. Real values use C<f32>.

Call form: C<simpson_f32($y, $dx)>.

Example:

    use Math::RiceMath::Quad qw(simpson_f32);
    printf "simpson_f32: %.12g\n", simpson_f32( [ 0, 1, 4, 9, 16 ], 1 );

=head2 ooura_sin

Adds up the area under f(x) sin(omega x) from 0 to infinity. Use it for a fast wave that fades.

Call form: C<ooura_sin($f, $omega, $options)>. The single precision twin is C<ooura_sin_f32>. The arguments are the same.

Returns: An Integral hash reference. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(ooura_sin);
    my $r = ooura_sin( sub { exp( -$_[0] ) }, 1, undef );

=head2 ooura_sin_f32

Adds up the area under f(x) sin(omega x) from 0 to infinity. Use it for a fast wave that fades. This is the single precision twin of C<ooura_sin>. It rounds real inputs to C<f32>.

Call form: C<ooura_sin_f32($f, $omega, $options)>. The double precision form is C<ooura_sin>. The arguments are the same.

Returns: An Integral hash reference. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(ooura_sin_f32);
    my $r = ooura_sin_f32( sub { exp( -$_[0] ) }, 1, undef );

=head2 ooura_cos

Adds up the area under f(x) cos(omega x) from 0 to infinity. Use it for a fast wave that fades.

Call form: C<ooura_cos($f, $omega, $options)>. The single precision twin is C<ooura_cos_f32>. The arguments are the same.

Returns: An Integral hash reference. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(ooura_cos);
    my $r = ooura_cos( sub { exp( -$_[0] ) }, 1, undef );

=head2 ooura_cos_f32

Adds up the area under f(x) cos(omega x) from 0 to infinity. Use it for a fast wave that fades. This is the single precision twin of C<ooura_cos>. It rounds real inputs to C<f32>.

Call form: C<ooura_cos_f32($f, $omega, $options)>. The double precision form is C<ooura_cos>. The arguments are the same.

Returns: An Integral hash reference. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(ooura_cos_f32);
    my $r = ooura_cos_f32( sub { exp( -$_[0] ) }, 1, undef );

=head2 filon_sin

Adds up the area under f(x) sin(omega x) between two points. Use it for a fast wave on a finite interval.

Call form: C<filon_sin($f, $a, $b, $omega, $options)>. The single precision twin is C<filon_sin_f32>. The arguments are the same.

Returns: An Integral hash reference. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(filon_sin);
    my $r = filon_sin( sub { 1 }, 0, 3.14159265358979, 1, undef );

=head2 filon_sin_f32

Adds up the area under f(x) sin(omega x) between two points. Use it for a fast wave on a finite interval. This is the single precision twin of C<filon_sin>. It rounds real inputs to C<f32>.

Call form: C<filon_sin_f32($f, $a, $b, $omega, $options)>. The double precision form is C<filon_sin>. The arguments are the same.

Returns: An Integral hash reference. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(filon_sin_f32);
    my $r = filon_sin_f32( sub { 1 }, 0, 3.14159265358979, 1, undef );

=head2 filon_cos

Adds up the area under f(x) cos(omega x) between two points. Use it for a fast wave on a finite interval.

Call form: C<filon_cos($f, $a, $b, $omega, $options)>. The single precision twin is C<filon_cos_f32>. The arguments are the same.

Returns: An Integral hash reference. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(filon_cos);
    my $r = filon_cos( sub { 1 }, 0, 1.5707963267949, 1, undef );

=head2 filon_cos_f32

Adds up the area under f(x) cos(omega x) between two points. Use it for a fast wave on a finite interval. This is the single precision twin of C<filon_cos>. It rounds real inputs to C<f32>.

Call form: C<filon_cos_f32($f, $a, $b, $omega, $options)>. The double precision form is C<filon_cos>. The arguments are the same.

Returns: An Integral hash reference. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(filon_cos_f32);
    my $r = filon_cos_f32( sub { 1 }, 0, 1.5707963267949, 1, undef );

=head2 cubature

Adds up the volume under a function over a box of 2 to 8 dimensions. C<f> gets one array reference with the point. C<lower> and C<upper> are array references of the same length. C<limit> is 25, 50 or 100.

Call form: C<cubature($f, $lower, $upper, $limit, $options)>. The single precision twin is C<cubature_f32>. The arguments are the same.

Returns: An Integral hash reference. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(cubature);
    my $r = cubature( sub { $_[0][0] * $_[0][1] }, [ 0, 0 ], [ 1, 1 ], 25, undef );

=head2 cubature_f32

Adds up the volume under a function over a box of 2 to 8 dimensions. C<f> gets one array reference with the point. C<lower> and C<upper> are array references of the same length. C<limit> is 25, 50 or 100. This is the single precision twin of C<cubature>. It rounds real inputs to C<f32>.

Call form: C<cubature_f32($f, $lower, $upper, $limit, $options)>. The double precision form is C<cubature>. The arguments are the same.

Returns: An Integral hash reference. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(cubature_f32);
    my $r = cubature_f32( sub { $_[0][0] * $_[0][1] }, [ 0, 0 ], [ 1, 1 ], 25, undef );

=head2 triangle_sym2

Adds up a function over a triangle with a rule of degree 2. C<corners> is 3 array references of 2 numbers. C<f> gets one array reference with the point.

Call form: C<triangle_sym2($f, $corners)>. The single precision twin is C<triangle_sym2_f32>. The arguments are the same.

Returns: A number. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(triangle_sym2);
    my $r = triangle_sym2( sub { 1 }, [ [ 0, 0 ], [ 1, 0 ], [ 0, 1 ] ] );

=head2 triangle_sym2_f32

Adds up a function over a triangle with a rule of degree 2. C<corners> is 3 array references of 2 numbers. C<f> gets one array reference with the point. This is the single precision twin of C<triangle_sym2>. It rounds real inputs to C<f32>.

Call form: C<triangle_sym2_f32($f, $corners)>. The double precision form is C<triangle_sym2>. The arguments are the same.

Returns: A number. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(triangle_sym2_f32);
    my $r = triangle_sym2_f32( sub { 1 }, [ [ 0, 0 ], [ 1, 0 ], [ 0, 1 ] ] );

=head2 tetrahedron_sym2

Adds up a function over a tetrahedron with a rule of degree 2. C<corners> is 4 array references of 3 numbers.

Call form: C<tetrahedron_sym2($f, $corners)>. The single precision twin is C<tetrahedron_sym2_f32>. The arguments are the same.

Returns: A number. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(tetrahedron_sym2);
    my $r = tetrahedron_sym2( sub { 1 }, [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 1, 0 ], [ 0, 0, 1 ] ] );

=head2 tetrahedron_sym2_f32

Adds up a function over a tetrahedron with a rule of degree 2. C<corners> is 4 array references of 3 numbers. This is the single precision twin of C<tetrahedron_sym2>. It rounds real inputs to C<f32>.

Call form: C<tetrahedron_sym2_f32($f, $corners)>. The double precision form is C<tetrahedron_sym2>. The arguments are the same.

Returns: A number. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(tetrahedron_sym2_f32);
    my $r = tetrahedron_sym2_f32( sub { 1 }, [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 1, 0 ], [ 0, 0, 1 ] ] );

=head2 triangle_gauss

Adds up a function over a triangle with a Gauss rule of the order C<order>.

Call form: C<triangle_gauss($f, $corners, $order)>. The single precision twin is C<triangle_gauss_f32>. The arguments are the same.

Returns: A number. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(triangle_gauss);
    my $r = triangle_gauss( sub { 1 }, [ [ 0, 0 ], [ 1, 0 ], [ 0, 1 ] ], 2 );

=head2 triangle_gauss_f32

Adds up a function over a triangle with a Gauss rule of the order C<order>. This is the single precision twin of C<triangle_gauss>. It rounds real inputs to C<f32>.

Call form: C<triangle_gauss_f32($f, $corners, $order)>. The double precision form is C<triangle_gauss>. The arguments are the same.

Returns: A number. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(triangle_gauss_f32);
    my $r = triangle_gauss_f32( sub { 1 }, [ [ 0, 0 ], [ 1, 0 ], [ 0, 1 ] ], 2 );

=head2 tetrahedron_gauss

Adds up a function over a tetrahedron with a Gauss rule of the order C<order>.

Call form: C<tetrahedron_gauss($f, $corners, $order)>. The single precision twin is C<tetrahedron_gauss_f32>. The arguments are the same.

Returns: A number. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(tetrahedron_gauss);
    my $r = tetrahedron_gauss( sub { 1 }, [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 1, 0 ], [ 0, 0, 1 ] ], 2 );

=head2 tetrahedron_gauss_f32

Adds up a function over a tetrahedron with a Gauss rule of the order C<order>. This is the single precision twin of C<tetrahedron_gauss>. It rounds real inputs to C<f32>.

Call form: C<tetrahedron_gauss_f32($f, $corners, $order)>. The double precision form is C<tetrahedron_gauss>. The arguments are the same.

Returns: A number. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(tetrahedron_gauss_f32);
    my $r = tetrahedron_gauss_f32( sub { 1 }, [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 1, 0 ], [ 0, 0, 1 ] ], 2 );

=head2 simpson_x

Adds up the area under measured values with the Simpson rule when the distance between values changes.

Call form: C<simpson_x($x, $y)>. The single precision twin is C<simpson_x_f32>. The arguments are the same.

Returns: A number (X × Y). An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(simpson_x);
    my $r = simpson_x( [ 0, 1, 2 ], [ 0, 1, 4 ] );

=head2 simpson_x_f32

Adds up the area under measured values with the Simpson rule when the distance between values changes. This is the single precision twin of C<simpson_x>. It rounds real inputs to C<f32>.

Call form: C<simpson_x_f32($x, $y)>. The double precision form is C<simpson_x>. The arguments are the same.

Returns: A number (X × Y). An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(simpson_x_f32);
    my $r = simpson_x_f32( [ 0, 1, 2 ], [ 0, 1, 4 ] );

=head2 weights_trapezoid_x

Gives the trapezoid weight of each position. The sum of weight times value is the integral.

Call form: C<weights_trapezoid_x($x)>. The single precision twin is C<weights_trapezoid_x_f32>. The arguments are the same.

Returns: An array reference of n weights. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(weights_trapezoid_x);
    my $r = weights_trapezoid_x( [ 0, 1, 3 ] );

=head2 weights_trapezoid_x_f32

Gives the trapezoid weight of each position. The sum of weight times value is the integral. This is the single precision twin of C<weights_trapezoid_x>. It rounds real inputs to C<f32>.

Call form: C<weights_trapezoid_x_f32($x)>. The double precision form is C<weights_trapezoid_x>. The arguments are the same.

Returns: An array reference of n weights. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(weights_trapezoid_x_f32);
    my $r = weights_trapezoid_x_f32( [ 0, 1, 3 ] );

=head2 weights_simpson_x

Gives the Simpson weight of each position. The sum of weight times value is the integral.

Call form: C<weights_simpson_x($x)>. The single precision twin is C<weights_simpson_x_f32>. The arguments are the same.

Returns: An array reference of n weights. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(weights_simpson_x);
    my $r = weights_simpson_x( [ 0, 1, 2 ] );

=head2 weights_simpson_x_f32

Gives the Simpson weight of each position. The sum of weight times value is the integral. This is the single precision twin of C<weights_simpson_x>. It rounds real inputs to C<f32>.

Call form: C<weights_simpson_x_f32($x)>. The double precision form is C<weights_simpson_x>. The arguments are the same.

Returns: An array reference of n weights. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(weights_simpson_x_f32);
    my $r = weights_simpson_x_f32( [ 0, 1, 2 ] );

=head2 weights_between

Gives the weight of each position for the area between the limits C<a> and C<b>.

Call form: C<weights_between($x, $a, $b)>. The single precision twin is C<weights_between_f32>. The arguments are the same.

Returns: An array reference of n weights. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(weights_between);
    my $r = weights_between( [ 0, 1, 2, 3 ], 0, 3 );

=head2 weights_between_f32

Gives the weight of each position for the area between the limits C<a> and C<b>. This is the single precision twin of C<weights_between>. It rounds real inputs to C<f32>.

Call form: C<weights_between_f32($x, $a, $b)>. The double precision form is C<weights_between>. The arguments are the same.

Returns: An array reference of n weights. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(weights_between_f32);
    my $r = weights_between_f32( [ 0, 1, 2, 3 ], 0, 3 );

=head2 cumulative_trapezoid_x

Gives the running trapezoid integral at each position.

Call form: C<cumulative_trapezoid_x($x, $y)>. The single precision twin is C<cumulative_trapezoid_x_f32>. The arguments are the same.

Returns: An array reference of n values. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(cumulative_trapezoid_x);
    my $r = cumulative_trapezoid_x( [ 0, 1, 3 ], [ 0, 1, 3 ] );

=head2 cumulative_trapezoid_x_f32

Gives the running trapezoid integral at each position. This is the single precision twin of C<cumulative_trapezoid_x>. It rounds real inputs to C<f32>.

Call form: C<cumulative_trapezoid_x_f32($x, $y)>. The double precision form is C<cumulative_trapezoid_x>. The arguments are the same.

Returns: An array reference of n values. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(cumulative_trapezoid_x_f32);
    my $r = cumulative_trapezoid_x_f32( [ 0, 1, 3 ], [ 0, 1, 3 ] );

=head2 cumulative_simpson_x

Gives the running Simpson integral at each position.

Call form: C<cumulative_simpson_x($x, $y)>. The single precision twin is C<cumulative_simpson_x_f32>. The arguments are the same.

Returns: An array reference of n values. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(cumulative_simpson_x);
    my $r = cumulative_simpson_x( [ 0, 1, 2 ], [ 0, 1, 4 ] );

=head2 cumulative_simpson_x_f32

Gives the running Simpson integral at each position. This is the single precision twin of C<cumulative_simpson_x>. It rounds real inputs to C<f32>.

Call form: C<cumulative_simpson_x_f32($x, $y)>. The double precision form is C<cumulative_simpson_x>. The arguments are the same.

Returns: An array reference of n values. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(cumulative_simpson_x_f32);
    my $r = cumulative_simpson_x_f32( [ 0, 1, 2 ], [ 0, 1, 4 ] );

=head2 cumulative_trapezoid

Gives the running trapezoid integral when the distance C<dx> between values is equal.

Call form: C<cumulative_trapezoid($y, $dx)>. The single precision twin is C<cumulative_trapezoid_f32>. The arguments are the same.

Returns: An array reference of n values. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(cumulative_trapezoid);
    my $r = cumulative_trapezoid( [ 0, 1, 2 ], 1 );

=head2 cumulative_trapezoid_f32

Gives the running trapezoid integral when the distance C<dx> between values is equal. This is the single precision twin of C<cumulative_trapezoid>. It rounds real inputs to C<f32>.

Call form: C<cumulative_trapezoid_f32($y, $dx)>. The double precision form is C<cumulative_trapezoid>. The arguments are the same.

Returns: An array reference of n values. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(cumulative_trapezoid_f32);
    my $r = cumulative_trapezoid_f32( [ 0, 1, 2 ], 1 );

=head2 trapezoid_x_u

Adds up measured values with the trapezoid rule and gives the uncertainty of the result. C<u_y> holds the uncertainty of each value.

Call form: C<trapezoid_x_u($x, $y, $u_y)>. The single precision twin is C<trapezoid_x_u_f32>. The arguments are the same.

Returns: A hash reference with C<value> and C<uncertainty>. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(trapezoid_x_u);
    my $r = trapezoid_x_u( [ 0, 1, 3 ], [ 0, 1, 3 ], [ 0.1, 0.1, 0.1 ] );

=head2 trapezoid_x_u_f32

Adds up measured values with the trapezoid rule and gives the uncertainty of the result. C<u_y> holds the uncertainty of each value. This is the single precision twin of C<trapezoid_x_u>. It rounds real inputs to C<f32>.

Call form: C<trapezoid_x_u_f32($x, $y, $u_y)>. The double precision form is C<trapezoid_x_u>. The arguments are the same.

Returns: A hash reference with C<value> and C<uncertainty>. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(trapezoid_x_u_f32);
    my $r = trapezoid_x_u_f32( [ 0, 1, 3 ], [ 0, 1, 3 ], [ 0.1, 0.1, 0.1 ] );

=head2 simpson_x_u

Adds up measured values with the Simpson rule and gives the uncertainty of the result.

Call form: C<simpson_x_u($x, $y, $u_y)>. The single precision twin is C<simpson_x_u_f32>. The arguments are the same.

Returns: A hash reference with C<value> and C<uncertainty>. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(simpson_x_u);
    my $r = simpson_x_u( [ 0, 1, 2 ], [ 0, 1, 4 ], [ 0.1, 0.1, 0.1 ] );

=head2 simpson_x_u_f32

Adds up measured values with the Simpson rule and gives the uncertainty of the result. This is the single precision twin of C<simpson_x_u>. It rounds real inputs to C<f32>.

Call form: C<simpson_x_u_f32($x, $y, $u_y)>. The double precision form is C<simpson_x_u>. The arguments are the same.

Returns: A hash reference with C<value> and C<uncertainty>. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(simpson_x_u_f32);
    my $r = simpson_x_u_f32( [ 0, 1, 2 ], [ 0, 1, 4 ], [ 0.1, 0.1, 0.1 ] );

=head2 trapezoid_xy_u

Adds up measured values with the trapezoid rule when the positions and the values both have an uncertainty.

Call form: C<trapezoid_xy_u($x, $u_x, $y, $u_y)>. The single precision twin is C<trapezoid_xy_u_f32>. The arguments are the same.

Returns: A hash reference with C<value> and C<uncertainty>. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(trapezoid_xy_u);
    my $r = trapezoid_xy_u( [ 0, 1, 3 ], [ 0.01, 0.01, 0.01 ], [ 0, 1, 3 ], [ 0.1, 0.1, 0.1 ] );

=head2 trapezoid_xy_u_f32

Adds up measured values with the trapezoid rule when the positions and the values both have an uncertainty. This is the single precision twin of C<trapezoid_xy_u>. It rounds real inputs to C<f32>.

Call form: C<trapezoid_xy_u_f32($x, $u_x, $y, $u_y)>. The double precision form is C<trapezoid_xy_u>. The arguments are the same.

Returns: A hash reference with C<value> and C<uncertainty>. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(trapezoid_xy_u_f32);
    my $r = trapezoid_xy_u_f32( [ 0, 1, 3 ], [ 0.01, 0.01, 0.01 ], [ 0, 1, 3 ], [ 0.1, 0.1, 0.1 ] );

=head2 integral_u_cov

Adds up weight times value, with the covariance matrix C<cov> (n by n, an array of array references) of the values.

Call form: C<integral_u_cov($weights, $y, $cov)>. The single precision twin is C<integral_u_cov_f32>. The arguments are the same.

Returns: A hash reference with C<value> and C<uncertainty>. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(integral_u_cov);
    my $r = integral_u_cov( [ 1, 1 ], [ 1, 2 ], [ [ 1, 0 ], [ 0, 1 ] ] );

=head2 integral_u_cov_f32

Adds up weight times value, with the covariance matrix C<cov> (n by n, an array of array references) of the values. This is the single precision twin of C<integral_u_cov>. It rounds real inputs to C<f32>.

Call form: C<integral_u_cov_f32($weights, $y, $cov)>. The double precision form is C<integral_u_cov>. The arguments are the same.

Returns: A hash reference with C<value> and C<uncertainty>. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(integral_u_cov_f32);
    my $r = integral_u_cov_f32( [ 1, 1 ], [ 1, 2 ], [ [ 1, 0 ], [ 0, 1 ] ] );

=head2 integral_u_with_common

Adds up weight times value, with an uncertainty for each value and one common uncertainty C<u_common>.

Call form: C<integral_u_with_common($weights, $y, $u_y, $u_common)>. The single precision twin is C<integral_u_with_common_f32>. The arguments are the same.

Returns: A hash reference with C<value> and C<uncertainty>. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(integral_u_with_common);
    my $r = integral_u_with_common( [ 1, 1 ], [ 1, 2 ], [ 0, 0 ], 0.5 );

=head2 integral_u_with_common_f32

Adds up weight times value, with an uncertainty for each value and one common uncertainty C<u_common>. This is the single precision twin of C<integral_u_with_common>. It rounds real inputs to C<f32>.

Call form: C<integral_u_with_common_f32($weights, $y, $u_y, $u_common)>. The double precision form is C<integral_u_with_common>. The arguments are the same.

Returns: A hash reference with C<value> and C<uncertainty>. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(integral_u_with_common_f32);
    my $r = integral_u_with_common_f32( [ 1, 1 ], [ 1, 2 ], [ 0, 0 ], 0.5 );

=head2 peak_area_with_baseline

Gives the area of a peak above a baseline, with its uncertainty. The peak is from index C<i_start> to C<i_end>. The baseline uses C<n_base> values at each side. Indexes start at 0.

Call form: C<peak_area_with_baseline($x, $y, $u_y, $i_start, $i_end, $n_base)>. The single precision twin is C<peak_area_with_baseline_f32>. The arguments are the same.

Returns: A hash reference with C<value> and C<uncertainty>. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(peak_area_with_baseline);
    my $r = peak_area_with_baseline( [ 0 .. 4 ], [ 1, 1, 5, 1, 1 ], [ (0.1) x 5 ], 1, 3, 1 );

=head2 peak_area_with_baseline_f32

Gives the area of a peak above a baseline, with its uncertainty. The peak is from index C<i_start> to C<i_end>. The baseline uses C<n_base> values at each side. Indexes start at 0. This is the single precision twin of C<peak_area_with_baseline>. It rounds real inputs to C<f32>.

Call form: C<peak_area_with_baseline_f32($x, $y, $u_y, $i_start, $i_end, $n_base)>. The double precision form is C<peak_area_with_baseline>. The arguments are the same.

Returns: A hash reference with C<value> and C<uncertainty>. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(peak_area_with_baseline_f32);
    my $r = peak_area_with_baseline_f32( [ 0 .. 4 ], [ 1, 1, 5, 1, 1 ], [ (0.1) x 5 ], 1, 3, 1 );

=head2 epsilon_limit

Finds the limit of a sequence of partial sums with the Wynn epsilon method.

Call form: C<epsilon_limit($terms)>. The single precision twin is C<epsilon_limit_f32>. The arguments are the same.

Returns: A hash reference with C<value> and C<abserr>. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(epsilon_limit);
    my $r = epsilon_limit( [ 1, 1.5, 1.75, 1.875, 1.9375 ] );

=head2 epsilon_limit_f32

Finds the limit of a sequence of partial sums with the Wynn epsilon method. This is the single precision twin of C<epsilon_limit>. It rounds real inputs to C<f32>.

Call form: C<epsilon_limit_f32($terms)>. The double precision form is C<epsilon_limit>. The arguments are the same.

Returns: A hash reference with C<value> and C<abserr>. An invalid input (for example arrays of different length) throws C<Math::RiceMath::Quad::Error::InvalidInput>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> for an invalid input. Callback functions rethrow an exception of C<f>.

Example:

    use Math::RiceMath::Quad qw(epsilon_limit_f32);
    my $r = epsilon_limit_f32( [ 1, 1.5, 1.75, 1.875, 1.9375 ] );

=head1 ERRORS

A bad argument throws an object. Its class is under C<Math::RiceMath::Quad::Error>. Catch it with
C<eval>. Save C<$@> at once. Test it with C<ref> and C<isa>:

    my $ok = eval { qags( $f, 0, 1, undef, 51 ); 1 };
    if ( !$ok ) {
        my $error = $@;
        die $error if !ref $error || !$error->isa('Math::RiceMath::Quad::Error');
        printf "%s: %s\n", $error->kind_name, $error->reason;
    }

All classes are subclasses of C<Math::RiceMath::Quad::Error>. All computing functions can throw a
library error on their first call.

=over 4

=item C<Math::RiceMath::Quad::Error::InvalidInput>

An argument or option is not valid. Correct it.

=item C<Math::RiceMath::Quad::Error::NonFiniteValue>

The callback C<f> returned NaN or infinity. Make C<f> finite.

=item C<Math::RiceMath::Quad::Error::NullPointer>

The C library got a null pointer.

=item C<Math::RiceMath::Quad::Error::Panic>

The Rust core reported a panic.

=item C<Math::RiceMath::Quad::Error::UnknownError>

The C library returned a code that has no known kind.

=item C<Math::RiceMath::Quad::Error::LibraryNotFound>

The shared library is not at the path that the loader tried. The error names the library search and
the releases page. Install the library, or set C<RICEMATH_QUAD_LIB>. Only C<reason> is set for this
error. The other accessors return C<undef>.

=back

Every error object has these fields and methods: C<status> (the full C return code), C<kind> (the C
error kind number), C<kind_name> (its text name), C<position>, C<field> (the argument or option
name) and C<reason> (the error text). Call each accessor as a method, for example
C<$error-E<gt>reason>. The value C<position> is the zero-based index of the argument in the C
signature. It is not a Perl argument index. The fields C<expected>, C<found>, C<index>,
C<expected_value> and C<found_value> are C<undef> when the library gives no such detail. If you
print the object, you get C<reason>, or C<kind_name> when there is no reason.

If your callback C<f> dies, the module waits until the C code returns. Then it throws your exception
again, unchanged.

Integral C<status>: 0 = converged; 1 = subdivision limit (increase C<work>);
2 = roundoff; 3 = bad integrand; 4 = no convergence; 5 = probable divergence;
6 = evaluation limit; 7 = unknown.

=head1 NUMBER TYPES AND ACCURACY

You pass ordinary Perl numbers. You get ordinary Perl numbers. An infinite limit is
C<POSIX::HUGE_VAL> or its negative. Samples and points are array references. Integer parameters such
as C<n>, C<pair>, C<work> and C<max_evaluations> go through C<uint32> in the C interface. Use
integers in the documented ranges. Real inputs go through C<double>, or C<float> for an C<_f32>
function. Numeric strings use the same conversion as numbers. The interface does not supply exact
decimal arithmetic or arbitrary precision.

A function with the suffix C<_f32> rounds the inputs, the options, the samples and the values that
C<f> returns to C<f32>. It does the sums in C<f32>. Your own code in C<f> still uses Perl numbers.

The argument C<options> is a hash reference with C<epsabs> (absolute tolerance, X × Y), C<epsrel>
(relative tolerance, no unit) and C<max_evaluations> (count). A missing key, C<undef> or C<{}> gives
the default. Tolerances must be finite and nonnegative.
If C<epsabs = 0>, C<epsrel> must be at least C<max(50 * EPSILON, 0.5e-28)>.
C<EPSILON> is the machine epsilon of C<f64>, or C<f32> for an C<_f32> function.
An option below this floor throws C<Math::RiceMath::Quad::Error::InvalidInput>.
C<max_evaluations> must be at least 1. The defaults are C<epsabs = epsrel = 1.49e-8> for C<f64>, or C<3.45e-4> for C<f32>, and
C<max_evaluations = 100000>. The stop test is C<abserr E<lt>= max(epsabs, epsrel * abs(value))>. The
absolute error is an estimate. It is not a guaranteed bound.

The argument C<work> is the number of steps that the routine may store: 50, 200 or 1000. It is not
the budget of evaluations.

The tests compare each function in both precisions with the results of the Rust library. They check
the result bits, the status codes and the error detail. The Perl module gives the same numbers as
the C library. The C library gives the same numbers as the Rust crate, bit for bit. See the Perl
guide for the largest errors that the tests allow.

=head1 SEE ALSO

L<Math::RiceMath::Quad::Error>, L<Math::RiceMath::Quad::FFI>, L<Math::RiceMath>,
L<https://github.com/ricemath/ricemath-quad/blob/HEAD/docs/perl.md>, L<https://ricemath.com/>.

=head1 SUPPORT

Report bugs and ask questions at L<https://github.com/ricemath/ricemath-quad/issues>. Read this
documentation at L<https://metacpan.org/pod/Math::RiceMath::Quad>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. All rights reserved.

This software is licensed under MIT OR Apache-2.0.

See L<https://justanyone.com>.

=cut
