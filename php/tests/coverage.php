<?php

declare(strict_types=1);

// Given the C headers, when the names are read, then each function has a PHP call or a reason.

require __DIR__ . '/bootstrap.php';

use RiceMath\Nbody\NBody;

function camelName(string $name): string
{
    $parts = explode('_', substr($name, strlen('rm_nbody_')));
    return $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
}

$names = [];
foreach (glob(repoRoot() . '/capi/include/*.h') as $header) {
    $text = preg_replace('#/\*.*?\*/#s', '', (string) file_get_contents($header));
    preg_match_all('/\b(rm_nbody_\w+)\s*\([^;{]*\)\s*;/', $text, $found);
    foreach ($found[1] as $name) {
        $names[$name] = true;
    }
}
check($names !== [], 'no function name was found in the C headers');

$reasons = [];
$file = __DIR__ . '/../not-in-this-package.tsv';
foreach (file($file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line !== '' && $line[0] !== '#') {
        [$function, $reason] = explode("\t", $line, 2) + [1 => ''];
        check($reason !== '', "$file: no reason for $function");
        $reasons[$function] = $reason;
    }
}

$missing = [];
foreach (array_keys($names) as $name) {
    if (!method_exists(NBody::class, camelName($name)) && !isset($reasons[$name])) {
        $missing[] = $name;
    }
}
check($missing === [], 'no PHP call and no reason for: ' . implode(', ', $missing));
foreach (array_keys($reasons) as $function) {
    check(isset($names[$function]), "$function is in not-in-this-package.tsv but not in the headers");
}
echo 'coverage: PASS (', count($names), ' C functions, ', count($reasons), " with a reason)\n";
