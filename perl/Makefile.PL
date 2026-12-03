use strict;
use warnings;
use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Math::RiceMath::Quad',
    VERSION_FROM     => 'lib/Math/RiceMath/Quad.pm',
    ABSTRACT_FROM    => 'lib/Math/RiceMath/Quad.pm',
    MIN_PERL_VERSION => '5.020',
    PREREQ_PM        => { 'FFI::Platypus' => '2.00' },
    TEST_REQUIRES    => { 'Test2::V0'     => 0 },
    LICENSE          => 'mit',
    META_MERGE       => {
        'meta-spec' => { version => 2 },
        resources   => { license => [qw(mit apache_2_0)] },
        license     => [qw(mit apache_2_0)],
    },
);
