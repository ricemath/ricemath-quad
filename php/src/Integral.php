<?php

declare(strict_types=1);

namespace RiceMath\Quad;

/** Result of an adaptive rule. Read status as well as abserr: 0 means converged. */
final readonly class Integral
{
    public function __construct(
        public float $value,
        public float $abserr,
        public int $evaluations,
        public int $steps,
        public int $status,
        public string $statusName,
    ) {
    }
}
