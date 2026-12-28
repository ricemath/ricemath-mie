<?php

declare(strict_types=1);

namespace RiceMath\Mie;

/** A complex result: one measured result for each part. */
readonly class MeasuredComplexResult
{
    public function __construct(public MeasuredResult $re, public MeasuredResult $im)
    {
    }
}
