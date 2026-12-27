<?php

declare(strict_types=1);

namespace RiceMath\Mie;

/**
 * A result with its standard deviation and its note.
 *
 * Always read `note`: a note keeps a valid result. `note` is 0 when there is nothing to report.
 * `gradient` holds one partial derivative for each input. It is empty for the `U` forms.
 */
readonly class MeasuredResult
{
    /** @param list<float> $gradient */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note = 0,
        public string $noteText = '',
        public array $gradient = [],
    ) {
    }

    /** Tell whether the value and the standard deviation can be used (they are NaN when not). */
    public function isAvailable(): bool
    {
        return ($this->note & 255) !== 2;
    }
}
