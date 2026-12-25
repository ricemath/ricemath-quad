<?php

declare(strict_types=1);

// Replays the data of the Java replay test (catalog_results.tsv) with the same tolerance:
// the exact bits of each result, in both precisions. Usage: replay.php <catalog_results.tsv>
require __DIR__ . '/bootstrap.php';

use RiceMath\Quad\Integral;
use RiceMath\Quad\Extrapolation;
use RiceMath\Quad\Options;
use RiceMath\Quad\Precision;
use RiceMath\Quad\Quad;
use RiceMath\Quad\QuadException;

$path = $argv[1] ?? repoRoot() . '/target/java/catalog_results.tsv';
check(is_file($path), "replay data not found: $path");

function number(string $bits, bool $single): float
{
    $pad = str_pad($bits, $single ? 8 : 16, '0', STR_PAD_LEFT);
    return unpack($single ? 'G' : 'E', (string) hex2bin($pad))[1];
}

function numbers(string $text, bool $single): array
{
    return $text === '-' ? [] : array_map(static fn (string $b): float => number($b, $single), explode(',', $text));
}

function bits(float $value, bool $single): string
{
    return bin2hex(pack($single ? 'G' : 'E', $value));
}

/** The fields of a result as text, in the order of the data file. */
function fields(mixed $value, bool $single): array
{
    if (is_float($value)) {
        return [bits($value, $single)];
    }
    if ($value instanceof Integral) {
        return [bits($value->value, $single), bits($value->abserr, $single), (string) $value->evaluations, (string) $value->steps, (string) $value->status];
    }
    if ($value instanceof Extrapolation) {
        return [bits($value->value, $single), bits($value->abserr, $single)];
    }
    throw new LogicException('unknown result type');
}

$library = getenv('RICEMATH_QUAD_LIB');
$catalog = FFI::cdef('double rm_quad_catalog_f(double x, void *ctx); float rm_quad_catalog_f_f32(float x, void *ctx);', $library);
$problem = $catalog->new('uint32_t');
$context = FFI::addr($problem);
$callback = static fn (float $x): float => (float) $catalog->rm_quad_catalog_f($x, $context);
$callbackF32 = static fn (float $x): float => (float) $catalog->rm_quad_catalog_f_f32($x, $context);

$problems = [];
$routines = [];
$count = 0;
$expected = -1;
foreach (file($path, FILE_IGNORE_NEW_LINES) as $line) {
    check($expected < 0, 'data after END');
    $row = explode("\t", $line);
    if ($row[0] === 'P') {
        $problems[$row[1]] = $row;
        continue;
    }
    if ($row[0] === 'END') {
        $expected = (int) $row[1];
        continue;
    }
    $single = $row[1] === 'f32';
    $precision = $single ? Precision::Single : Precision::Double;
    $args = [];
    if ($row[0] === 'C') {
        $p = $problems[$row[2]];
        $problem->cdata = (int) $row[2];
        $name = $row[3];
        $args[] = $single ? $callbackF32 : $callback;
        if ($name !== 'sinh_sinh') {
            $args[] = number($p[4], false);
            $args[] = number($p[5], false);
        }
        if ($name === 'qag') {
            $args[] = 2;
        }
        if (in_array($name, ['qag', 'qags', 'qagi'], true)) {
            $args[] = 50;
        }
        $args[] = new Options(number($row[4], $single), number($row[5], $single), (int) $row[6]);
        $codeIndex = 7;
    } elseif ($row[0] === 'S') {
        $name = $row[2];
        if ($name === 'trapezoid_x') {
            $args[] = numbers($row[4], $single);
        }
        $args[] = numbers($row[5], $single);
        if ($name !== 'trapezoid_x') {
            $args[] = number($row[3], $single);
        }
        $codeIndex = 6;
    } elseif ($row[0] === 'Q') {
        $name = 'epsilon_limit';
        $args[] = numbers($row[2], $single);
        $codeIndex = 3;
    } else {
        check(false, "unknown row type {$row[0]}");
    }
    $routines[$name . $row[1]] = true;
    $code = 0;
    $actual = [];
    try {
        $actual = fields(Quad::{camel($name)}(...$args, precision: $precision), $single);
    } catch (QuadException $error) {
        $code = $error->kind->value;
    }
    check($code === (int) $row[$codeIndex], "code of $line: got $code");
    $want = array_slice($row, $codeIndex + 1);
    check($code !== 0 || $actual === $want, "result of $line: got " . implode(',', $actual));
    $count++;
}
check($count > 0, 'no result was compared');
check($count === $expected, "incomplete replay: $count compared, END says $expected");
check(count($routines) > 0, 'no routine was replayed');
fwrite(STDOUT, "PHP replay OK: $count compared results, " . count($routines) . " routine and precision pairs, exact bits\n");
