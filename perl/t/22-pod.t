package main;
use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use Cwd  qw(abs_path);
use File::Find;
use File::Spec;
use FindBin qw($Bin);
use Pod::Checker;

# Paths are relative to this test file, so the test runs in the repository and in an unpacked tarball.
my $root = abs_path( File::Spec->catdir( $Bin, File::Spec->updir ) );
my $lib  = File::Spec->catdir( $root, 'lib' );
my $main = File::Spec->catfile( $lib, qw(Math RiceMath Quad.pm) );

sub read_text {
    my ($path) = @_;
    open my $fh, '<:raw', $path or croak "$path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "close $path: $!";
    return $text;
}

# Given every module file, when Pod::Checker runs, then there are 0 errors and 0 warnings.
my @modules;
File::Find::find( { wanted => sub { push @modules, $_ if m{\.pm\z}msx }, no_chdir => 1 }, $lib );
ok( scalar @modules, 'Given lib/, at least one .pm file exists' );
for my $file ( sort @modules ) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    open my $null, '>', File::Spec->devnull or croak "devnull: $!";
    $checker->parse_from_file( $file, $null );
    close $null or croak "close devnull: $!";
    is( $checker->num_errors,   0, "$file has 0 POD errors" );
    is( $checker->num_warnings, 0, "$file has 0 POD warnings" );
}

# Given the main module, when its POD is read, then all 13 sections exist in order.
my $text     = read_text($main);
my @required = (
    'NAME',         'VERSION',                   'SYNOPSIS', 'DESCRIPTION', 'INSTALLATION',
    'EXPORTS',      'FUNCTIONS',                 'ERRORS',   'NUMBER TYPES AND ACCURACY',
    'SEE ALSO',     'SUPPORT',                   'AUTHOR',   'COPYRIGHT AND LICENSE',
);
my @found = $text =~ m{^=head1\s+(.+?)\s*$}gmsx;
is( \@found, \@required, 'The 13 =head1 sections exist in order' );
like( $text, qr{https://justanyone\.com}msx, 'The license section links to justanyone.com' );

# Given the export list, when the POD is read, then each export has a documented =head2 entry.
my @exports;
if ( eval { require Math::RiceMath::Quad; 1 } ) { @exports = @Math::RiceMath::Quad::EXPORT_OK; }
else {    # no FFI::Platypus on this machine: read the names from the function table
    @exports = map { ( $_, "${_}_f32" ) } $text =~ m{^\s+\[\s*'(\w+)',\s*'rm_quad_}gmsx;
}
my %body;
my $current;
for my $line ( split /\n/msx, $text ) {
    if ( $line =~ m{^=head2\s+(\w+)\s*$}msx ) { $current = $1; $body{$current} = q{}; next; }
    if ( $line =~ m{^=head1}msx ) { undef $current; next; }
    $body{$current} .= $line if defined $current;
}
ok( scalar @exports, 'EXPORT_OK is not empty' );
for my $name (@exports) {
    ok( defined $body{$name} && $body{$name} =~ m{\w}msx, "=head2 $name has documentation" );
}

# Given the SYNOPSIS code block, when it runs with this perl, then it exits 0 and prints output.
my ($synopsis) = $text =~ m{^=head1\ SYNOPSIS\n\n(.*?)^=head1\ }msx;
my @code = grep { m{\A\s}msx || $_ eq q{} } split /\n/msx, $synopsis // q{};
my $code = join "\n", map { s{\A\ {4}}{}msx; $_ } @code;
ok( length $code, 'The SYNOPSIS has a code block' );
unlike( $code, qr{\A\s*print\s+\$(?:Math::RiceMath::Quad::)?VERSION}msx, 'The SYNOPSIS does not only print VERSION' );
like( $code, qr{\bqags\b}msx, 'The SYNOPSIS calls a function' );
SKIP: {
    my $script = File::Spec->catfile( File::Spec->tmpdir, "ricemath-synopsis-$$.pl" );
    open my $out, '>', $script or croak "$script: $!";
    print {$out} $code, "\n" or croak "write: $!";
    close $out or croak "close: $!";
    my $output = qx{"$^X" "-I$lib" "$script" 2>&1};    ## no critic (InputOutput::ProhibitBacktickOperators) -- run the extracted example
    my $status = $?;
    unlink $script;
    skip( 'native library not present', 2 )
        if $status != 0 && !defined $ENV{RICEMATH_QUAD_LIB} && $output =~ m{LibraryNotFound|library}imsx;
    is( $status, 0, 'The SYNOPSIS exits 0' );
    like( $output, qr{\S}msx, 'The SYNOPSIS prints non-empty output' );
}

# Given Changes, when it is read, then it mentions the current version.
my $changes = File::Spec->catfile( $root, 'Changes' );
ok( -f $changes, 'Changes exists' );
( my $version ) = $text =~ m{\$VERSION\s*=\s*'([^']+)'}msx;
$version =~ s{\Av}{}msx;
(my $unused = $version) =~ s{\Av}{}msx;
like( -f $changes ? read_text($changes) : q{}, qr{\bv?\Q$version\E\b}msx, "Changes mentions $version" );

done_testing;
