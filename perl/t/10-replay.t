package main;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay;

# Given the Rust reference, public Perl calls must preserve every result and detail field.
my $file = $ENV{RICEMATH_QUAD_RESULTS}
    or die "RICEMATH_QUAD_RESULTS must name fixture_results.tsv\n";
my $report = Replay::run($file);
note($_) for @{ $report->{differences} };
note("Replayed $report->{count} R lines; $report->{failures} differences");
is( $report->{failures}, 0, all
