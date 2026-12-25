package main;
use strict;
use warnings;
use Test2::V0;
use Carp    qw(croak);
use FindBin qw($Bin);
use lib "$Bin/lib";
use RiceMathProbe;
BEGIN { my $why = RiceMathProbe::missing_platypus(); plan( skip_all => $why ) if $why; }
use Math::RiceMath::Quad qw(cauchy_pv cauchy_pv_f32 cauchy_pv_infinite cauchy_pv_infinite_f32);

# Given the common reference rows, when each is called, then the value is within 4 times the tolerance.
my $file = "$Bin/../../tests/fixtures/principal_value.tsv";
plan( skip_all =>
        'tests/fixtures/principal_value.tsv (outside perl/) not present: repository checkout required'
) if !-f $file;
open my $in, '<', $file or croak "Cannot read $file: $!";
my @lines = <$in>;
close $in or croak "close: $!";
my ( $valid, $invalid ) = ( 0, 0 );
for my $line (@lines) {
    chomp $line;
    next if $line =~ m{\A(?:\#|routine)}msx;
    my ( $routine, $kind, $n, $a, $b, $c, $o, $ea, $er, $expect ) = split /\t/msx, $line;
    my $f
        = $kind eq 'const' ? sub {1}
        : $kind eq 'pow'   ? sub { $_[0]**$n }
        : $kind eq 'exp'   ? sub { exp $_[0] }
        :                    sub { 1 / ( 1 + $_[0] * $_[0] ) };
    my $options = { epsabs => $ea, epsrel => $er, max_evaluations => 200000 };
    my $call    = sub {
        return $routine eq 'cpv'
            ? cauchy_pv( $f, $a, $b, $c, $options, 200 )
            : cauchy_pv_infinite( $f, $c, $options, 200 );
    };
    if ( $expect eq 'invalid' ) {
        my $e = dies { $call->() };
        isa_ok( $e, ['Math::RiceMath::Quad::Error'], "invalid row $routine $kind $a $b $c" );
        $invalid++;
        next;
    }
    my $r   = $call->();
    my $tol = 4 * ( $ea > $er * abs $o ? $ea : $er * abs $o ) + 1e-12 * ( abs $o > 1 ? abs $o : 1 );
    ok( abs( $r->{value} - $o ) <= $tol, "$routine $kind $n [$a,$b] c=$c" )
        or diag("got $r->{value} want $o");
    ok( $r->{abserr} >= abs( $r->{value} - $o ), "abserr honest: $routine $kind $n c=$c" );
    $valid++;
}
ok( $valid >= 30, 'at least 30 valid rows' );
is( $invalid, 5, 'five invalid rows' );

# Given f = 1 on 0 to 1 with the pole at 0.25, when called, then the value is ln 3 (both precisions).
my $one = sub {1};
ok( abs( cauchy_pv( $one, 0, 1, 0.25, undef, 50 )->{value} - log 3 ) < 1e-9,     'plain call' );
ok( abs( cauchy_pv_f32( $one, 0, 1, 0.25, undef, 50 )->{value} - log 3 ) < 1e-4, 'f32' );
ok( abs( cauchy_pv_infinite_f32( sub { 1 / ( 1 + $_[0]**2 ) }, 0, undef, 50 )->{value} ) < 1e-4,
    'infinite f32' );

# Given a callback that dies, when called, then the exception comes out and does not cross the C call.
like(
    dies {
        cauchy_pv( sub { die "boom\n" }, 0, 1, 0.5, undef, 50 )
    },
    qr{boom}msx,
    'callback die'
);
like(
    dies {
        cauchy_pv_infinite( sub { die "boom\n" }, 0.5, undef, 50 )
    },
    qr{boom}msx,
    'infinite die'
);
done_testing;
1;
