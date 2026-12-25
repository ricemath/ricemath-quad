<?php

declare(strict_types=1);

// Loader order: RICEMATH_QUAD_LIB, then php/lib/, then the system search; the error names what was tried.
require __DIR__ . '/bootstrap.php';

use RiceMath\Quad\ErrorKind;
use RiceMath\Quad\Loader;
use RiceMath\Quad\QuadException;

$library = (string) getenv('RICEMATH_QUAD_LIB');
check(is_file($library), "library not found: $library");

check(Loader::candidates('/env/lib.so', '/some/folder') === ['/env/lib.so', '/some/folder' . DIRECTORY_SEPARATOR . Loader::fileName(), Loader::fileName()], 'order of the places');
check(Loader::candidates(null, '/some/folder/')[0] === '/some/folder' . DIRECTORY_SEPARATOR . Loader::fileName(), 'no environment value: folder first');

// First place.
check(Loader::load($library, '/nonexistent') instanceof FFI, 'load from the environment value');
// Second place: a bad environment value, then the folder.
check(Loader::load('/nonexistent/none.so', dirname($library)) instanceof FFI || basename($library) !== Loader::fileName(), 'load from the folder');

// Nothing found: the exception names each place.
try {
    Loader::load('/nonexistent/none.so', '/nonexistent/folder');
    // The system search may find an installed library; then there is nothing more to check.
    fwrite(STDOUT, "PHP loader OK: order checked; a system library was found\n");
    exit(0);
} catch (QuadException $error) {
    check($error->kind === ErrorKind::Library, 'kind Library');
    foreach (['/nonexistent/none.so', '/nonexistent/folder', Loader::fileName(), 'RICEMATH_QUAD_LIB'] as $part) {
        check(str_contains($error->getMessage(), $part), "the message names $part: " . $error->getMessage());
    }
}
fwrite(STDOUT, "PHP loader OK: order and error text\n");
