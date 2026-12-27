<?php

declare(strict_types=1);

namespace RiceMath\Mie;

/** A number with its standard deviation. The standard deviation is zero or more. */
readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }
}
