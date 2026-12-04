package Math::RiceMath::Quad::FFI;
use strict;
use warnings;
use FFI::Platypus 2.00;
## no critic (Modules::ProhibitMultiplePackages) -- the assigned file owns all internal C record classes
use File::Basename qw(dirname);
use File::Spec;
use POSIX qw(nan);
use Math::RiceMath::Quad::Error;

package Math::RiceMath::Quad::FFI::Options;
use FFI::Platypus::Record;
record_layout_1( 'double' => 'epsabs', 'double' => 'epsrel', 'uint32' => 'max_evaluations' );

package Math::RiceMath::Quad::FFI::Integral;
use FFI::Platypus::Record;
record_layout_1(
    'double' => 'value',
    'double' => 'abserr',
    'uint32' => 'evaluations',
    'uint32' => 'steps',
    'sint32' => 'status'
);

package Math::RiceMath::Quad::FFI::Rule;
use FFI::Platypus::Record;
record_layout_1(
    'double' => 'result',
    'double' => 'abserr',
    'double' => 'resabs',
    'double' => 'resasc',
    'uint32' => 'evaluations'
);

package Math::RiceMath::Quad::FFI::Extrapolation;
use FFI::Platypus::Record;
record_layout_1( 'double' => 'value', 'double' => 'abserr' );

package Math::RiceMath::Quad::FFI::Options32;
use FFI::Platypus::Record;
record_layout_1( 'float' => 'epsabs', 'float' => 'epsrel', 'uint32' => 'max_evaluations' );

package Math::RiceMath::Quad::FFI::Integral32;
use FFI::Platypus::Record;
record_layout_1(
    'float'  => 'value',
    'float'  => 'abserr',
    'uint32' => 'evaluations',
    'uint32' => 'steps',
    'sint32' => 'status'
);

package Math::RiceMath::Quad::FFI::Rule32;
use FFI::Platypus::Record;
record_layout_1(
    'float'  => 'result',
    'float'  => 'abserr',
    'float'  => 'resabs',
    'float'  => 'resasc',
    'uint32' => 'evaluations'
);

package Math::RiceMath::Quad::FFI::Extrapolation32;
use FFI::Platypus::Record;
record_layout_1( 'float' => 'value', 'float' => 'abserr' );

package Math::RiceMath::Quad::FFI::Detail;
use FFI::Platypus::Record;
record_layout_1(
    'sint32'      => 'code',
    'uint32'      => 'set',
    'uint64'      => 'expected',
    'uint64'      => 'found',
    'uint64'      => 'index',
    'double'      => 'expected_value',
    'double'      => 'found_value',
    'string(32)'  => 'field',
    'string(128)' => 'reason'
);

package Math::RiceMath::Quad::FFI;
my $ffi;

sub library {
    return $ffi if $ffi;
    my $root = dirname(__FILE__);
    $root = dirname($root) for 1 .. 5;
    my $fallback = File::Spec->rel2abs(
        File::Spec->catfile(
            $root, 'target', 'release',
            $^O eq 'darwin' ? 'libricemath_quad_capi.dylib' : 'libricemath_quad_capi.so'
        )
    );
    my $path = $ENV{RICEMATH_QUAD_LIB} // $fallback;
    Math::RiceMath::Quad::Error::LibraryNotFound->throw(
        { reason => "Cannot load RICEMATH_QUAD_LIB ($path); repository library ($fallback)" } )
        if !-f $path;
    my $loaded = FFI::Platypus->new( api => 2 );
    $loaded->lib($path);
    $ffi = $loaded;
    return $ffi;
}

sub new_record {
    my ( $name, $small ) = @_;
    my $class = __PACKAGE__ . '::' . $name . ( $small ? '32' : q{} );
    return $class->new;
}

sub options_record {
    my ( $lib, $small, $opts ) = @_;
    my $v = new_record( 'Options', $small );
    $lib->function( 'rm_quad_options_default' . ( $small ? '_f32' : q{} ),
        [ 'record(' . ref($v) . ')*' ], 'sint32' )->call($v);
    $opts //= {};
    $v->$_( $opts->{$_} ) for keys %{$opts};
    return $v;
}

sub invoke {
    my ( $cname, $names, $kind, $small, @values ) = @_;
    my $lib  = library();
    my $real = $small ? 'float' : 'double';
    my ( @types, @args, @keep );
    my ( $exception, $failed );
    my %values;
    @values{ @{$names} } = @values;
    for my $name ( @{$names} ) {
        my $v = $values{$name};
        if ( $name eq 'f' ) {
            $v = defined $v
                ? $lib->closure(
                sub {
                    return nan(q{}) if $failed;
                    my $r;
                    my $ok = eval { $r = $values{f}->( $_[0] ); 1 };
                    if ( !$ok ) { $exception = $@; $failed = 1; return nan(q{}); }
                    return $r;
                }
                )
                : undef;
            push @types, "($real,opaque)->$real", 'opaque';
            push @args,  $v,                      undef;
            next;
        }
        if ( $name eq 'options' ) {
            $v = options_record( $lib, $small, $v );
            push @types, 'record(' . ref($v) . ')*';
        }
        elsif ( $name =~ m{\A(?:points|x|y)\z}msx ) {
            push @types, "${real}[]";
        }
        else {
            push @types, $name =~ m{\A(?:n|pair|work)\z}msx ? 'uint32' : $real;
        }
        push @keep, $v;
        push @args, $v;
        if ( $name eq 'points' || $name eq 'y' ) {
            push @types, 'size_t';
            push @args,  scalar @{$v};
        }
    }
    my $out    = $kind eq 'Scalar' ? 0 : new_record( $kind, $small );
    my $detail = Math::RiceMath::Quad::FFI::Detail->new;
    push @types, $kind eq 'Scalar' ? "$real*" : 'record(' . ref($out) . ')*',
        'record(Math::RiceMath::Quad::FFI::Detail)*';
    push @args, $kind eq 'Scalar' ? \$out : $out, $detail;
    my $code = $lib->function( $cname, \@types, 'sint32' )->call(@args);
    die $exception                                                   if $failed;             ## no critic (ErrorHandling::RequireCarping) -- preserve the callback exception
    Math::RiceMath::Quad::Error->from_detail( $code, $detail, $lib ) if $code;
    return $out                                                      if $kind eq 'Scalar';
    my @fields
        = $kind eq 'Rule'
        ? qw(result abserr resabs resasc evaluations)
        : qw(value abserr evaluations steps status);
    return { map { $_ => $out->$_ } @fields };
}
1;
__END__
=head1 NAME

Math::RiceMath::Quad::FFI - Internal caller-owned C records and invocation

=head1 DESCRIPTION

Loads the library from RICEMATH_QUAD_LIB or the repository release directory.
Each invocation retains its own records, arrays and callback until C returns.

=cut
