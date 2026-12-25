package main;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use RiceMathProbe;
BEGIN { my $why = RiceMathProbe::missing_platypus(); plan( skip_all => $why ) if $why; }
use Math::RiceMath::Quad;

my $found = eval { Math::RiceMath::Quad::FFI::find_library() } || 0;
skip_all('native library not present: build it or set RICEMATH_QUAD_LIB') if !$found;
my $pi = 4 * atan2( 1, 1 );

# Given a closed form, when each function runs, then the result agrees at a tight tolerance.
sub near {
    my ( $got, $want, $tol ) = @_;
    return abs( $got - $want ) <= $tol * ( $want > 1 ? $want : 1 );
}
my @x = ( 0, 1, 2 );
ok( near( Math::RiceMath::Quad::simpson_x( \@x, [ 0, 1, 4 ] ), 8 / 3, 1e-13 ),
    'simpson_x of y = x*x' );
my $w = Math::RiceMath::Quad::weights_trapezoid_x( [ 0, 1, 3 ] );
ok( near( $w->[1] + 3 * $w->[2], 4.5, 1e-13 ), 'weights_trapezoid_x of y = x' );
my $ws = Math::RiceMath::Quad::weights_simpson_x( \@x );
ok( near( $ws->[1] + 4 * $ws->[2], 8 / 3, 1e-13 ), 'weights_simpson_x of y = x*x' );
my $wb   = Math::RiceMath::Quad::weights_between( [ 0, 1, 2, 3 ], 0, 3 );
my $wsum = 0;
$wsum += $_ for @{$wb};
ok( near( $wsum, 3, 1e-13 ), 'weights_between over the full range' );
my $ct = Math::RiceMath::Quad::cumulative_trapezoid_x( [ 0, 1, 3 ], [ 0, 1, 3 ] );
ok( near( $ct->[2], 4.5, 1e-13 ), 'cumulative_trapezoid_x of y = x' );
my $cu = Math::RiceMath::Quad::cumulative_trapezoid( [ 0, 1, 2 ], 1 );
ok( near( $cu->[2], 2, 1e-13 ), 'cumulative_trapezoid of y = x' );
my $cs = Math::RiceMath::Quad::cumulative_simpson_x( \@x, [ 0, 1, 4 ] );
ok( near( $cs->[2], 8 / 3, 1e-12 ), 'cumulative_simpson_x of y = x*x' );

my $u = Math::RiceMath::Quad::trapezoid_x_u( [ 0, 1, 3 ], [ 0, 1, 3 ], [ 0.1, 0.1, 0.1 ] );
ok( near( $u->{value}, 4.5, 1e-13 ) && $u->{uncertainty} > 0, 'trapezoid_x_u' );
$u = Math::RiceMath::Quad::simpson_x_u( \@x, [ 0, 1, 4 ], [ 0.1, 0.1, 0.1 ] );
ok( near( $u->{value}, 8 / 3, 1e-13 ) && $u->{uncertainty} > 0, 'simpson_x_u' );
$u = Math::RiceMath::Quad::trapezoid_xy_u(
    [ 0,    1,    3 ],
    [ 0.01, 0.01, 0.01 ],
    [ 0,    1,    3 ],
    [ 0.1,  0.1,  0.1 ]
);
ok( near( $u->{value}, 4.5, 1e-13 ) && $u->{uncertainty} > 0, 'trapezoid_xy_u' );
$u = Math::RiceMath::Quad::integral_u_cov( [ 1, 1 ], [ 1, 2 ], [ [ 1, 0 ], [ 0, 1 ] ] );
ok( near( $u->{value}, 3, 1e-13 ) && near( $u->{uncertainty}, sqrt 2, 1e-12 ), 'integral_u_cov' );
$u = Math::RiceMath::Quad::integral_u_with_common( [ 1, 1 ], [ 1, 2 ], [ 0, 0 ], 0.5 );
ok( near( $u->{value}, 3, 1e-13 ) && $u->{uncertainty} > 0, 'integral_u_with_common' );
$u = Math::RiceMath::Quad::peak_area_with_baseline(
    [ 0 .. 4 ],
    [ 1, 1, 5, 1, 1 ],
    [ (0.1) x 5 ],
    1, 3, 1
);
ok( $u->{value} > 0, 'peak_area_with_baseline of a peak on a flat base' );

# Given a callback, when each rule runs, then it agrees with the closed form.
my $one = sub { return 1 };
is( Math::RiceMath::Quad::ooura_sin( sub { exp( -$_[0] ) }, 1, undef )->{status},
    0, 'ooura_sin converges' );
ok( near( Math::RiceMath::Quad::ooura_cos( sub { exp( -$_[0] ) }, 1, undef )->{value}, 0.5, 1e-8 ),
    'ooura_cos of exp(-x)'
);
ok( near( Math::RiceMath::Quad::filon_sin( $one, 0, $pi, 1, undef )->{value}, 2, 1e-8 ),
    'filon_sin of 1' );
ok( near( Math::RiceMath::Quad::filon_cos( $one, 0, $pi / 2, 1, undef )->{value}, 1, 1e-8 ),
    'filon_cos of 1' );
ok( near(
        Math::RiceMath::Quad::cubature(
            sub { $_[0][0] * $_[0][1] }, [ 0, 0 ], [ 1, 1 ], 25, undef
        )->{value},
        0.25, 1e-9
    ),
    'cubature of x*y'
);
my @tri   = ( [ 0, 0 ], [ 1, 0 ], [ 0, 1 ] );
my @tet   = ( [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 1, 0 ], [ 0, 0, 1 ] );
my $one_n = sub { return 1 };
ok( near( Math::RiceMath::Quad::triangle_sym2( $one_n, \@tri ), 0.5, 1e-12 ),
    'triangle_sym2 area' );
ok( near( Math::RiceMath::Quad::triangle_gauss( $one_n, \@tri, 2 ), 0.5, 1e-12 ),
    'triangle_gauss area' );
ok( near( Math::RiceMath::Quad::tetrahedron_sym2( $one_n, \@tet ), 1 / 6, 1e-12 ),
    'tetrahedron_sym2 volume' );
ok( near( Math::RiceMath::Quad::tetrahedron_gauss( $one_n, \@tet, 2 ), 1 / 6, 1e-12 ),
    'tetrahedron_gauss volume' );

# Given an invalid input, when a new function runs, then the caller gets InvalidInput.
my $bad = 'Math::RiceMath::Quad::Error::InvalidInput';
isa_ok( dies { Math::RiceMath::Quad::simpson_x( [ 0, 1, 2 ], [ 0, 1 ] ) },
    [$bad], 'simpson_x lengths differ' );
isa_ok( dies { Math::RiceMath::Quad::integral_u_cov( [ 1, 1 ], [ 1, 2 ], [ [1] ] ) },
    [$bad], 'integral_u_cov bad matrix' );
isa_ok( dies { Math::RiceMath::Quad::triangle_sym2( $one_n, \@tet ) },
    [$bad], 'triangle_sym2 bad corners' );
isa_ok( dies { Math::RiceMath::Quad::ooura_sin( $one, -1, undef ) },
    [$bad], 'ooura_sin omega below 0' );

# Given a callback that dies, then the exception is rethrown unchanged.
like(
    dies {
        Math::RiceMath::Quad::cubature( sub { die "boom\n" }, [ 0, 0 ], [ 1, 1 ], 25, undef )
    },
    qr/boom/msx,
    'cubature rethrows'
);
done_testing;
1;
