<?php

declare(strict_types=1);

namespace RiceMath\Mie;

/**
 * The coefficients of the series. `n` is the number of terms written, from order 1.
 * `coefficients` puts a_n in `a` and b_n in `b`; `internalCoefficients` puts c_n in `a` and d_n in `b`.
 */
readonly class Coefficients
{
    /**
     * @param list<Complex> $a
     * @param list<Complex> $b
     */
    public function __construct(public int $n, public array $a, public array $b)
    {
    }
}
