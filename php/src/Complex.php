<?php

declare(strict_types=1);

namespace RiceMath\Mie;

/** A complex number: real part and imaginary part. */
readonly class Complex
{
    public function __construct(public float $re, public float $im = 0.0)
    {
    }
}
