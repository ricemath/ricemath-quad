use strict;
use warnings;
use Test2::V0;
use File::Find;
use File::Spec;
use FindBin qw($Bin);

my $root = File::Spec->catdir( $Bin, File::Spec->updir );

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

open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or die "MANIFEST: $!";
my %listed = map { chomp; ( $_ => 1 ) } grep { m{\S}msx } <$fh>;
close $fh or die "close: $!";

is( [ sort keys %on_disk ], [ sort keys %listed ], 'MANIFEST lists exactly the files of perl/' );
ok( -f File::Spec->catfile( $root, $_ ), "MANIFEST line exists: $_" ) for sort keys %listed;

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
open my $cf, '<', $cargo or die "Cargo.toml: $!";
my ($cargo_version) = map { m{^version\s*=\s*"([^"]+)"}msx ? $1 : () } <$cf>;
close $cf or die "close: $!";

require Math::RiceMath::Quad;
is( $Math::RiceMath::Quad::VERSION, $cargo_version, 'VERSION equals Cargo.toml version' );
ok( Math::RiceMath::Quad->can('import'), 'module loads' );

done_testing;
