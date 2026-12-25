<?php

declare(strict_types=1);

// A rejected input gives a QuadException with the kind and the fields; the process goes on.
require __DIR__ . '/bootstrap.php';

use RiceMath\Quad\ErrorKind;
use RiceMath\Quad\Precision;
use RiceMath\Quad\Quad;
use RiceMath\Quad\QuadException;

$f = static fn (float $x): float => $x;

// Core or C check: the pair key is wrong.
try {
    Quad::qag($f, 0.0, 1.0, 0);
    check(false, 'qag with pair 0 did not fail');
} catch (QuadException $error) {
    check($error->kind === ErrorKind::InvalidInput, 'kind of pair 0: ' . $error->kind->name);
    check($error->field === 'pair', 'field of pair 0: ' . $error->field);
    check(($error->errorCode & 255) === 3 && $error->errorCode > 255, 'code carries kind and position');
    check($error->getCode() === $error->errorCode, 'getCode is the code');
}
// Limit check, float precision.
try {
    Quad::qags($f, 0.0, 1.0, 7, null, Precision::Single);
    check(false, 'qags with limit 7 did not fail');
} catch (QuadException $error) {
    check($error->kind === ErrorKind::InvalidInput && $error->field === 'limit', 'limit check: ' . $error->getMessage());
}
// A non-finite callback value names the field f.
try {
    Quad::qags(static fn (float $x): float => NAN, 0.0, 1.0);
    check(false, 'NAN integrand did not fail');
} catch (QuadException $error) {
    check($error->kind === ErrorKind::NonFiniteValue && $error->field === 'f', 'non-finite: ' . $error->getMessage());
    check(is_float($error->foundValue) && is_float($error->expectedValue) && is_int($error->index), 'detail field types');
}
// Empty input (core invalid input, no field).
try {
    Quad::trapezoid([], 0.5);
    check(false, 'empty trapezoid did not fail');
} catch (QuadException $error) {
    check($error->kind === ErrorKind::InvalidInput, 'empty input: ' . $error->kind->name);
}
// An exception of the callable stops the solve and comes back unchanged.
$mine = new DomainException('from the callable');
$calls = 0;
try {
    Quad::qags(static function (float $x) use ($mine, &$calls): float {
        $calls++;
        throw $mine;
    }, 0.0, 1.0);
    check(false, 'callable exception was lost');
} catch (DomainException $error) {
    check($error === $mine, 'the same exception object comes back');
    check($calls === 1, "the solve stopped after the first throw ($calls calls)");
}
// Arrays of different length are a PHP argument error, not a C call.
try {
    Quad::trapezoidX([0.0, 1.0], [1.0]);
    check(false, 'length mismatch did not fail');
} catch (InvalidArgumentException) {
}
// Decoding of codes.
check(Quad::errorKind(3 + 256) === ErrorKind::InvalidInput, 'errorKind');
check(Quad::codeName(3) !== '' && Quad::errorKindName(3) !== '' && Quad::statusName(0) === 'converged', 'names');
// The process is still alive and the library still works.
check(abs(Quad::qags($f, 0.0, 1.0)->value - 0.5) < 1e-12, 'a good call after the errors');
fwrite(STDOUT, "PHP errors OK: kinds, fields, callable exceptions and recovery\n");
