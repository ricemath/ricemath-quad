package main;
use strict;
use warnings;
use Test2::V0;
use POSIX qw(HUGE_VAL nan);
use Math::RiceMath::Quad;

# Given the merged C ABI, each public wrapper must exist before replaying Rust bits.
my @names = qw(adaptive_simpson exp_sinh gauss_legendre gauss_kronrod qag qags qagp qagi
    romberg trapezoid trapezoid_x simpson sinh_sinh tanh_sinh);
for my $name (@names) {
    ok( Math::RiceMath::Quad->can($name), "$name exists" );
    ok( Math::RiceMath::Quad->can("${name}_f32"), "${name}_f32 exists" );
}
done_testing;
1;
