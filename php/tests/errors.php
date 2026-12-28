<?php

declare(strict_types=1);

// Errors, notes, input checks and repeated calls. Any PHP message is a failure (see support.php).
require __DIR__ . '/support.php';

use RiceMath\Mie\Complex;
use RiceMath\Mie\ErrorKind;
use RiceMath\Mie\Measured;
use RiceMath\Mie\MeasuredComplex;
use RiceMath\Mie\Mie;
use RiceMath\Mie\MieException;

$start = microtime(true);

try {
    Mie::qExt(0.0, new Complex(1.33, 0.0));
    check(false, 'invalid x accepted');
} catch (MieException $error) {
    check($error->kind === ErrorKind::InvalidInput, 'kind');
    check($error->field === 'x' && $error->position === 0, 'field and position');
    check($error->status === 257 && $error->reason !== '', 'status and reason');
    check(str_contains($error->getMessage(), 'InvalidInput') && str_contains($error->getMessage(), $error->reason), 'message');
}

try {
    Mie::sizeParameter(-1.0, 1.0, 1.0);
    check(false, 'negative radius accepted');
} catch (MieException $error) {
    check($error->field === 'radius', 'radius field');
}

check(Mie::errorKind(257) === ErrorKind::InvalidInput, 'errorKind');
check(Mie::errorKindName(257) === 'invalid_input', 'errorKindName');
check(trim(Mie::version()) !== '', 'version');
check(Mie::qExt(2.0, new Complex(1.5, 0.0)) > 0, 'recovery after an error');
check(Mie::qExtF32(2.0, new Complex(1.5, 0.0)) > 0, 'float form');

// A bad standard deviation is a failure with its own kind.
try {
    Mie::rayleighPhaseU(new Measured(0.5, -1.0));
    check(false, 'negative standard deviation accepted');
} catch (MieException $error) {
    check($error->kind === ErrorKind::BadStdDev && $error->field === 'std_dev', 'bad standard deviation');
}

// A result with a standard deviation and its note.
$near = Mie::rayleighQScaU(new Measured(1.0, 0.01), new MeasuredComplex(new Measured(1.5, 0.01), new Measured(0.0, 0.0)));
check(is_finite($near->value) && $near->stdDev > 0, 'measured result');
check(($near->note === 0) === ($near->noteText === ''), 'note and note text agree');
$edge = Mie::rayleighPhaseU(new Measured(1.0, 0.01));
check($edge->note !== 0 && $edge->noteText !== '', 'near-limit note at mu = 1');
check($edge->isAvailable() && is_finite($edge->value), 'a note keeps a valid result');

// The propagate form: wrong list length, bad correlation matrix.
try {
    Mie::sizeParameterPropagate([0.5, 0.55], [0.01, 0.01]);
    check(false, 'short value list accepted');
} catch (InvalidArgumentException) {
    // Expected.
}
try {
    Mie::sizeParameterPropagate([0.5, 0.55, 1.0], [0.01, 0.01, 0.0], [[1.0, 0.5, 0.0], [0.4, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    check(false, 'correlation matrix that is not symmetric accepted');
} catch (MieException $error) {
    check($error->kind === ErrorKind::BadCorrelation, 'bad correlation kind');
}
$result = Mie::sizeParameterPropagate([0.5, 0.55, 1.0], [0.01, 0.01, 0.0], [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
$same = Mie::sizeParameterPropagate([0.5, 0.55, 1.0], [0.01, 0.01, 0.0]);
check(abs($result[0]->stdDev - $same[0]->stdDev) < 1e-12, 'identity correlation = independent inputs');
check(count($result[0]->gradient) === 3, 'gradient');

// Strict types: a string is not a number.
try {
    Mie::terms('2.0');
    check(false, 'string accepted');
} catch (TypeError) {
    // Expected.
}

// Many calls, with and without errors, keep the same result.
$expected = Mie::qExt(2.0, new Complex(1.5, 0.01));
for ($i = 0; $i < 300; $i++) {
    check(Mie::qExt(2.0, new Complex(1.5, 0.01)) === $expected, 'stable result');
    try {
        Mie::sizeParameter(-1.0, 1.0, 1.0);
    } catch (MieException $error) {
        check($error->field === 'radius', 'repeat');
    }
}

$seconds = microtime(true) - $start;
check($seconds < 60, 'tests exceeded one minute');
printf("errors: OK (%.2f s)\n", $seconds);
