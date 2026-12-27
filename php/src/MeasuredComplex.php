<?php

declare(strict_types=1);

namespace RiceMath\Mie;

/** A complex number with a standard deviation for each part. */
readonly class MeasuredComplex
{
    public function __construct(public Measured $re, public Measured $im)
    {
    }
}
