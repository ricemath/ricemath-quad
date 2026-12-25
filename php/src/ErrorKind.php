<?php

declare(strict_types=1);

namespace RiceMath\Quad;

/** The kind of an error. The numbers are the kinds of the C library; `Library` is the loader. */
enum ErrorKind: int
{
    case NonFiniteValue = 2;
    case InvalidInput = 3;
    case NullPointer = 5;
    case Panic = 6;
    case UnknownError = 7;
    case Library = 100;

    /** The kind of an encoded return code (code & 255); an unknown kind gives `UnknownError`. */
    public static function ofCode(int $code): self
    {
        return self::tryFrom($code & 255) ?? self::UnknownError;
    }
}
