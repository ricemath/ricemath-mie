<?php

declare(strict_types=1);

// Loader: `success` needs a library that loads; `failure` needs an exception that names what was tried.
require __DIR__ . '/support.php';

use RiceMath\Mie\ErrorKind;
use RiceMath\Mie\Library;
use RiceMath\Mie\Mie;
use RiceMath\Mie\MieException;

$mode = $argv[1] ?? '';
$places = Library::candidates();
check(end($places) === Library::fileName(), 'the system search is the last place');
check(in_array(dirname(__DIR__) . '/lib/' . Library::fileName(), $places, true), 'php/lib is a place');
$env = getenv('RICEMATH_MIE_LIB');
if (is_string($env) && $env !== '') {
    check($places[0] === $env, 'RICEMATH_MIE_LIB is the first place');
}

if ($mode === 'success') {
    check(trim(Mie::version()) !== '', 'version after loading');
    echo "loader success: OK\n";
} elseif ($mode === 'failure') {
    try {
        Mie::version();
        check(false, 'the library loaded');
    } catch (MieException $error) {
        check($error->kind === ErrorKind::LoadFailed, 'load failure kind');
        foreach ([$env, dirname(__DIR__) . '/lib/' . Library::fileName(), 'RICEMATH_MIE_LIB'] as $name) {
            check(is_string($name) && str_contains($error->reason, $name), "the message does not name {$name}");
        }
    }
    echo "loader failure: OK\n";
} else {
    check(false, 'usage: loader.php success|failure');
}
