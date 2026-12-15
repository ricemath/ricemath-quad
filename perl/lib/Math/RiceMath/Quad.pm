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
=encoding utf8

=head1 NAME

Math::RiceMath::Quad - Numerical integration (quadrature) for Perl, on top of a verified
Rust core

=head1 VERSION

This document describes version v0.1.1 of Math::RiceMath::Quad.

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

Math::RiceMath::Quad adds up the area under a curve. This is numerical integration, also
called quadrature. The module gives you adaptive, fixed point, infinite range and sampled
data rules. Each rule has a single precision twin with the suffix C<_f32>.

The module does no sums in Perl. It calls the verified Rust core through the C<ricemath-
quad-capi> C shared library. It uses L<FFI::Platypus> to do this. Prebuilt binaries are at
L<https://github.com/ricemath/ricemath-quad/releases>. You can also set the environment
variable C<RICEMATH_QUAD_LIB> to the absolute path of the shared library.

=head1 INSTALLATION

First install the prebuilt C<ricemath-quad-capi> shared library from
L<https://github.com/ricemath/ricemath-quad/releases>. Or set C<RICEMATH_QUAD_LIB> to the
absolute path of the library.

Then install the module:

    cpanm Math::RiceMath::Quad

The module needs Perl 5.20 or newer and L<FFI::Platypus> 2.00 or newer.

=head1 EXPORTS

The module exports nothing by default. Name each function that you need in the C<use>
line. Every name in C<@Math::RiceMath::Quad::EXPORT_OK> is a public function:

    use Math::RiceMath::Quad qw(qags simpson_f32);

=head1 FUNCTIONS

In the notes below, X is the unit of the coordinate. Y is the unit of the values of C<f>.
The result of an integral has the unit X × Y.

Integral rules return a hash reference. The field C<status> says why the rule stopped. A
C<status> of 0 means success. A nonzero C<status> is not an exception. Read C<status>
before you use C<value>.

=head2 qag

Adds up the area under a curve between two points, and tells you how sure it is of the
answer. Use it when the curve is smooth and you want to pick the size of the rule
yourself.

Call form: C<qag($f, $a, $b, $pair, $options, $work)>. The single precision twin is
C<qag_f32>. It takes the same arguments and rounds them to C<f32>.

Inputs:

C<f>: code reference. Unit: in X, out Y. The function to add up. It takes one number and
returns one number. Limits: Must return finite numbers.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Finite. Reverse
order is allowed and changes the sign.

C<pair>: integer. Unit: none. The rule size: 1, 2, 3, 4, 5 or 6 select GK15, GK21, GK31,
GK41, GK51 or GK61. Limits: A bigger rule uses more points in each step.

C<options>: hash reference or C<undef>. Unit: X × Y, none, count. Keys C<epsabs>,
C<epsrel> and C<max_evaluations>. A missing key, C<undef> or C<{}> gives the default.
Limits: Tolerances finite and at least 0. C<max_evaluations> at least 1.

C<work>: integer. Unit: count. The step capacity of the workspace. Limits: Exactly 50, 200
or 1000.

Returns: A hash reference. C<value> (number, X × Y) is the estimate. C<abserr> (number, X
× Y) is the error estimate, not a bound. C<evaluations> (integer) counts the calls of
C<f>. C<steps> (integer) counts the steps. C<status> (integer) says why it stopped: 0
means success. Read a field as C<< $r->{value} >>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> when an option or a limit is not
valid: correct that argument. C<Math::RiceMath::Quad::Error::NonFiniteValue> when C<f>
returns NaN or infinity: make C<f> finite on the interval. If C<f> dies, the module
rethrows your exception unchanged. A nonzero C<status> comes with no exception: read
C<status> before you use C<value>.

Example:

    use Math::RiceMath::Quad qw(qag);
    my $r = qag( sub { my ($x) = @_; return $x * $x; }, 0, 1, 2, undef, 50 );
    printf "qag: %.12g\n", $r->{value};

Output:

    qag: 0.333333333333

Method: It splits the interval in two where the error is largest, and repeats until the
error is small enough (QUADPACK C<dqag>).

=head2 qag_f32

This is the single precision twin of C<qag>. It takes the same arguments and rounds them
to C<f32>.

Call form: C<qag_f32($f, $a, $b, $pair, $options, $work)>.

Inputs, domains, limits, return fields and errors are as in L</qag>. The result uses
single precision. See L</NUMBER TYPES AND ACCURACY> for rounding and default tolerances.

Example:

    use Math::RiceMath::Quad qw(qag_f32);
    my $r = qag_f32( sub { my ($x) = @_; return $x * $x; }, 0, 1, 2, undef, 50 );
    printf "qag_f32: %.12g\n", $r->{value};

=head2 qags

Adds up the area under a curve between two points, even when the curve jumps or blows up
at one end. Use it when the curve is rough near an end or has a sharp point.

Call form: C<qags($f, $a, $b, $options, $work)>. The single precision twin is C<qags_f32>.
It takes the same arguments and rounds them to C<f32>.

Inputs:

C<f>: code reference. Unit: in X, out Y. The function to add up. It takes one number and
returns one number. Limits: Must return finite numbers.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Finite. Reverse
order is allowed and changes the sign.

C<options>: hash reference or C<undef>. Unit: X × Y, none, count. Keys C<epsabs>,
C<epsrel> and C<max_evaluations>. A missing key, C<undef> or C<{}> gives the default.
Limits: Tolerances finite and at least 0. C<max_evaluations> at least 1.

C<work>: integer. Unit: count. The step capacity of the workspace. Limits: Exactly 50, 200
or 1000.

Returns: A hash reference. C<value> (number, X × Y) is the estimate. C<abserr> (number, X
× Y) is the error estimate, not a bound. C<evaluations> (integer) counts the calls of
C<f>. C<steps> (integer) counts the steps. C<status> (integer) says why it stopped: 0
means success. Read a field as C<< $r->{value} >>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> when an option or a limit is not
valid: correct that argument. C<Math::RiceMath::Quad::Error::NonFiniteValue> when C<f>
returns NaN or infinity: make C<f> finite on the interval. If C<f> dies, the module
rethrows your exception unchanged. A nonzero C<status> comes with no exception: read
C<status> before you use C<value>.

Example:

    use Math::RiceMath::Quad qw(qags);
    my $r = qags( sub { my ($x) = @_; return log $x; }, 0, 1, undef, 50 );
    printf "qags: %.12g\n", $r->{value};

Output:

    qags: -1

Method: It splits the interval and uses Wynn epsilon extrapolation to guess the limit of
the sums (QUADPACK C<dqags>).

=head2 qags_f32

This is the single precision twin of C<qags>. It takes the same arguments and rounds them
to C<f32>.

Call form: C<qags_f32($f, $a, $b, $options, $work)>.

Inputs, domains, limits, return fields and errors are as in L</qags>. The result uses
single precision. See L</NUMBER TYPES AND ACCURACY> for rounding and default tolerances.

Example:

    use Math::RiceMath::Quad qw(qags_f32);
    my $r = qags_f32( sub { my ($x) = @_; return log $x; }, 0, 1, undef, 50 );
    printf "qags_f32: %.12g\n", $r->{value};

=head2 qagp

Adds up the area under a curve when you know the points inside the interval where the
curve is rough. Supply the known break points in C<points>.

Call form: C<qagp($f, $a, $b, $points, $options, $work)>. The single precision twin is
C<qagp_f32>. It takes the same arguments and rounds them to C<f32>.

Inputs:

C<f>: code reference. Unit: in X, out Y. The function to add up. It takes one number and
returns one number. Limits: Must return finite numbers.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Finite. Reverse
order is allowed and changes the sign.

C<points>: array reference. Unit: X. The rough points inside the interval. Limits: Finite,
strictly increasing, strictly inside the interval.

C<options>: hash reference or C<undef>. Unit: X × Y, none, count. Keys C<epsabs>,
C<epsrel> and C<max_evaluations>. A missing key, C<undef> or C<{}> gives the default.
Limits: Tolerances finite and at least 0. C<max_evaluations> at least 1.

C<work>: integer. Unit: count. The step capacity of the workspace. Limits: Exactly 50, 200
or 1000.

Returns: A hash reference. C<value> (number, X × Y) is the estimate. C<abserr> (number, X
× Y) is the error estimate, not a bound. C<evaluations> (integer) counts the calls of
C<f>. C<steps> (integer) counts the steps. C<status> (integer) says why it stopped: 0
means success. Read a field as C<< $r->{value} >>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> when an option or a limit is not
valid: correct that argument. C<Math::RiceMath::Quad::Error::NonFiniteValue> when C<f>
returns NaN or infinity: make C<f> finite on the interval. If C<f> dies, the module
rethrows your exception unchanged. A nonzero C<status> comes with no exception: read
C<status> before you use C<value>. C<InvalidInput> also covers a point that is outside the
interval or out of order.

Example:

    use Math::RiceMath::Quad qw(qagp);
    my $r = qagp( sub { my ($x) = @_; return $x * $x; }, 0, 1, [0.5], undef, 50 );
    printf "qagp: %.12g\n", $r->{value};

Output:

    qagp: 0.333333333333

Method: It starts with one piece for each gap between the points, then splits and
extrapolates as C<qags> does (QUADPACK C<dqagp>).

=head2 qagp_f32

This is the single precision twin of C<qagp>. It takes the same arguments and rounds them
to C<f32>.

Call form: C<qagp_f32($f, $a, $b, $points, $options, $work)>.

Inputs, domains, limits, return fields and errors are as in L</qagp>. The result uses
single precision. See L</NUMBER TYPES AND ACCURACY> for rounding and default tolerances.

Example:

    use Math::RiceMath::Quad qw(qagp_f32);
    my $r = qagp_f32( sub { my ($x) = @_; return $x * $x; }, 0, 1, [0.5], undef, 50 );
    printf "qagp_f32: %.12g\n", $r->{value};

=head2 qagi

Adds up the area under a curve that goes on for ever. Use it when one end or both ends are
infinite and the curve falls to zero.

Call form: C<qagi($f, $a, $b, $options, $work)>. The single precision twin is C<qagi_f32>.
It takes the same arguments and rounds them to C<f32>.

Inputs:

C<f>: code reference. Unit: in X, out Y. The function to add up. It takes one number and
returns one number. Limits: Must return finite numbers.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: At least one is
infinite (C<HUGE_VAL> or C<-HUGE_VAL>).

C<options>: hash reference or C<undef>. Unit: X × Y, none, count. Keys C<epsabs>,
C<epsrel> and C<max_evaluations>. A missing key, C<undef> or C<{}> gives the default.
Limits: Tolerances finite and at least 0. C<max_evaluations> at least 1.

C<work>: integer. Unit: count. The step capacity of the workspace. Limits: Exactly 50, 200
or 1000.

Returns: A hash reference. C<value> (number, X × Y) is the estimate. C<abserr> (number, X
× Y) is the error estimate, not a bound. C<evaluations> (integer) counts the calls of
C<f>. C<steps> (integer) counts the steps. C<status> (integer) says why it stopped: 0
means success. Read a field as C<< $r->{value} >>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> when an option or a limit is not
valid: correct that argument. C<Math::RiceMath::Quad::Error::NonFiniteValue> when C<f>
returns NaN or infinity: make C<f> finite on the interval. If C<f> dies, the module
rethrows your exception unchanged. A nonzero C<status> comes with no exception: read
C<status> before you use C<value>.

Example:

    use POSIX qw(HUGE_VAL);
    use Math::RiceMath::Quad qw(qagi);
    my $r = qagi( sub { my ($x) = @_; return exp( -$x ); }, 0, HUGE_VAL, undef, 50 );
    printf "qagi: %.12g\n", $r->{value};

Output:

    qagi: 1

Method: It maps the infinite range to a finite one, then works as C<qags> does (QUADPACK
C<dqagi>).

=head2 qagi_f32

This is the single precision twin of C<qagi>. It takes the same arguments and rounds them
to C<f32>.

Call form: C<qagi_f32($f, $a, $b, $options, $work)>.

Inputs, domains, limits, return fields and errors are as in L</qagi>. The result uses
single precision. See L</NUMBER TYPES AND ACCURACY> for rounding and default tolerances.

Example:

    use POSIX qw(HUGE_VAL);
    use Math::RiceMath::Quad qw(qagi_f32);
    my $r = qagi_f32( sub { my ($x) = @_; return exp( -$x ); }, 0, HUGE_VAL, undef, 50 );
    printf "qagi_f32: %.12g\n", $r->{value};

=head2 tanh_sinh

Adds up the area under a curve when the curve is smooth inside but may blow up at an end.
It never asks C<f> for a value at the ends.

Call form: C<tanh_sinh($f, $a, $b, $options)>. The single precision twin is
C<tanh_sinh_f32>. It takes the same arguments and rounds them to C<f32>.

Inputs:

C<f>: code reference. Unit: in X, out Y. The function to add up. It takes one number and
returns one number. Limits: Must return finite numbers.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Finite. Reverse
order is allowed and changes the sign.

C<options>: hash reference or C<undef>. Unit: X × Y, none, count. Keys C<epsabs>,
C<epsrel> and C<max_evaluations>. A missing key, C<undef> or C<{}> gives the default.
Limits: Tolerances finite and at least 0. C<max_evaluations> at least 1.

Returns: A hash reference. C<value> (number, X × Y) is the estimate. C<abserr> (number, X
× Y) is the error estimate, not a bound. C<evaluations> (integer) counts the calls of
C<f>. C<steps> (integer) counts the steps. C<status> (integer) says why it stopped: 0
means success. Read a field as C<< $r->{value} >>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> when an option or a limit is not
valid: correct that argument. C<Math::RiceMath::Quad::Error::NonFiniteValue> when C<f>
returns NaN or infinity: make C<f> finite on the interval. If C<f> dies, the module
rethrows your exception unchanged. A nonzero C<status> comes with no exception: read
C<status> before you use C<value>.

Example:

    use Math::RiceMath::Quad qw(tanh_sinh);
    my $r = tanh_sinh( sub { my ($x) = @_; return log $x; }, 0, 1, undef );
    printf "tanh_sinh: %.12g\n", $r->{value};

Output:

    tanh_sinh: -1

Method: It changes the variable with a double exponential map so that the ends have very
little weight, then uses a trapezoid sum.

=head2 tanh_sinh_f32

This is the single precision twin of C<tanh_sinh>. It takes the same arguments and rounds
them to C<f32>.

Call form: C<tanh_sinh_f32($f, $a, $b, $options)>.

Inputs, domains, limits, return fields and errors are as in L</tanh_sinh>. The result uses
single precision. See L</NUMBER TYPES AND ACCURACY> for rounding and default tolerances.

Example:

    use Math::RiceMath::Quad qw(tanh_sinh_f32);
    my $r = tanh_sinh_f32( sub { my ($x) = @_; return log $x; }, 0, 1, undef );
    printf "tanh_sinh_f32: %.12g\n", $r->{value};

=head2 exp_sinh

Adds up the area under a curve that goes on for ever on one side only. Use it for a tail
such as the area from 0 to infinity.

Call form: C<exp_sinh($f, $a, $b, $options)>. The single precision twin is
C<exp_sinh_f32>. It takes the same arguments and rounds them to C<f32>.

Inputs:

C<f>: code reference. Unit: in X, out Y. The function to add up. It takes one number and
returns one number. Limits: Must return finite numbers.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Exactly one is
infinite (C<HUGE_VAL> or C<-HUGE_VAL>).

C<options>: hash reference or C<undef>. Unit: X × Y, none, count. Keys C<epsabs>,
C<epsrel> and C<max_evaluations>. A missing key, C<undef> or C<{}> gives the default.
Limits: Tolerances finite and at least 0. C<max_evaluations> at least 1.

Returns: A hash reference. C<value> (number, X × Y) is the estimate. C<abserr> (number, X
× Y) is the error estimate, not a bound. C<evaluations> (integer) counts the calls of
C<f>. C<steps> (integer) counts the steps. C<status> (integer) says why it stopped: 0
means success. Read a field as C<< $r->{value} >>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> when an option or a limit is not
valid: correct that argument. C<Math::RiceMath::Quad::Error::NonFiniteValue> when C<f>
returns NaN or infinity: make C<f> finite on the interval. If C<f> dies, the module
rethrows your exception unchanged. A nonzero C<status> comes with no exception: read
C<status> before you use C<value>.

Example:

    use POSIX qw(HUGE_VAL);
    use Math::RiceMath::Quad qw(exp_sinh);
    my $r = exp_sinh( sub { my ($x) = @_; return 1 / ( 1 + $x * $x ); }, 0, HUGE_VAL, undef );
    printf "exp_sinh: %.12g\n", $r->{value};

Output:

    exp_sinh: 1.57079632679

Method: It changes the variable with a double exponential map and uses a trapezoid sum.

=head2 exp_sinh_f32

This is the single precision twin of C<exp_sinh>. It takes the same arguments and rounds
them to C<f32>.

Call form: C<exp_sinh_f32($f, $a, $b, $options)>.

Inputs, domains, limits, return fields and errors are as in L</exp_sinh>. The result uses
single precision. See L</NUMBER TYPES AND ACCURACY> for rounding and default tolerances.

Example:

    use POSIX qw(HUGE_VAL);
    use Math::RiceMath::Quad qw(exp_sinh_f32);
    my $r = exp_sinh_f32( sub { my ($x) = @_; return 1 / ( 1 + $x * $x ); }, 0, HUGE_VAL, undef );
    printf "exp_sinh_f32: %.12g\n", $r->{value};

=head2 sinh_sinh

Adds up the area under a curve that goes on for ever on both sides. Use it for a bell
curve over all numbers.

Call form: C<sinh_sinh($f, $options)>. The single precision twin is C<sinh_sinh_f32>. It
takes the same arguments and rounds them to C<f32>.

Inputs:

C<f>: code reference. Unit: in X, out Y. The function to add up. It takes one number and
returns one number. Limits: Must return finite numbers.

C<options>: hash reference or C<undef>. Unit: X × Y, none, count. Keys C<epsabs>,
C<epsrel> and C<max_evaluations>. A missing key, C<undef> or C<{}> gives the default.
Limits: Tolerances finite and at least 0. C<max_evaluations> at least 1.

Returns: A hash reference. C<value> (number, X × Y) is the estimate. C<abserr> (number, X
× Y) is the error estimate, not a bound. C<evaluations> (integer) counts the calls of
C<f>. C<steps> (integer) counts the steps. C<status> (integer) says why it stopped: 0
means success. Read a field as C<< $r->{value} >>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> when an option or a limit is not
valid: correct that argument. C<Math::RiceMath::Quad::Error::NonFiniteValue> when C<f>
returns NaN or infinity: make C<f> finite on the interval. If C<f> dies, the module
rethrows your exception unchanged. A nonzero C<status> comes with no exception: read
C<status> before you use C<value>.

Example:

    use Math::RiceMath::Quad qw(sinh_sinh);
    my $r = sinh_sinh( sub { my ($x) = @_; return exp( -$x * $x ); }, undef );
    printf "sinh_sinh: %.12g\n", $r->{value};

Output:

    sinh_sinh: 1.77245385091

Method: It changes the variable with a double exponential map and uses a trapezoid sum.

=head2 sinh_sinh_f32

This is the single precision twin of C<sinh_sinh>. It takes the same arguments and rounds
them to C<f32>.

Call form: C<sinh_sinh_f32($f, $options)>.

Inputs, domains, limits, return fields and errors are as in L</sinh_sinh>. The result uses
single precision. See L</NUMBER TYPES AND ACCURACY> for rounding and default tolerances.

Example:

    use Math::RiceMath::Quad qw(sinh_sinh_f32);
    my $r = sinh_sinh_f32( sub { my ($x) = @_; return exp( -$x * $x ); }, undef );
    printf "sinh_sinh_f32: %.12g\n", $r->{value};

=head2 romberg

Adds up the area under a smooth curve with a few calls of C<f>. Use it when C<f> has a
finite value at both ends and no sharp points.

Call form: C<romberg($f, $a, $b, $options)>. The single precision twin is C<romberg_f32>.
It takes the same arguments and rounds them to C<f32>.

Inputs:

C<f>: code reference. Unit: in X, out Y. The function to add up. It takes one number and
returns one number. Limits: Must return finite numbers.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Finite. Reverse
order is allowed and changes the sign.

C<options>: hash reference or C<undef>. Unit: X × Y, none, count. Keys C<epsabs>,
C<epsrel> and C<max_evaluations>. A missing key, C<undef> or C<{}> gives the default.
Limits: Tolerances finite and at least 0. C<max_evaluations> at least 1.

Returns: A hash reference. C<value> (number, X × Y) is the estimate. C<abserr> (number, X
× Y) is the error estimate, not a bound. C<evaluations> (integer) counts the calls of
C<f>. C<steps> (integer) counts the steps. C<status> (integer) says why it stopped: 0
means success. Read a field as C<< $r->{value} >>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> when an option or a limit is not
valid: correct that argument. C<Math::RiceMath::Quad::Error::NonFiniteValue> when C<f>
returns NaN or infinity: make C<f> finite on the interval. If C<f> dies, the module
rethrows your exception unchanged. A nonzero C<status> comes with no exception: read
C<status> before you use C<value>.

Example:

    use Math::RiceMath::Quad qw(romberg);
    my $r = romberg( sub { my ($x) = @_; return exp $x; }, 0, 1, undef );
    printf "romberg: %.12g\n", $r->{value};

Output:

    romberg: 1.71828182846

Method: It builds trapezoid sums with more and more points and improves them by Richardson
extrapolation.

=head2 romberg_f32

This is the single precision twin of C<romberg>. It takes the same arguments and rounds
them to C<f32>.

Call form: C<romberg_f32($f, $a, $b, $options)>.

Inputs, domains, limits, return fields and errors are as in L</romberg>. The result uses
single precision. See L</NUMBER TYPES AND ACCURACY> for rounding and default tolerances.

Example:

    use Math::RiceMath::Quad qw(romberg_f32);
    my $r = romberg_f32( sub { my ($x) = @_; return exp $x; }, 0, 1, undef );
    printf "romberg_f32: %.12g\n", $r->{value};

=head2 adaptive_simpson

Adds up the area under a curve and spends more calls of C<f> only where the curve bends.
Use it when the curve is flat in some places and bumpy in others.

Call form: C<adaptive_simpson($f, $a, $b, $options)>. The single precision twin is
C<adaptive_simpson_f32>. It takes the same arguments and rounds them to C<f32>.

Inputs:

C<f>: code reference. Unit: in X, out Y. The function to add up. It takes one number and
returns one number. Limits: Must return finite numbers.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Finite. Reverse
order is allowed and changes the sign.

C<options>: hash reference or C<undef>. Unit: X × Y, none, count. Keys C<epsabs>,
C<epsrel> and C<max_evaluations>. A missing key, C<undef> or C<{}> gives the default.
Limits: Tolerances finite and at least 0. C<max_evaluations> at least 1.

Returns: A hash reference. C<value> (number, X × Y) is the estimate. C<abserr> (number, X
× Y) is the error estimate, not a bound. C<evaluations> (integer) counts the calls of
C<f>. C<steps> (integer) counts the steps. C<status> (integer) says why it stopped: 0
means success. Read a field as C<< $r->{value} >>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> when an option or a limit is not
valid: correct that argument. C<Math::RiceMath::Quad::Error::NonFiniteValue> when C<f>
returns NaN or infinity: make C<f> finite on the interval. If C<f> dies, the module
rethrows your exception unchanged. A nonzero C<status> comes with no exception: read
C<status> before you use C<value>.

Example:

    use POSIX qw(M_PI);
    use Math::RiceMath::Quad qw(adaptive_simpson);
    my $r = adaptive_simpson( sub { my ($x) = @_; return sin $x; }, 0, M_PI, undef );
    printf "adaptive_simpson: %.12g\n", $r->{value};

Output:

    adaptive_simpson: 1.99999999999

Method: It applies Simpson's rule to each part and splits the parts that are not accurate
enough.

=head2 adaptive_simpson_f32

This is the single precision twin of C<adaptive_simpson>. It takes the same arguments and
rounds them to C<f32>.

Call form: C<adaptive_simpson_f32($f, $a, $b, $options)>.

Inputs, domains, limits, return fields and errors are as in L</adaptive_simpson>. The
result uses single precision. See L</NUMBER TYPES AND ACCURACY> for rounding and default
tolerances.

Example:

    use POSIX qw(M_PI);
    use Math::RiceMath::Quad qw(adaptive_simpson_f32);
    my $r = adaptive_simpson_f32( sub { my ($x) = @_; return sin $x; }, 0, M_PI, undef );
    printf "adaptive_simpson_f32: %.12g\n", $r->{value};

=head2 gauss_legendre

Adds up the area under a smooth curve with a fixed number of points. Use it when C<f> is
smooth and you know how many points you want.

Call form: C<gauss_legendre($f, $a, $b, $n)>. The single precision twin is
C<gauss_legendre_f32>. It takes the same arguments and rounds them to C<f32>.

Inputs:

C<f>: code reference. Unit: in X, out Y. The function to add up. It takes one number and
returns one number. Limits: Must return finite numbers.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Finite. Reverse
order is allowed and changes the sign.

C<n>: integer. Unit: count. The number of points of the rule. Limits: One of 1 to 20, 24,
32, 40, 48, 64, 96, 128.

Returns: A number (X × Y). It is an ordinary Perl number.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> when a limit is not finite or C<n> is
not valid: correct that argument. C<Math::RiceMath::Quad::Error::NonFiniteValue> when C<f>
returns NaN or infinity: make C<f> finite on the interval. If C<f> dies, the module
rethrows your exception unchanged.

Example:

    use Math::RiceMath::Quad qw(gauss_legendre);
    my $v = gauss_legendre( sub { my ($x) = @_; return $x**5; }, 0, 1, 3 );
    printf "gauss_legendre: %.12g\n", $v;

Output:

    gauss_legendre: 0.166666666667

Method: It sums C<f> at the Gauss-Legendre points, each times its weight.

=head2 gauss_legendre_f32

This is the single precision twin of C<gauss_legendre>. It takes the same arguments and
rounds them to C<f32>.

Call form: C<gauss_legendre_f32($f, $a, $b, $n)>.

Inputs, domains, limits, return fields and errors are as in L</gauss_legendre>. The result
uses single precision. See L</NUMBER TYPES AND ACCURACY> for rounding and default
tolerances.

Example:

    use Math::RiceMath::Quad qw(gauss_legendre_f32);
    my $v = gauss_legendre_f32( sub { my ($x) = @_; return $x**5; }, 0, 1, 3 );
    printf "gauss_legendre_f32: %.12g\n", $v;

=head2 gauss_kronrod

Adds up the area under a curve with one rule, and also tells you how far off the answer
may be. Use it when you want one step and not a loop.

Call form: C<gauss_kronrod($f, $a, $b, $pair)>. The single precision twin is
C<gauss_kronrod_f32>. It takes the same arguments and rounds them to C<f32>.

Inputs:

C<f>: code reference. Unit: in X, out Y. The function to add up. It takes one number and
returns one number. Limits: Must return finite numbers.

C<a> and C<b>: number. Unit: X. The two ends of the interval. Limits: Finite. Reverse
order is allowed and changes the sign.

C<pair>: integer. Unit: none. The rule size: 1, 2, 3, 4, 5 or 6 select GK15, GK21, GK31,
GK41, GK51 or GK61. Limits: A bigger rule uses more points in each step.

Returns: A hash reference. C<result> (number, X × Y) is the estimate. C<abserr> (number, X
× Y) is the error estimate, not a bound. C<resabs> (number, X × Y) estimates the integral
of C<abs(f)>. C<resasc> (number, X × Y) estimates the mean absolute deviation of C<f>.
C<evaluations> (integer) counts the calls of C<f>.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> when a limit is not finite or C<pair>
is not valid: correct that argument. C<Math::RiceMath::Quad::Error::NonFiniteValue> when
C<f> returns NaN or infinity: make C<f> finite on the interval. If C<f> dies, the module
rethrows your exception unchanged.

Example:

    use Math::RiceMath::Quad qw(gauss_kronrod);
    my $r = gauss_kronrod( sub { my ($x) = @_; return $x * $x; }, 0, 1, 2 );
    printf "gauss_kronrod: %.12g\n", $r->{result};

Output:

    gauss_kronrod: 0.333333333333

Method: It runs a Gauss rule and a Kronrod rule on the same points and compares them
(QUADPACK C<dqk15> to C<dqk61>).

=head2 gauss_kronrod_f32

This is the single precision twin of C<gauss_kronrod>. It takes the same arguments and
rounds them to C<f32>.

Call form: C<gauss_kronrod_f32($f, $a, $b, $pair)>.

Inputs, domains, limits, return fields and errors are as in L</gauss_kronrod>. The result
uses single precision. See L</NUMBER TYPES AND ACCURACY> for rounding and default
tolerances.

Example:

    use Math::RiceMath::Quad qw(gauss_kronrod_f32);
    my $r = gauss_kronrod_f32( sub { my ($x) = @_; return $x * $x; }, 0, 1, 2 );
    printf "gauss_kronrod_f32: %.12g\n", $r->{result};

=head2 trapezoid

Adds up the area under a line of measured values that are the same distance apart. Use it
for readings taken every second, for example.

Call form: C<trapezoid($y, $dx)>. The single precision twin is C<trapezoid_f32>. It takes
the same arguments and rounds them to C<f32>.

Inputs:

C<y>: array reference. Unit: Y. The measured values. Limits: Finite and not empty.

C<dx>: number. Unit: X. The distance between two values. Limits: Finite. It can be
negative or 0.

Returns: A number (X × Y). It is an ordinary Perl number.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> when an array is empty, the two
arrays differ in length or a value is not finite: correct the data.

Example:

    use Math::RiceMath::Quad qw(trapezoid);
    printf "trapezoid: %.12g\n", trapezoid( [ 0, 1, 4, 9, 16 ], 1 );

Output:

    trapezoid: 22

Method: It joins the values with straight lines and adds the areas of the strips.

=head2 trapezoid_f32

This is the single precision twin of C<trapezoid>. It takes the same arguments and rounds
them to C<f32>.

Call form: C<trapezoid_f32($y, $dx)>.

Inputs, domains, limits, return fields and errors are as in L</trapezoid>. The result uses
single precision. See L</NUMBER TYPES AND ACCURACY> for rounding and default tolerances.

Example:

    use Math::RiceMath::Quad qw(trapezoid_f32);
    printf "trapezoid_f32: %.12g\n", trapezoid_f32( [ 0, 1, 4, 9, 16 ], 1 );

=head2 trapezoid_x

Adds up the area under a line of measured values when the distance between values changes.
Use it when each reading has its own time.

Call form: C<trapezoid_x($x, $y)>. The single precision twin is C<trapezoid_x_f32>. It
takes the same arguments and rounds them to C<f32>.

Inputs:

C<x>: array reference. Unit: X. The positions of the values. Limits: Finite. Same length
as C<y>.

C<y>: array reference. Unit: Y. The measured values. Limits: Finite. Same length as C<x>.

Returns: A number (X × Y). It is an ordinary Perl number.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> when an array is empty, the two
arrays differ in length or a value is not finite: correct the data.

Example:

    use Math::RiceMath::Quad qw(trapezoid_x);
    printf "trapezoid_x: %.12g\n", trapezoid_x( [ 0, 1, 3 ], [ 0, 1, 9 ] );

Output:

    trapezoid_x: 10.5

Method: It joins the values with straight lines and adds the areas of the strips.

=head2 trapezoid_x_f32

This is the single precision twin of C<trapezoid_x>. It takes the same arguments and
rounds them to C<f32>.

Call form: C<trapezoid_x_f32($x, $y)>.

Inputs, domains, limits, return fields and errors are as in L</trapezoid_x>. The result
uses single precision. See L</NUMBER TYPES AND ACCURACY> for rounding and default
tolerances.

Example:

    use Math::RiceMath::Quad qw(trapezoid_x_f32);
    printf "trapezoid_x_f32: %.12g\n", trapezoid_x_f32( [ 0, 1, 3 ], [ 0, 1, 9 ] );

=head2 simpson

Adds up the area under a line of measured values that are the same distance apart, with a
rule that follows curves better than C<trapezoid>. Use it when the data is smooth.

Call form: C<simpson($y, $dx)>. The single precision twin is C<simpson_f32>. It takes the
same arguments and rounds them to C<f32>.

Inputs:

C<y>: array reference. Unit: Y. The measured values. Limits: Finite and not empty.

C<dx>: number. Unit: X. The distance between two values. Limits: Finite. It can be
negative or 0.

Returns: A number (X × Y). It is an ordinary Perl number.

Errors: C<Math::RiceMath::Quad::Error::InvalidInput> when an array is empty, the two
arrays differ in length or a value is not finite: correct the data.

Example:

    use Math::RiceMath::Quad qw(simpson);
    printf "simpson: %.12g\n", simpson( [ 0, 1, 4, 9, 16 ], 1 );

Output:

    simpson: 21.3333333333

Method: It fits a parabola through each group of three values and adds the areas.

=head2 simpson_f32

This is the single precision twin of C<simpson>. It takes the same arguments and rounds
them to C<f32>.

Call form: C<simpson_f32($y, $dx)>.

Inputs, domains, limits, return fields and errors are as in L</simpson>. The result uses
single precision. See L</NUMBER TYPES AND ACCURACY> for rounding and default tolerances.

Example:

    use Math::RiceMath::Quad qw(simpson_f32);
    printf "simpson_f32: %.12g\n", simpson_f32( [ 0, 1, 4, 9, 16 ], 1 );

=head1 ERRORS

A bad argument throws an object. Its class is under C<Math::RiceMath::Quad::Error>. Catch
it with C<eval>. Save C<$@> at once. Test it with C<ref> and C<isa>:

    my $ok = eval { qags( $f, 0, 1, undef, 51 ); 1 };
    if ( !$ok ) {
        my $error = $@;
        die $error if !ref $error || !$error->isa('Math::RiceMath::Quad::Error');
        printf "%s: %s\n", $error->kind_name, $error->reason;
    }

All classes are subclasses of C<Math::RiceMath::Quad::Error>. All computing functions can
throw a library error on their first call.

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

The shared library is not at the path that the loader tried. The error names the library
search and the releases page. Install the library, or set C<RICEMATH_QUAD_LIB>. Only
C<reason> is set for this error. The other accessors return C<undef>.

=back

Every error object has these fields and methods: C<status> (the full C return code),
C<kind> (the C error kind number), C<kind_name> (its text name), C<position>, C<field>
(the argument or option name) and C<reason> (the error text). Call each accessor as a
method, for example C<$error-E<gt>reason>. The value C<position> is the zero-based index
of the argument in the C signature. It is not a Perl argument index. The fields
C<expected>, C<found>, C<index>, C<expected_value> and C<found_value> are C<undef> when
the library gives no such detail. If you print the object, you get C<reason>, or
C<kind_name> when there is no reason.

If your callback C<f> dies, the module waits until the C code returns. Then it throws your
exception again, unchanged.

The integral C<status> codes are:

=over 4

=item C<0>

The error estimate meets the tolerance.

=item C<1>

The subdivision limit. Use a bigger C<work>.

=item C<2>

Roundoff error prevents convergence.

=item C<3>

The function behaves badly.

=item C<4>

No convergence.

=item C<5>

The integral is probably divergent.

=item C<6>

The limit of evaluations.

=item C<7>

Unknown.

=back

=head1 NUMBER TYPES AND ACCURACY

You pass ordinary Perl numbers. You get ordinary Perl numbers. An infinite limit is
C<POSIX::HUGE_VAL> or its negative. Samples and points are array references. Integer
parameters such as C<n>, C<pair>, C<work> and C<max_evaluations> go through C<uint32> in
the C interface. Use integers in the documented ranges. Real inputs go through C<double>,
or C<float> for an C<_f32> function. Numeric strings use the same conversion as numbers.
The interface does not supply exact decimal arithmetic or arbitrary precision.

A function with the suffix C<_f32> rounds the inputs, the options, the samples and the
values that C<f> returns to C<f32>. It does the sums in C<f32>. Your own code in C<f>
still uses Perl numbers.

The argument C<options> is a hash reference with C<epsabs> (absolute tolerance, X × Y),
C<epsrel> (relative tolerance, no unit) and C<max_evaluations> (count). A missing key,
C<undef> or C<{}> gives the default. The defaults are C<epsabs = epsrel = 1.49e-8> for
C<f64>, or C<3.45e-4> for C<f32>, and C<max_evaluations = 100000>. The stop test is
C<abserr E<lt>= max(epsabs, epsrel * abs(value))>. The absolute error is an estimate. It
is not a guaranteed bound.

The argument C<work> is the number of steps that the routine may store: 50, 200 or 1000.
It is not the budget of evaluations.

The tests compare each function in both precisions with the results of the Rust library.
They check the result bits, the status codes and the error detail. The Perl module gives
the same numbers as the C library. The C library gives the same numbers as the Rust crate,
bit for bit. See the Perl guide for the largest errors that the tests allow.

=head1 SEE ALSO

L<Math::RiceMath::Quad::Error>, L<Math::RiceMath::Quad::FFI>, L<Math::RiceMath>,
L<https://github.com/ricemath/ricemath-quad/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>.

=head1 SUPPORT

Report bugs and ask questions at L<https://github.com/ricemath/ricemath-quad/issues>. Read
this documentation at L<https://metacpan.org/pod/Math::RiceMath::Quad>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. All rights reserved.

This software is licensed under MIT OR Apache-2.0.

See L<https://justanyone.com>.

=cut
