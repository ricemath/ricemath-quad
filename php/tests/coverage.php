<?php

declare(strict_types=1);

// Each function of the C header has a PHP call here, or a line for PHP in docs/language-coverage.md.
require __DIR__ . '/bootstrap.php';

use RiceMath\Quad\Options;
use RiceMath\Quad\Precision;
use RiceMath\Quad\Quad;

$f = static fn (float $x): float => $x * $x;
$decay = static fn (float $x): float => exp(-$x);
$gauss = static fn (float $x): float => exp(-$x * $x);
$one = static fn (float $x): float => 1.0;
$over = static fn (float $x): float => 1.0 / (1.0 + $x);
$xy = static fn (array $p): float => $p[0] * $p[1];
$x = [0.0, 1.0, 2.5, 3.0, 4.0, 5.0, 6.0, 7.0];
$y = [1.0, 2.0, 1.5, 3.0, 2.0, 4.0, 3.5, 1.0];
$u = array_fill(0, 8, 0.1);
$tri = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0];
$tet = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
$cov = array_fill(0, 64, 0.0);
for ($i = 0; $i < 8; $i++) {
    $cov[$i * 9] = 0.01;
}
$terms = [1.0, 0.5, 0.8333333333333333, 0.5833333333333333, 0.7833333333333333, 0.6166666666666666, 0.7595238095238095];

/** One PHP call for each base name of the C functions. */
$calls = [
    'gauss_legendre' => static fn (Precision $p) => Quad::gaussLegendre($f, 0.0, 1.0, 5, $p),
    'gauss_kronrod' => static fn (Precision $p) => Quad::gaussKronrod($f, 0.0, 1.0, 2, $p)->result,
    'qag' => static fn (Precision $p) => Quad::qag($f, 0.0, 1.0, 2, 50, null, $p)->value,
    'qags' => static fn (Precision $p) => Quad::qags($f, 0.0, 1.0, 50, null, $p)->value,
    'qagi' => static fn (Precision $p) => Quad::qagi($decay, 0.0, INF, 50, null, $p)->value,
    'cauchy_pv' => static fn (Precision $p) => Quad::cauchyPv($one, -1.0, 2.0, 0.5, 50, null, $p)->value,
    'cauchy_pv_infinite' => static fn (Precision $p) => Quad::cauchyPvInfinite($gauss, 0.0, 50, null, $p)->value,
    'qagp' => static fn (Precision $p) => Quad::qagp($f, 0.0, 1.0, [0.3, 0.6], 50, null, $p)->value,
    'tanh_sinh' => static fn (Precision $p) => Quad::tanhSinh($f, 0.0, 1.0, null, $p)->value,
    'exp_sinh' => static fn (Precision $p) => Quad::expSinh($decay, 0.0, INF, null, $p)->value,
    'sinh_sinh' => static fn (Precision $p) => Quad::sinhSinh($gauss, null, $p)->value,
    'romberg' => static fn (Precision $p) => Quad::romberg($f, 0.0, 1.0, null, $p)->value,
    'adaptive_simpson' => static fn (Precision $p) => Quad::adaptiveSimpson($f, 0.0, 1.0, null, $p)->value,
    'ooura_sin' => static fn (Precision $p) => Quad::oouraSin($over, 1.0, null, $p)->value,
    'ooura_cos' => static fn (Precision $p) => Quad::oouraCos($over, 1.0, null, $p)->value,
    'filon_sin' => static fn (Precision $p) => Quad::filonSin($f, 0.0, 1.0, 10.0, null, $p)->value,
    'filon_cos' => static fn (Precision $p) => Quad::filonCos($f, 0.0, 1.0, 10.0, null, $p)->value,
    'cubature' => static fn (Precision $p) => Quad::cubature($xy, [0.0, 0.0], [1.0, 1.0], 50, null, $p)->value,
    'triangle_sym2' => static fn (Precision $p) => Quad::triangleSym2($xy, $tri, $p),
    'tetrahedron_sym2' => static fn (Precision $p) => Quad::tetrahedronSym2(static fn (array $q): float => $q[0] + $q[1] + $q[2], $tet, $p),
    'triangle_gauss' => static fn (Precision $p) => Quad::triangleGauss($xy, $tri, 3, $p),
    'tetrahedron_gauss' => static fn (Precision $p) => Quad::tetrahedronGauss(static fn (array $q): float => $q[0] + $q[1] + $q[2], $tet, 3, $p),
    'trapezoid' => static fn (Precision $p) => Quad::trapezoid($y, 0.5, $p),
    'trapezoid_x' => static fn (Precision $p) => Quad::trapezoidX($x, $y, $p),
    'simpson' => static fn (Precision $p) => Quad::simpson($y, 0.5, $p),
    'simpson_x' => static fn (Precision $p) => Quad::simpsonX($x, $y, $p),
    'weights_trapezoid_x' => static fn (Precision $p) => array_sum(Quad::weightsTrapezoidX($x, $p)),
    'cumulative_trapezoid_x' => static fn (Precision $p) => lastOf(Quad::cumulativeTrapezoidX($x, $y, $p)),
    'cumulative_trapezoid' => static fn (Precision $p) => lastOf(Quad::cumulativeTrapezoid($y, 0.5, $p)),
    'weights_simpson_x' => static fn (Precision $p) => array_sum(Quad::weightsSimpsonX($x, $p)),
    'cumulative_simpson_x' => static fn (Precision $p) => lastOf(Quad::cumulativeSimpsonX($x, $y, $p)),
    'weights_between' => static fn (Precision $p) => array_sum(Quad::weightsBetween($x, 0.5, 5.5, $p)),
    'trapezoid_x_u' => static fn (Precision $p) => Quad::trapezoidXU($x, $y, $u, $p)->value,
    'simpson_x_u' => static fn (Precision $p) => Quad::simpsonXU($x, $y, $u, $p)->value,
    'integral_u_cov' => static fn (Precision $p) => Quad::integralUCov($x, $y, $cov, $p)->value,
    'integral_u_with_common' => static fn (Precision $p) => Quad::integralUWithCommon($x, $y, $u, 0.05, $p)->value,
    'trapezoid_xy_u' => static fn (Precision $p) => Quad::trapezoidXyU($x, $u, $y, $u, $p)->value,
    'peak_area_with_baseline' => static fn (Precision $p) => Quad::peakAreaWithBaseline($x, $y, $u, 2, 5, 2, $p)->value,
    'epsilon_limit' => static fn (Precision $p) => Quad::epsilonLimit($terms, $p)->value,
    'options_default' => static fn (Precision $p) => Options::default($p)->epsrel,
    'gauss_legendre_order_count' => static fn (Precision $p) => Quad::gaussLegendreOrderCount(),
    'gauss_legendre_order' => static fn (Precision $p) => Quad::gaussLegendreOrder(0),
    'pair_points' => static fn (Precision $p) => Quad::pairPoints(2),
    'code_name' => static fn (Precision $p) => Quad::codeName(3) === '' ? null : 1,
    'error_kind' => static fn (Precision $p) => Quad::errorKind(3)->value,
    'error_kind_name' => static fn (Precision $p) => Quad::errorKindName(3) === '' ? null : 1,
    'status_name' => static fn (Precision $p) => Quad::statusName(0) === '' ? null : 1,
    'version' => static fn (Precision $p) => Quad::version() === '' ? null : 1,
];

// Lines of docs/language-coverage.md for PHP: | PHP | rm_quad_name | reason |
$excused = [];
foreach (file(repoRoot() . '/docs/language-coverage.md', FILE_IGNORE_NEW_LINES) as $line) {
    $cells = array_map('trim', explode('|', trim($line, " |\t")));
    if (count($cells) === 3 && $cells[0] === 'PHP' && $cells[2] !== '') {
        $excused[$cells[1]] = $cells[2];
    }
}

$names = headerFunctions();
$called = 0;
foreach ($names as $cName) {
    [$base, $single] = splitName($cName);
    if (isset($calls[$base])) {
        $value = $calls[$base]($single ? Precision::Single : Precision::Double);
        check(is_int($value) || (is_float($value) && is_finite($value)), "$cName: call gave $value");
        $called++;
    } else {
        check(isset($excused[$cName]), "$cName has no PHP call and no line in docs/language-coverage.md");
    }
}
check($called > 0, 'no PHP call was made');
check(count($names) === count(array_unique($names)), 'a function name is twice in the header');
fwrite(STDOUT, 'PHP coverage OK: ' . count($names) . ' header functions, ' . $called . " called, " . (count($names) - $called) . " with a named reason\n");
