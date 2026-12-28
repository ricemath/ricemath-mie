<?php

declare(strict_types=1);

// Coverage: each C function of the headers has a call in the wrapper, or a reason in the tsv file.
require __DIR__ . '/support.php';

/** Give the names that have no call in the source and no reason. */
function uncovered(array $names, string $source, array $omitted): array
{
    $missing = [];
    foreach ($names as $name) {
        $called = preg_match('/->' . preg_quote($name, '/') . '\(/', $source) === 1;
        if (!$called && !isset($omitted[$name])) {
            $missing[] = $name;
        }
    }
    return $missing;
}

$names = header_functions();
check($names !== [], 'no function found in the C headers');
$source = package_source();
$omitted = omissions();
$missing = uncovered($names, $source, $omitted);
check($missing === [], 'no PHP call and no line in not-in-this-package.tsv for: ' . implode(', ', $missing));

// The check itself: a function with no call and no reason is found and named.
$probe = uncovered([...$names, 'rm_mie_probe_without_wrapper'], $source, $omitted);
check($probe === ['rm_mie_probe_without_wrapper'], 'the coverage check does not name a missing function');
check(uncovered(['rm_mie_probe_without_wrapper'], $source, ['rm_mie_probe_without_wrapper' => 'reason']) === [], 'a reason does not count');

// Each line of the omission file names a function of the headers and has a reason.
foreach ($omitted as $name => $reason) {
    check(in_array($name, $names, true), "not-in-this-package.tsv names an unknown function {$name}");
    check(trim($reason) !== '', "no reason for {$name}");
}

// The page has the PHP method of each wrapped function, or the line of its omission.
$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
foreach ($names as $name) {
    if (isset($omitted[$name])) {
        continue;
    }
    $base = substr($name, strlen('rm_mie_'));
    $suffix = '';
    foreach (['_f32_u' => 'F32U', '_u' => 'U', '_propagate' => 'Propagate', '_f32' => 'F32'] as $tail => $form) {
        if (str_ends_with($base, $tail)) {
            $base = substr($base, 0, -strlen($tail));
            $suffix = $form;
            break;
        }
    }
    $method = camel($base) . $suffix;
    check(str_contains($page, "`{$method}`"), "the page has no line for {$method}");
}
echo 'coverage: ' . count($names) . ' C functions have a wrapper call or a reason, and a line on the page' . "\n";
