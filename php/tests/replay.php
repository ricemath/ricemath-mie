<?php

declare(strict_types=1);

// Replay the data of the Java tests: result bits and error kinds (double and float),
// and the uncertainty table (gradients at 1e-9, relative).
require __DIR__ . '/support.php';

use RiceMath\Mie\Coefficients;
use RiceMath\Mie\Complex;
use RiceMath\Mie\ErrorKind;
use RiceMath\Mie\Measured;
use RiceMath\Mie\MeasuredComplex;
use RiceMath\Mie\Mie;
use RiceMath\Mie\MieException;

/** Read 16 hex digits as a double. */
function number(string $hex): float
{
    return unpack('E', (string) hex2bin(str_pad($hex, 16, '0', STR_PAD_LEFT)))[1];
}

/** Compare two doubles by their bits (NaN equals NaN). */
function same_bits(float $a, float $b): bool
{
    return (is_nan($a) && is_nan($b)) || pack('E', $a) === pack('E', $b);
}

/** Build the arguments of a call from the numbers of a replay row. */
function arguments(string $name, array $input, ReflectionMethod $method): array
{
    if (str_starts_with($name, 'mean_')) {
        $n = (int) $input[2];
        return [array_slice($input, 3, $n), array_slice($input, 3 + $n), new Complex($input[0], $input[1])];
    }
    $args = [];
    $at = 0;
    foreach ($method->getParameters() as $parameter) {
        if ((string) $parameter->getType() === Complex::class) {
            $args[] = new Complex($input[$at], $input[$at + 1]);
            $at += 2;
        } else {
            $args[] = $input[$at++];
        }
    }
    return $args;
}

/** Flatten a result to the numbers that the row stores. */
function flatten(string $name, string $select, mixed $result): array
{
    if ($result instanceof Coefficients) {
        if ($select === '-') {
            $flat = [(float) $result->n];
            foreach ([$result->a, $result->b] as $list) {
                foreach ($list as $c) {
                    array_push($flat, $c->re, $c->im);
                }
            }
            return $flat;
        }
        [$order, $which] = explode(':', $select);
        $list = in_array($which, ['a', 'c'], true) ? $result->a : $result->b;
        $c = $list[(int) $order - 1];
        return [(float) $result->n, $c->re, $c->im];
    }
    return $result instanceof Complex ? [$result->re, $result->im] : [(float) $result];
}

/** Replay one row; return the name of its function. */
function replay_row(array $row): string
{
    $single = $row[1] === 'f32';
    $name = $row[2];
    $method = new ReflectionMethod(Mie::class, camel($name) . ($single ? 'F32' : ''));
    $input = array_map(number(...), explode(',', $row[4]));
    $code = (int) $row[6];
    try {
        $result = $method->invokeArgs(null, arguments($name, $input, $method));
    } catch (MieException $error) {
        check($code !== 0, 'unexpected native error ' . $error->getMessage());
        check($error->kind === ErrorKind::fromCode($code), 'error kind');
        $position = ($code >> 8) - 1;
        if (str_starts_with($name, 'mean_') && $position >= 0) {
            $position = [0, 2, 4, 5, 7][$position];
        }
        check($error->position === $position, "error position {$error->position}, expected {$position}");
        check($error->field === ($row[8] === '-' ? '' : $row[8]), "error field {$error->field}");
        check($error->reason !== '', 'empty error reason');
        return $name;
    }
    check($code === 0, "missing native error {$code}");
    $actual = flatten($name, $row[5], $result);
    $expected = array_map(number(...), explode(',', $row[7]));
    check(count($actual) === count($expected), 'result length');
    foreach ($actual as $i => $value) {
        check(same_bits($value, $expected[$i]), "bits at {$i}: {$value} expected {$expected[$i]}");
    }
    return $name;
}

/** Replay one stream of rows; return the number of rows and the functions. */
function replay_stream(string $file): array
{
    $count = 0;
    $end = false;
    $functions = [];
    foreach (file($file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        check(!$end, 'record after END');
        if (str_starts_with($line, 'END ')) {
            check($count === (int) substr($line, 4), 'END count');
            $end = true;
            continue;
        }
        $row = explode("\t", $line);
        check(count($row) === 9 && $row[0] === 'R', 'invalid replay record');
        $functions[replay_row($row)] = true;
        $count++;
    }
    check($end && $count > 0, 'incomplete replay stream');
    echo "replay: {$count} rows, " . count($functions) . " functions, identical result bits and errors ({$file})\n";
    return $functions;
}

/** Call the measured form of a function with the values of a row (u = 1 percent of the value). */
function measured_call(string $name, array $v, array $u, bool $single): array
{
    $m = array_map(static fn (float $x, float $s): Measured => new Measured($x, $s), $v, $u);
    $complex = static fn (int $at): MeasuredComplex => new MeasuredComplex($m[$at], $m[$at + 1]);
    $base = preg_replace('/_(re|im)$/', '', $name);
    $method = new ReflectionMethod(Mie::class, camel($base) . ($single ? 'F32U' : 'U'));
    $args = [];
    $at = 0;
    foreach ($method->getParameters() as $parameter) {
        if ((string) $parameter->getType() === MeasuredComplex::class) {
            $args[] = $complex($at);
            $at += 2;
        } else {
            $args[] = $m[$at++];
        }
    }
    $result = $method->invokeArgs(null, $args);
    return $result instanceof RiceMath\Mie\MeasuredComplexResult ? [$result->re, $result->im] : [$result];
}

/** Call the propagate form. */
function propagate_call(string $name, array $v, array $u): array
{
    $base = preg_replace('/_(re|im)$/', '', $name);
    return Mie::{camel($base) . 'Propagate'}($v, $u);
}

/** Replay the uncertainty table. */
function replay_uncertain(string $file): int
{
    $rows = 0;
    foreach (file($file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line === '' || $line[0] === '#') {
            continue;
        }
        $f = explode("\t", $line);
        $v = array_map('floatval', explode(';', $f[1]));
        $index = (int) $f[2];
        $want = (float) $f[3];
        $u = array_map(static fn (float $x): float => 0.01 * abs($x), $v);
        $row = str_ends_with($f[0], '_im') ? 1 : 0;
        $p = propagate_call($f[0], $v, $u)[$row];
        check($p->isAvailable(), "{$line} available");
        check(abs($p->gradient[$index] - $want) <= 1e-9 * max(abs($want), 1e-12), "{$line} gradient {$p->gradient[$index]}");
        $var = 0.0;
        foreach ($p->gradient as $i => $g) {
            $var += $g * $g * $u[$i] * $u[$i];
        }
        check(abs($p->stdDev - sqrt($var)) <= 1e-9 * max(sqrt($var), 1e-300), "{$line} stdDev {$p->stdDev}");
        check(is_finite($p->value), "{$line} value");
        foreach ([false, true] as $single) {
            $m = measured_call($f[0], $v, $u, $single)[$row];
            $tolerance = $single ? 1e-3 : 1e-9;
            check(abs($m->value - $p->value) <= $tolerance * max(abs($p->value), 1e-6), "{$line} U value ({$m->value})");
            check(abs($m->stdDev - $p->stdDev) <= $tolerance * max($p->stdDev, 1e-6), "{$line} U stdDev ({$m->stdDev})");
        }
        $rows++;
    }
    return $rows;
}

$start = microtime(true);
$files = array_slice($argv, 1);
check(count($files) === 3, 'usage: replay.php fixture_results.tsv extended_results.tsv uncertain_reference.tsv');
$functions = [];
foreach (array_slice($files, 0, 2) as $file) {
    $functions += replay_stream($file);
}
$rows = replay_uncertain($files[2]);
check($rows > 40, "uncertain rows {$rows}");
echo "replay: {$rows} uncertainty rows agree through the U forms and the propagate forms\n";

// A function that no stream replays is named with its reason; it is not a failure.
$unreplayed = [];
foreach (header_functions() as $cname) {
    $base = preg_replace('/^rm_mie_|(_f32)?(_u|_propagate)?$/', '', $cname);
    $base = (string) preg_replace('/_f32$/', '', preg_replace('/_(u|propagate)$/', '', substr($cname, 7)));
    if (!isset($functions[$base]) && !str_ends_with($cname, '_u') && !str_ends_with($cname, '_propagate')) {
        $unreplayed[$base] = true;
    }
}
foreach (array_keys($unreplayed) as $base) {
    echo "not replayed: {$base}: the replay data has no row for it\n";
}
$seconds = microtime(true) - $start;
check($seconds < 60, 'tests exceeded one minute');
printf("PHP replay tests: OK (%.2f s)\n", $seconds);
