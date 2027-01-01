<?php

declare(strict_types=1);

// Given php/README.md, when the example runs, then its output is the output of the page.

require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents(repoRoot() . '/php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says: in preparation');
check(str_contains($page, '## Release notes'), 'no Release notes');

// The example is the first php block, its output is the first text block after it.
check(preg_match('/```php\n(.*?)```\n(?:.*?)```text\n(.*?)```/s', $page, $m) === 1, 'no example on the page');
[, $code, $want] = $m;

$dir = repoRoot() . '/target/php';
if (!is_dir($dir)) {
    mkdir($dir, 0777, true);
}
$file = "$dir/example.php";
file_put_contents($file, $code);
$cmd = 'cd ' . escapeshellarg(repoRoot()) . ' && ' . escapeshellarg(PHP_BINARY)
    . ' -d ffi.enable=1 -d error_reporting=-1 ' . escapeshellarg($file) . ' 2>&1';
$lines = [];
$status = 0;
exec($cmd, $lines, $status);
$got = implode("\n", $lines) . "\n";
check($status === 0, "the example failed:\n$got");
check($got === $want, "the output of the example differs.\nPage:\n$want\nGot:\n$got");

// Each call of the headers must be on the page; the coverage test names the ones without a call.
preg_match_all('/\brm_nbody_(\w+)\s*\([^;{]*\)\s*;/', (string) preg_replace('#/\*.*?\*/#s', '', implode("\n", array_map('file_get_contents', glob(repoRoot() . '/capi/include/*.h')))), $found);
$excluded = [];
foreach (file(__DIR__ . '/../not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) as $line) {
    if (!str_starts_with($line, '#')) {
        $excluded[explode("\t", $line, 2)[0]] = true;
    }
}
$missing = [];
foreach ($found[1] as $name) {
    if (isset($excluded["rm_nbody_$name"])) {
        continue;
    }
    $parts = explode('_', $name);
    $call = $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
    if (!str_contains($page, "`NBody::$call`")) {
        $missing[] = $call;
    }
}
check($missing === [], 'not in the table of the page: ' . implode(', ', $missing));
echo "page: PASS (the example and its output, the function table)\n";
