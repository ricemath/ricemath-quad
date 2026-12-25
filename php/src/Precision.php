<?php

declare(strict_types=1);

namespace RiceMath\Quad;

/** The precision of a call: C `double` or C `float`. */
enum Precision
{
    case Double;
    case Single;

    /** The C type name. */
    public function ctype(): string
    {
        return $this === self::Double ? 'double' : 'float';
    }

    /** The suffix of the C function name. */
    public function suffix(): string
    {
        return $this === self::Double ? '' : '_f32';
    }
}
