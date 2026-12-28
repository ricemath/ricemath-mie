<?php

declare(strict_types=1);

// Page: run each complete example of php/README.md and compare its output with the printed output.
require __DIR__ . '/support.php';

$root = dirname(__DIR__, 2);
$page = (string) file_get_contents($root . '/php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says in preparation');
check(str_contains($page, '## Release notes') && str_contains($page, '<!-- user-page -->'), 'page structure');
preg_match_all('/```php\n(.*?)```/s', $page, $programs);
preg_match_all('/```text\n(.*?)```/s', $page, $outputs);
check(count($programs[1]) >= 2 && count($programs[1]) === count($outputs[1]), 'each program needs an output block');

$directory = $root . '/target/php/page';
if (!is_dir($directory)) {
    mkdir($directory, 0o777, true);
}
$library = (string) getenv('RICEMATH_MIE_LIB');
foreach ($programs[1] as $index => $source) {
    $line = "require __DIR__ . '/vendor/autoload.php';";
    check(str_contains($source, $line), "example {$index} has no autoload line");
    $file = "{$directory}/example{$index}.php";
    file_put_contents($file, str_replace($line, "require '{$root}/php/autoload.php';", $source));
    $command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 -d display_errors=stderr '
        . escapeshellarg($file) . ' 2>&1';
    $env = ['RICEMATH_MIE_LIB' => $library, 'PATH' => (string) getenv('PATH')];
    $process = proc_open($command, [1 => ['pipe', 'w']], $pipes, null, $env);
    check(is_resource($process), 'cannot run the example');
    $output = (string) stream_get_contents($pipes[1]);
    $status = proc_close($process);
    check($status === 0 && $output === $outputs[1][$index], "example {$index} output:\n{$output}");
}
echo 'page examples: OK (' . count($programs[1]) . ")\n";
