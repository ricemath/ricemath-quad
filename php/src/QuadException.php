<?php

declare(strict_types=1);

namespace RiceMath\Quad;

use FFI\CData;

/** The one exception of the package. It has the kind and the fields of the C error detail. */
final class QuadException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int $errorCode = 0,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        $text = $kind->name . ($field !== '' ? " ($field)" : '') . ($reason !== '' ? ": $reason" : '');
        parent::__construct($text, $errorCode);
    }

    /** Build the exception from a return code and a filled `rm_quad_error_detail`. */
    public static function fromDetail(int $code, CData $detail): self
    {
        return new self(
            ErrorKind::ofCode($code),
            \FFI::string($detail->field),
            \FFI::string($detail->reason),
            $code,
            (int) $detail->set,
            (int) $detail->expected,
            (int) $detail->found,
            (int) $detail->index,
            (float) $detail->expected_value,
            (float) $detail->found_value,
        );
    }
}
