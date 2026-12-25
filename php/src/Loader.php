<?php

declare(strict_types=1);

namespace RiceMath\Quad;

/** Finds the C library and builds the FFI object. Order: RICEMATH_QUAD_LIB, php/lib/, system search. */
final class Loader
{
    private static ?\FFI $ffi = null;

    /** The file name of the library for this platform. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_quad_capi.dylib',
            'Windows' => 'ricemath_quad_capi.dll',
            default => 'libricemath_quad_capi.so',
        };
    }

    /** The places that the loader tries, in order, for the given environment value and folder. */
    public static function candidates(?string $environment, string $folder): array
    {
        $list = [];
        if ($environment !== null && $environment !== '') {
            $list[] = $environment;
        }
        $list[] = rtrim($folder, '/\\') . DIRECTORY_SEPARATOR . self::fileName();
        $list[] = self::fileName();
        return $list;
    }

    /**
     * Load the library once.
     *
     * @param string|null $environment value of RICEMATH_QUAD_LIB (null: read the environment)
     * @param string|null $folder folder for the second try (null: php/lib/)
     * @throws QuadException with kind Library, naming each place tried
     */
    public static function load(?string $environment = null, ?string $folder = null): \FFI
    {
        $environment ??= (getenv('RICEMATH_QUAD_LIB') ?: null);
        $folder ??= __DIR__ . '/../lib';
        if (!extension_loaded('ffi')) {
            throw new QuadException(ErrorKind::Library, 'ffi', 'the PHP extension ffi is not loaded');
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates($environment, $folder) as $path) {
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\Throwable $error) {
                $tried[] = $path . ' (' . $error->getMessage() . ')';
            }
        }
        throw new QuadException(
            ErrorKind::Library,
            'library',
            'cannot load the C library; tried: ' . implode('; ', $tried)
            . '. Set RICEMATH_QUAD_LIB to the full path of the library file.',
        );
    }

    /** The shared FFI object. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load();
    }
}
