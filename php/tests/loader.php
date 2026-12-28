<?php

declare(strict_types=1);

// Given the loader order, when the library is missing, then the exception names what was tried.

require __DIR__ . '/bootstrap.php';

use RiceMath\Nbody\ErrorKind;
use RiceMath\Nbody\Library;
use RiceMath\Nbody\NBody;
use RiceMath\Nbody\NbodyException;

$good = getenv('RICEMATH_NBODY_LIB');
check(is_string($good) && is_file($good), 'RICEMATH_NBODY_LIB must name the built library');

$list = Library::candidates();
check($list[0] === $good, 'the variable RICEMATH_NBODY_LIB is tried first');
check(str_ends_with($list[1], '/lib/' . Library::fileName()), 'php/lib/ is tried second');
check($list[2] === Library::fileName(), 'the system search is tried last');

if (($argv[1] ?? '') === 'missing') {
    // The child process: the variable names a file that does not exist.
    try {
        NBody::version();
        check(false, 'the call must fail');
    } catch (NbodyException $e) {
        check($e->kind === ErrorKind::Library, 'kind Library');
        check(str_contains($e->getMessage(), '/no/such/library.so'), 'the message names the variable path');
        check(str_contains($e->getMessage(), 'lib/'), 'the message names php/lib/');
        check(str_contains($e->getMessage(), Library::fileName()), 'the message names the system search');
        echo "loader (missing library): PASS\n";
        exit(0);
    }
}

check(NBody::version() !== '', 'version through the variable');
$cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 ' . escapeshellarg(__FILE__) . ' missing 2>&1';
$output = [];
$status = 0;
exec('RICEMATH_NBODY_LIB=/no/such/library.so ' . $cmd, $output, $status);
check($status === 0, "child process failed:\n" . implode("\n", $output));
echo implode("\n", $output), "\n";
echo "loader: PASS\n";
