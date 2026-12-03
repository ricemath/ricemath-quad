package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find;
use File::Spec;
use FindBin qw($Bin);

my $root = File::Spec->catdir( $Bin, File::Spec->updir );

sub read_lines {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    my @lines = <$fh>;
    close $fh or croak "close: $!";
    chomp @lines;
    return @lines;
}

my %on_disk;
find(
    {   wanted => sub {
            return if !-f $_;
            my $rel = File::Spec->abs2rel( $File::Find::name, $root );
            $rel =~ s{\\}{/}gmsx;
            $on_disk{$rel} = 1;
        },
        no_chdir => 1,
    },
    $root
);
delete $on_disk{$_} for grep { m{^(?:blib|pm_to_blib|Makefile$|MYMETA)}msx } keys %on_disk;

my @manifest = grep {m{\S}msx} read_lines( File::Spec->catfile( $root, 'MANIFEST' ) );
my %listed   = map  { ( $_ => 1 ) } @manifest;

is( [ sort keys %on_disk ], [ sort keys %listed ], 'MANIFEST lists exactly the files of perl/' );
ok( -f File::Spec->catfile( $root, $_ ), "MANIFEST line exists: $_" ) for sort keys %listed;

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
my ($cargo_version)
    = grep {defined} map { m{^version\s*=\s*"([^"]+)"}msx ? $1 : undef } read_lines($cargo);

require Math::RiceMath::Quad;
is( $Math::RiceMath::Quad::VERSION, $cargo_version, 'VERSION equals Cargo.toml version' );
ok( Math::RiceMath::Quad->can('import'), 'module loads' );

done_testing;

1;
