<?php

declare(strict_types=1);

namespace RiceMath\Mie;

/**
 * Helpers of the generated class `Mie`.
 *
 * @internal
 */
final class Support
{
    /** Turn a C string result into a PHP string. */
    public static function text(mixed $value): string
    {
        return is_string($value) ? $value : \FFI::string($value);
    }

    /** Throw the exception of a failed call. */
    public static function check(\FFI $ffi, int $code, \FFI\CData $detail): void
    {
        if ($code === 0) {
            return;
        }
        $d = $detail[0];
        throw new MieException(
            ErrorKind::fromCode($code),
            $code,
            ($code >> 8) - 1,
            \FFI::string($d->field),
            \FFI::string($d->reason),
            (int) $d->set,
            (int) $d->expected,
            (int) $d->found,
            (int) $d->index,
            (float) $d->expected_value,
            (float) $d->found_value,
        );
    }

    /** Make a C complex number. */
    public static function complex(\FFI $ffi, Complex $m, bool $single): \FFI\CData
    {
        $c = $ffi->new($single ? 'rm_mie_complex_f32' : 'rm_mie_complex');
        $c->re = $m->re;
        $c->im = $m->im;
        return $c;
    }

    /** Make a C array of real numbers. */
    public static function reals(\FFI $ffi, array $values, bool $single): \FFI\CData
    {
        $a = $ffi->new(($single ? 'float[' : 'double[') . max(1, count($values)) . ']');
        $i = 0;
        foreach ($values as $value) {
            $a[$i++] = (float) $value;
        }
        return $a;
    }

    /** Give the largest number of a list, or 0 for an empty list. */
    public static function maxOf(array $values): float
    {
        return $values === [] ? 0.0 : (float) max($values);
    }

    /**
     * Make the work buffer for size parameter x. A size parameter that is not valid gives an
     * empty buffer: the called function then reports the fault of x.
     *
     * @return array{0: \FFI\CData, 1: int}
     */
    public static function work(\FFI $ffi, float $x, bool $single): array
    {
        $count = self::termCount($ffi, $x, $single, true);
        $type = $single ? 'rm_mie_complex_f32' : 'rm_mie_complex';
        return [$ffi->new($type . '[' . max(1, $count) . ']'), $count];
    }

    /** Give the number of terms (or the work length) for x; 0 when x is not valid. */
    public static function termCount(\FFI $ffi, float $x, bool $single, bool $work = false): int
    {
        if (!is_finite($x) || $x < 2 ** -20 || $x > 1e4) {
            return 0;
        }
        $out = $ffi->new('size_t[1]');
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $name = 'rm_mie_' . ($work ? 'work_len' : 'terms') . ($single ? '_f32' : '');
        return $ffi->$name($x, $out, $detail) === 0 ? (int) $out[0] : 0;
    }

    /** Read the arrays of a coefficient call. */
    public static function coefficients(int $n, \FFI\CData $a, \FFI\CData $b): Coefficients
    {
        $ra = [];
        $rb = [];
        for ($i = 0; $i < $n; $i++) {
            $ra[] = new Complex((float) $a[$i]->re, (float) $a[$i]->im);
            $rb[] = new Complex((float) $b[$i]->re, (float) $b[$i]->im);
        }
        return new Coefficients($n, $ra, $rb);
    }

    /** Read a C complex result. */
    public static function complexOut(\FFI\CData $c): Complex
    {
        return new Complex((float) $c->re, (float) $c->im);
    }

    /** Make a C measured number. */
    public static function measured(\FFI $ffi, string $type, Measured $m): \FFI\CData
    {
        $c = $ffi->new($type);
        $c->value = $m->value;
        $c->std_dev = $m->stdDev;
        return $c;
    }

    /** Make a C measured complex number. */
    public static function measuredComplex(\FFI $ffi, string $type, MeasuredComplex $m): \FFI\CData
    {
        $c = $ffi->new($type);
        $c->re->value = $m->re->value;
        $c->re->std_dev = $m->re->stdDev;
        $c->im->value = $m->im->value;
        $c->im->std_dev = $m->im->stdDev;
        return $c;
    }

    /** Read a measured result with its note. */
    public static function measuredOut(\FFI\CData $c): MeasuredResult
    {
        $note = (int) $c->note;
        return new MeasuredResult(
            (float) $c->value,
            (float) $c->std_dev,
            $note,
            $note === 0 ? '' : Mie::noteText($note),
        );
    }

    /** Read a measured complex result. */
    public static function measuredComplexOut(\FFI\CData $c): MeasuredComplexResult
    {
        return new MeasuredComplexResult(self::measuredOut($c->re), self::measuredOut($c->im));
    }

    /** Check the input lists of a propagate call. */
    public static function propagateInputs(array $values, array $stdDevs, int $count): void
    {
        if (count($values) !== $count || count($stdDevs) !== $count) {
            throw new \InvalidArgumentException(
                "values and stdDevs must each hold exactly {$count} numbers",
            );
        }
    }

    /**
     * Make the correlation matrix (n x n), or null for independent inputs.
     *
     * @param array<int, mixed>|null $matrix rows of numbers, or a flat list of n * n numbers
     */
    public static function correlation(\FFI $ffi, ?array $matrix, int $n): ?\FFI\CData
    {
        if ($matrix === null) {
            return null;
        }
        $flat = [];
        array_walk_recursive($matrix, static function ($v) use (&$flat): void {
            $flat[] = (float) $v;
        });
        if (count($flat) !== $n * $n) {
            throw new \InvalidArgumentException("correlation must hold {$n} x {$n} numbers");
        }
        return self::reals($ffi, $flat, false);
    }

    /**
     * Read the outputs of a propagate call.
     *
     * @return list<MeasuredResult>
     */
    public static function propagated(
        \FFI\CData $values,
        \FFI\CData $stdDevs,
        \FFI\CData $notes,
        \FFI\CData $grad,
        int $inputs,
    ): array {
        $results = [];
        for ($o = 0; $o < intdiv(\FFI::sizeof($values), 8); $o++) {
            $gradient = [];
            for ($i = 0; $i < $inputs; $i++) {
                $gradient[] = (float) $grad[$o * $inputs + $i];
            }
            $note = (int) $notes[$o];
            $results[] = new MeasuredResult(
                (float) $values[$o],
                (float) $stdDevs[$o],
                $note,
                $note === 0 ? '' : Mie::noteText($note),
                $gradient,
            );
        }
        return $results;
    }
}
