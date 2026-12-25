<?php

declare(strict_types=1);

namespace RiceMath\Quad;

use FFI;
use FFI\CData;

/**
 * Numerical integration over the ricemath-quad C library.
 *
 * Each integrand is a PHP callable that takes a float (or an array of floats for several
 * variables) and returns a float. Every method takes the precision last (`Precision::Double`
 * or `Precision::Single`). An error of the library throws `QuadException`. An exception of
 * your callable stops the solve and is thrown again after the C call returns.
 */
final class Quad
{
    private function __construct()
    {
    }

    // ---- adaptive and fixed rules with a callable ----

    /** Gauss-Legendre rule with n points (order from gaussLegendreOrder). */
    public static function gaussLegendre(callable $f, float $a, float $b, int $n, Precision $precision = Precision::Double): float
    {
        $box = new \stdClass();
        return self::scalar($precision, 'gauss_legendre', [self::fn($precision, $f, $box), null, $a, $b, $n], $box);
    }

    /** One Gauss-Kronrod rule; pair is 1 to 6 (GK15 to GK61). */
    public static function gaussKronrod(callable $f, float $a, float $b, int $pair = 2, Precision $precision = Precision::Double): Rule
    {
        $box = new \stdClass();
        $out = Loader::ffi()->new('rm_quad_rule' . $precision->suffix());
        self::exec($precision, 'gauss_kronrod', [self::fn($precision, $f, $box), null, $a, $b, $pair, FFI::addr($out)], $box);
        return new Rule((float) $out->result, (float) $out->abserr, (float) $out->resabs, (float) $out->resasc, (int) $out->evaluations);
    }

    /** QAG adaptive bisection. */
    public static function qag(callable $f, float $a, float $b, int $pair = 2, int $limit = 50, ?Options $options = null, Precision $precision = Precision::Double): Integral
    {
        return self::adaptive($precision, 'qag', $f, [$a, $b, $pair, $limit], $options);
    }

    /** QAGS with extrapolation; for ends with a jump or a pole. */
    public static function qags(callable $f, float $a, float $b, int $limit = 50, ?Options $options = null, Precision $precision = Precision::Double): Integral
    {
        return self::adaptive($precision, 'qags', $f, [$a, $b, $limit], $options);
    }

    /** QAGI for ranges that go on for ever; use INF or -INF as an end. */
    public static function qagi(callable $f, float $a, float $b, int $limit = 50, ?Options $options = null, Precision $precision = Precision::Double): Integral
    {
        return self::adaptive($precision, 'qagi', $f, [$a, $b, $limit], $options);
    }

    /** Principal value of f(x) / (x - c) over [a, b]. */
    public static function cauchyPv(callable $f, float $a, float $b, float $c, int $limit = 50, ?Options $options = null, Precision $precision = Precision::Double): Integral
    {
        return self::adaptive($precision, 'cauchy_pv', $f, [$a, $b, $c, $limit], $options);
    }

    /** Principal value of f(x) / (x - c) over the whole line. */
    public static function cauchyPvInfinite(callable $f, float $c, int $limit = 50, ?Options $options = null, Precision $precision = Precision::Double): Integral
    {
        return self::adaptive($precision, 'cauchy_pv_infinite', $f, [$c, $limit], $options);
    }

    /** QAGP with break points inside (a, b). */
    public static function qagp(callable $f, float $a, float $b, array $points, int $limit = 50, ?Options $options = null, Precision $precision = Precision::Double): Integral
    {
        return self::adaptive($precision, 'qagp', $f, [$a, $b, self::vec($precision, $points), count($points), $limit], $options);
    }

    /** Tanh-sinh rule on a finite range. */
    public static function tanhSinh(callable $f, float $a, float $b, ?Options $options = null, Precision $precision = Precision::Double): Integral
    {
        return self::adaptive($precision, 'tanh_sinh', $f, [$a, $b], $options);
    }

    /** Exp-sinh rule on a half-infinite range. */
    public static function expSinh(callable $f, float $a, float $b, ?Options $options = null, Precision $precision = Precision::Double): Integral
    {
        return self::adaptive($precision, 'exp_sinh', $f, [$a, $b], $options);
    }

    /** Sinh-sinh rule on the whole line. */
    public static function sinhSinh(callable $f, ?Options $options = null, Precision $precision = Precision::Double): Integral
    {
        return self::adaptive($precision, 'sinh_sinh', $f, [], $options);
    }

    /** Romberg rule. */
    public static function romberg(callable $f, float $a, float $b, ?Options $options = null, Precision $precision = Precision::Double): Integral
    {
        return self::adaptive($precision, 'romberg', $f, [$a, $b], $options);
    }

    /** Adaptive Simpson rule. */
    public static function adaptiveSimpson(callable $f, float $a, float $b, ?Options $options = null, Precision $precision = Precision::Double): Integral
    {
        return self::adaptive($precision, 'adaptive_simpson', $f, [$a, $b], $options);
    }

    /** Integral of f(x) sin(omega x) from 0 to infinity. */
    public static function oouraSin(callable $f, float $omega, ?Options $options = null, Precision $precision = Precision::Double): Integral
    {
        return self::adaptive($precision, 'ooura_sin', $f, [$omega], $options);
    }

    /** Integral of f(x) cos(omega x) from 0 to infinity. */
    public static function oouraCos(callable $f, float $omega, ?Options $options = null, Precision $precision = Precision::Double): Integral
    {
        return self::adaptive($precision, 'ooura_cos', $f, [$omega], $options);
    }

    /** Integral of f(x) sin(omega x) from a to b. */
    public static function filonSin(callable $f, float $a, float $b, float $omega, ?Options $options = null, Precision $precision = Precision::Double): Integral
    {
        return self::adaptive($precision, 'filon_sin', $f, [$a, $b, $omega], $options);
    }

    /** Integral of f(x) cos(omega x) from a to b. */
    public static function filonCos(callable $f, float $a, float $b, float $omega, ?Options $options = null, Precision $precision = Precision::Double): Integral
    {
        return self::adaptive($precision, 'filon_cos', $f, [$a, $b, $omega], $options);
    }

    // ---- several variables; the callable takes an array of floats ----

    /** Adaptive cubature on a box of 2 to 8 dimensions; limit is 25, 50 or 100. */
    public static function cubature(callable $f, array $lower, array $upper, int $limit = 50, ?Options $options = null, Precision $precision = Precision::Double): Integral
    {
        self::sameLength($lower, $upper);
        $box = new \stdClass();
        $o = self::options($precision, $options);
        $out = Loader::ffi()->new('rm_quad_integral' . $precision->suffix());
        self::exec($precision, 'cubature', [self::fnN($precision, $f, $box), null, count($lower), self::vec($precision, $lower), self::vec($precision, $upper), $limit, FFI::addr($o), FFI::addr($out)], $box);
        return self::integral($out);
    }

    /** Degree 2 rule on a triangle; vertices are 3 corners of 2 values, row by row. */
    public static function triangleSym2(callable $f, array $vertices, Precision $precision = Precision::Double): float
    {
        $box = new \stdClass();
        return self::scalar($precision, 'triangle_sym2', [self::fnN($precision, $f, $box), null, self::vec($precision, $vertices)], $box);
    }

    /** Degree 2 rule on a tetrahedron; vertices are 4 corners of 3 values, row by row. */
    public static function tetrahedronSym2(callable $f, array $vertices, Precision $precision = Precision::Double): float
    {
        $box = new \stdClass();
        return self::scalar($precision, 'tetrahedron_sym2', [self::fnN($precision, $f, $box), null, self::vec($precision, $vertices)], $box);
    }

    /** Gauss rule of the given order on a triangle. */
    public static function triangleGauss(callable $f, array $vertices, int $order, Precision $precision = Precision::Double): float
    {
        $box = new \stdClass();
        return self::scalar($precision, 'triangle_gauss', [self::fnN($precision, $f, $box), null, self::vec($precision, $vertices), $order], $box);
    }

    /** Gauss rule of the given order on a tetrahedron. */
    public static function tetrahedronGauss(callable $f, array $vertices, int $order, Precision $precision = Precision::Double): float
    {
        $box = new \stdClass();
        return self::scalar($precision, 'tetrahedron_gauss', [self::fnN($precision, $f, $box), null, self::vec($precision, $vertices), $order], $box);
    }

    // ---- measured samples ----

    /** Trapezoid rule, equal spacing dx. */
    public static function trapezoid(array $y, float $dx, Precision $precision = Precision::Double): float
    {
        return self::scalar($precision, 'trapezoid', [self::vec($precision, $y), count($y), $dx]);
    }

    /** Trapezoid rule with coordinates x. */
    public static function trapezoidX(array $x, array $y, Precision $precision = Precision::Double): float
    {
        self::sameLength($x, $y);
        return self::scalar($precision, 'trapezoid_x', [self::vec($precision, $x), self::vec($precision, $y), count($x)]);
    }

    /** Simpson rule, equal spacing dx (scipy even-count correction). */
    public static function simpson(array $y, float $dx, Precision $precision = Precision::Double): float
    {
        return self::scalar($precision, 'simpson', [self::vec($precision, $y), count($y), $dx]);
    }

    /** Simpson rule with coordinates x. */
    public static function simpsonX(array $x, array $y, Precision $precision = Precision::Double): float
    {
        self::sameLength($x, $y);
        return self::scalar($precision, 'simpson_x', [self::vec($precision, $x), self::vec($precision, $y), count($x)]);
    }

    /** Weight of each value in the trapezoid area. */
    public static function weightsTrapezoidX(array $x, Precision $precision = Precision::Double): array
    {
        return self::buffer($precision, 'weights_trapezoid_x', count($x), [self::vec($precision, $x), count($x)]);
    }

    /** Running trapezoid integral with coordinates x. */
    public static function cumulativeTrapezoidX(array $x, array $y, Precision $precision = Precision::Double): array
    {
        self::sameLength($x, $y);
        return self::buffer($precision, 'cumulative_trapezoid_x', count($x), [self::vec($precision, $x), self::vec($precision, $y), count($x)]);
    }

    /** Running trapezoid integral, equal spacing dx. */
    public static function cumulativeTrapezoid(array $y, float $dx, Precision $precision = Precision::Double): array
    {
        return self::buffer($precision, 'cumulative_trapezoid', count($y), [self::vec($precision, $y), count($y), $dx]);
    }

    /** Weight of each value in Simpson's rule. */
    public static function weightsSimpsonX(array $x, Precision $precision = Precision::Double): array
    {
        return self::buffer($precision, 'weights_simpson_x', count($x), [self::vec($precision, $x), count($x)]);
    }

    /** Running Simpson integral with coordinates x. */
    public static function cumulativeSimpsonX(array $x, array $y, Precision $precision = Precision::Double): array
    {
        self::sameLength($x, $y);
        return self::buffer($precision, 'cumulative_simpson_x', count($x), [self::vec($precision, $x), self::vec($precision, $y), count($x)]);
    }

    /** Weights for the area between the limits a and b. */
    public static function weightsBetween(array $x, float $a, float $b, Precision $precision = Precision::Double): array
    {
        return self::buffer($precision, 'weights_between', count($x), [self::vec($precision, $x), count($x), $a, $b]);
    }

    /** Trapezoid area and its uncertainty; uY holds the uncertainty of each y. */
    public static function trapezoidXU(array $x, array $y, array $uY, Precision $precision = Precision::Double): Uncertain
    {
        self::sameLength($x, $y, $uY);
        return self::uncertain($precision, 'trapezoid_x_u', [self::vec($precision, $x), self::vec($precision, $y), self::vec($precision, $uY), count($x)]);
    }

    /** Simpson area and its uncertainty. */
    public static function simpsonXU(array $x, array $y, array $uY, Precision $precision = Precision::Double): Uncertain
    {
        self::sameLength($x, $y, $uY);
        $work = self::vec($precision, array_fill(0, count($x), 0.0));
        return self::uncertain($precision, 'simpson_x_u', [self::vec($precision, $x), self::vec($precision, $y), self::vec($precision, $uY), count($x), $work]);
    }

    /** Weighted integral; cov holds n * n values, row by row. */
    public static function integralUCov(array $weights, array $y, array $cov, Precision $precision = Precision::Double): Uncertain
    {
        self::sameLength($weights, $y);
        return self::uncertain($precision, 'integral_u_cov', [self::vec($precision, $weights), self::vec($precision, $y), self::vec($precision, $cov), count($y)]);
    }

    /** Weighted integral with one common uncertainty uCommon. */
    public static function integralUWithCommon(array $weights, array $y, array $uY, float $uCommon, Precision $precision = Precision::Double): Uncertain
    {
        self::sameLength($weights, $y, $uY);
        return self::uncertain($precision, 'integral_u_with_common', [self::vec($precision, $weights), self::vec($precision, $y), self::vec($precision, $uY), count($y), $uCommon]);
    }

    /** Trapezoid area with uncertain x and y. */
    public static function trapezoidXyU(array $x, array $uX, array $y, array $uY, Precision $precision = Precision::Double): Uncertain
    {
        self::sameLength($x, $uX, $y, $uY);
        return self::uncertain($precision, 'trapezoid_xy_u', [self::vec($precision, $x), self::vec($precision, $uX), self::vec($precision, $y), self::vec($precision, $uY), count($x)]);
    }

    /** Area of a peak above a straight baseline. */
    public static function peakAreaWithBaseline(array $x, array $y, array $uY, int $iStart, int $iEnd, int $nBase, Precision $precision = Precision::Double): Uncertain
    {
        self::sameLength($x, $y, $uY);
        return self::uncertain($precision, 'peak_area_with_baseline', [self::vec($precision, $x), self::vec($precision, $y), self::vec($precision, $uY), count($x), $iStart, $iEnd, $nBase]);
    }

    /** Wynn epsilon limit of a sequence of terms. */
    public static function epsilonLimit(array $terms, Precision $precision = Precision::Double): Extrapolation
    {
        $out = Loader::ffi()->new('rm_quad_extrapolation' . $precision->suffix());
        self::exec($precision, 'epsilon_limit', [self::vec($precision, $terms), count($terms), FFI::addr($out)]);
        return new Extrapolation((float) $out->value, (float) $out->abserr);
    }

    // ---- information ----

    /** Number of supported Gauss-Legendre orders. */
    public static function gaussLegendreOrderCount(): int
    {
        return (int) Loader::ffi()->rm_quad_gauss_legendre_order_count();
    }

    /** One supported Gauss-Legendre order; 0 for a bad index. */
    public static function gaussLegendreOrder(int $index): int
    {
        return (int) Loader::ffi()->rm_quad_gauss_legendre_order($index);
    }

    /** Number of points of a Gauss-Kronrod pair (1 to 6); 0 for a bad pair. */
    public static function pairPoints(int $pair): int
    {
        return (int) Loader::ffi()->rm_quad_pair_points($pair);
    }

    /** Version of the C library. */
    public static function version(): string
    {
        return (string) Loader::ffi()->rm_quad_version();
    }

    /** Name of an encoded error. */
    public static function codeName(int $code): string
    {
        return (string) Loader::ffi()->rm_quad_code_name($code);
    }

    /** Kind of an encoded error. */
    public static function errorKind(int $code): ErrorKind
    {
        return ErrorKind::ofCode((int) Loader::ffi()->rm_quad_error_kind($code));
    }

    /** Name of the kind of an encoded error. */
    public static function errorKindName(int $code): string
    {
        return (string) Loader::ffi()->rm_quad_error_kind_name($code);
    }

    /** Name of an integral status. */
    public static function statusName(int $status): string
    {
        return (string) Loader::ffi()->rm_quad_status_name($status);
    }

    // ---- private helpers ----

    private static function sameLength(array ...$arrays): void
    {
        foreach ($arrays as $array) {
            if (count($array) !== count($arrays[0])) {
                throw new \InvalidArgumentException('arrays must have the same length');
            }
        }
    }

    /** A C array of the precision; null for an empty array (the C library allows null with n == 0). */
    private static function vec(Precision $p, array $values): ?CData
    {
        if ($values === []) {
            return null;
        }
        $array = Loader::ffi()->new($p->ctype() . '[' . count($values) . ']');
        $i = 0;
        foreach ($values as $value) {
            $array[$i++] = (float) $value;
        }
        return $array;
    }

    /** The C callback for one variable. An exception is kept in $box and the solve stops with NAN. */
    private static function fn(Precision $p, callable $f, \stdClass $box): \Closure
    {
        $box->error = null;
        return static function ($x) use ($f, $box): float {
            try {
                return (float) $f((float) $x);
            } catch (\Throwable $error) {
                $box->error ??= $error;
                return NAN;
            }
        };
    }

    /** The C callback for several variables; the callable gets an array of floats. */
    private static function fnN(Precision $p, callable $f, \stdClass $box): \Closure
    {
        $box->error = null;
        return static function ($x, $n) use ($f, $box): float {
            try {
                $point = [];
                for ($i = 0; $i < (int) $n; $i++) {
                    $point[] = (float) $x[$i];
                }
                return (float) $f($point);
            } catch (\Throwable $error) {
                $box->error ??= $error;
                return NAN;
            }
        };
    }

    /** Call a C function; add the error detail; throw the error of the callable, else the library error. */
    private static function exec(Precision $p, string $c, array $args, ?\stdClass $box = null): void
    {
        $ffi = Loader::ffi();
        $detail = $ffi->new('rm_quad_error_detail');
        $args[] = FFI::addr($detail);
        $name = 'rm_quad_' . $c . $p->suffix();
        $code = (int) $ffi->$name(...$args);
        if ($box !== null && $box->error !== null) {
            throw $box->error;
        }
        if ($code !== 0) {
            throw QuadException::fromDetail($code, $detail);
        }
    }

    private static function options(Precision $p, ?Options $options): CData
    {
        $options ??= Options::default($p);
        $o = Loader::ffi()->new('rm_quad_options' . $p->suffix());
        $o->epsabs = $options->epsabs;
        $o->epsrel = $options->epsrel;
        $o->max_evaluations = $options->maxEvaluations;
        return $o;
    }

    private static function integral(CData $out): Integral
    {
        $status = (int) $out->status;
        return new Integral((float) $out->value, (float) $out->abserr, (int) $out->evaluations, (int) $out->steps, $status, self::statusName($status));
    }

    /** An adaptive rule: f, ctx, $middle..., options, out. */
    private static function adaptive(Precision $p, string $c, callable $f, array $middle, ?Options $options): Integral
    {
        $box = new \stdClass();
        $o = self::options($p, $options);
        $out = Loader::ffi()->new('rm_quad_integral' . $p->suffix());
        self::exec($p, $c, [self::fn($p, $f, $box), null, ...$middle, FFI::addr($o), FFI::addr($out)], $box);
        return self::integral($out);
    }

    /** A call that writes one number. */
    private static function scalar(Precision $p, string $c, array $args, ?\stdClass $box = null): float
    {
        $out = Loader::ffi()->new($p->ctype());
        $args[] = FFI::addr($out);
        self::exec($p, $c, $args, $box);
        return (float) $out->cdata;
    }

    /** A call that fills n numbers. */
    private static function buffer(Precision $p, string $c, int $n, array $args): array
    {
        $buf = self::vec($p, array_fill(0, $n, 0.0));
        $args[] = $buf;
        self::exec($p, $c, $args);
        $values = [];
        for ($i = 0; $i < $n; $i++) {
            $values[] = (float) $buf[$i];
        }
        return $values;
    }

    /** A call that writes a value and its uncertainty. */
    private static function uncertain(Precision $p, string $c, array $args): Uncertain
    {
        $out = Loader::ffi()->new('rm_quad_uncertain' . $p->suffix());
        $args[] = FFI::addr($out);
        self::exec($p, $c, $args);
        return new Uncertain((float) $out->value, (float) $out->uncertainty);
    }
}
