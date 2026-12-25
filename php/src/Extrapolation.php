<?php

declare(strict_types=1);

namespace RiceMath\Quad;

/** Limit of a sequence and its error estimate. */
final readonly class Extrapolation
{
    public function __construct(
        public float $value,
        public float $abserr,
    ) {
    }
}
