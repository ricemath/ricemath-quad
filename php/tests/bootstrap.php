<?php

declare(strict_types=1);

// Shared helpers of the plain PHP tests. A failure prints a line and ends the process with code 1.

$root = dirname(__DIR__, 2);
if (!getenv('RICEMATH_QUAD_LIB')) {
    putenv('RICEMATH_QUAD_LIB=' . $root . '/target/release/libricemath_quad_capi.so');
}
require __DIR__ . '/../src/autoload.php';

set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    fwrite(STDERR, "FAIL: PHP error: $text ($file:$line)\n");
    exit(1);
});
set_exception_handler(static function (Throwable $error): void {
    fwrite(STDERR, 'FAIL: uncaught ' . get_class($error) . ': ' . $error->getMessage() . "\n");
    exit(1);
});

function check(bool $condition, string $message): void
{
    if (!$condition) {
        fwrite(STDERR, "FAIL: $message\n");
        exit(1);
    }
}

function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/** The names of the C functions in the header (read from the file; fails when none is found). */
function headerFunctions(): array
{
    $text = (string) file_get_contents(repoRoot() . '/capi/include/ricemath_quad.h');
    $text = preg_replace('~/\*.*?\*/~s', '', $text);
    preg_match_all('/^(?:int32_t|uint32_t|const char) ?\*?(rm_quad_\w+)\(/m', $text, $found);
    check($found[1] !== [], 'no function found in capi/include/ricemath_quad.h');
    return $found[1];
}

/** "gauss_legendre_f32" gives ["gauss_legendre", true]. */
function splitName(string $cName): array
{
    $base = substr($cName, strlen('rm_quad_'));
    $single = str_ends_with($base, '_f32');
    return [$single ? substr($base, 0, -4) : $base, $single];
}

function camel(string $snake): string
{
    return lcfirst(str_replace('_', '', ucwords($snake, '_')));
}

function lastOf(array $values): float
{
    return $values[count($values) - 1];
}
