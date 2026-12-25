<?php

declare(strict_types=1);

namespace RiceMath\Quad;

/** A value and its standard uncertainty. */
final readonly class Uncertain
{
    public function __construct(
        public float $value,
        public float $uncertainty,
    ) {
    }
}
