<?php

declare(strict_types=1);

namespace RiceMath\Quad;

/** Tolerances and budget of an adaptive rule. */
final readonly class Options
{
    public function __construct(
        public float $epsabs,
        public float $epsrel,
        public int $maxEvaluations,
    ) {
    }

    /** The default tolerances of the C library for the precision. */
    public static function default(Precision $precision = Precision::Double): self
    {
        $ffi = Loader::ffi();
        $out = $ffi->new('rm_quad_options' . $precision->suffix());
        $name = 'rm_quad_options_default' . $precision->suffix();
        $code = $ffi->$name(\FFI::addr($out));
        if ($code !== 0) {
            throw new QuadException(ErrorKind::ofCode($code), '', 'options_default', $code);
        }
        return new self((float) $out->epsabs, (float) $out->epsrel, (int) $out->max_evaluations);
    }
}
