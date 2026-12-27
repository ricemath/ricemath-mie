<?php

declare(strict_types=1);

// Shared helpers of the plain test programs. Any PHP message is a failure.
require_once dirname(__DIR__) . '/autoload.php';

set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    fwrite(STDERR, "FAIL: PHP message ({$level}) {$message} at {$file}:{$line}\n");
    exit(1);
});

/** Fail the program with exit code 1 when the condition is false. */
function check(bool $condition, string $message): void
{
    if (!$condition) {
        fwrite(STDERR, "FAIL: {$message}\n");
        exit(1);
    }
}

/** Turn a snake_case name into the lowerCamelCase of the PHP method. */
function camel(string $name): string
{
    $parts = explode('_', $name);
    return array_shift($parts) . implode('', array_map('ucfirst', $parts));
}

/** Read the names of the C functions of the headers. */
function header_functions(): array
{
    $names = [];
    foreach (['ricemath_mie.h', 'ricemath_mie_uncertain.h'] as $file) {
        $text = (string) file_get_contents(dirname(__DIR__, 2) . '/capi/include/' . $file);
        preg_match_all('/^[\w \*]+?\b(rm_mie_\w+)\(/m', $text, $found);
        array_push($names, ...$found[1]);
    }
    return array_values(array_unique($names));
}

/** Read the functions with a reason in the file of omissions. */
function omissions(): array
{
    $out = [];
    foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line !== '' && $line[0] !== '#') {
            [$name, $reason] = array_pad(explode("\t", $line, 2), 2, '');
            $out[$name] = $reason;
        }
    }
    return $out;
}

/** Read all the PHP source of the package. */
function package_source(): string
{
    $text = '';
    foreach (glob(dirname(__DIR__) . '/src/*.php') ?: [] as $file) {
        $text .= file_get_contents($file);
    }
    return $text;
}
