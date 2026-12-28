<?php

declare(strict_types=1);

namespace RiceMath\Mie;

/** The one exception of the package. It has the fields of the C error detail. */
final class MieException extends \RuntimeException
{
    /** Bit of `set`: `expected` is valid. */
    public const SET_EXPECTED = 1;
    /** Bit of `set`: `found` is valid. */
    public const SET_FOUND = 2;
    /** Bit of `set`: `index` is valid. */
    public const SET_INDEX = 4;
    /** Bit of `set`: `expectedValue` is valid. */
    public const SET_EXPECTED_VALUE = 8;
    /** Bit of `set`: `foundValue` is valid. */
    public const SET_FOUND_VALUE = 16;

    public function __construct(
        public readonly ErrorKind $kind,
        public readonly int $status = 0,
        public readonly int $position = -1,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        $where = $field === '' ? '' : " in '{$field}'";
        parent::__construct("{$kind->name}{$where}: {$reason}");
    }
}
