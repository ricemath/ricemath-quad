package main;
use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Spec;
use Cwd     qw(abs_path);
use FindBin qw($Bin);
use Math::RiceMath::Quad;

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "close $path: $!";
    return $text;
}

my $doc    = File::Spec->catfile( $Bin, qw(.. .. docs perl.md) );
my $script = File::Spec->catfile( $Bin, qw(.. examples example.pl) );
ok( -f $doc,    'Given the checkout, the Perl guide exists' );
ok( -f $script, 'Given the checkout, the example exists' );
if ( !-f $doc || !-f $script ) { done_testing; exit; }
my $text = read_text($doc);
my ($source) = $text =~ m{^```perl\n(.*?)^```$}gmsx;
is( $source, read_text($script), 'The Perl block equals the checked script' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ( undef, $tail ) = split /\Q$marker\E/msx, $text, 2;
my ($expected) = ( $tail // q{} ) =~ m{\A\n```text\n(.*?)^```$}msx;
ok( defined $expected, 'The marked expected output block exists' );

open my $child, '-|', $^X, '-I', abs_path( File::Spec->catdir( $Bin, qw(.. lib) ) ), $script
    or croak "run example: $!";
my $actual = do { local $/ = undef; <$child> };
ok( close($child), 'The example exits successfully' );
my @expected = split /\n/msx, $expected // q{}, -1;
my @actual   = split /\n/msx, $actual   // q{}, -1;
is( scalar @actual, scalar @expected, 'Output line counts match' );
for my $i ( 0 .. $#expected ) {
    is( $actual[$i], $expected[$i], 'Example output line ' . ( $i + 1 ) );
}
like( $text, qr{`\Q$_\E`}msx, "Export $_ appears in the guide" )
    for @Math::RiceMath::Quad::EXPORT_OK;
done_testing;
1;
