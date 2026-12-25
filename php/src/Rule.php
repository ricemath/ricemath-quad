<?php

declare(strict_types=1);

namespace RiceMath\Quad;

/** Result of one Gauss-Kronrod rule. */
final readonly class Rule
{
    public function __construct(
        public float $result,
        public float $abserr,
        public float $resabs,
        public float $resasc,
        public int $evaluations,
    ) {
    }
}
