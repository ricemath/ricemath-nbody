<?php

declare(strict_types=1);

// Given bad input, when a call runs, then it throws NbodyException with the kind and the fields.

require __DIR__ . '/bootstrap.php';

use RiceMath\Nbody\ErrorKind;
use RiceMath\Nbody\Measured;
use RiceMath\Nbody\NBody;
use RiceMath\Nbody\NbodyException;

function thrown(callable $call): NbodyException
{
    try {
        $call();
    } catch (NbodyException $e) {
        return $e;
    }
    check(false, 'no exception was thrown');
}

$e = thrown(static fn () => NBody::hillRadius(-1.0, 0.1, 1.0, 1.0));
check($e->kind === ErrorKind::InvalidInput && $e->field === 'a', 'hill_radius field: ' . $e->getMessage());
check($e->argument === 0 && $e->reason !== '', 'hill_radius argument and reason');
check($e->getCode() === 1, 'the code of the exception is the kind');

$e = thrown(static fn () => NBody::accelerations([1.0, 0.001], [0.0, 0.0, 0.0], 0.0));
check($e->kind === ErrorKind::InvalidInput && $e->field === 'pos', 'length mismatch: ' . $e->getMessage());

$e = thrown(static fn () => NBody::accelerations([1.0], [0.0, 0.0], 0.0));
check($e->kind === ErrorKind::InvalidInput && $e->field === 'pos', 'PHP side length check');

$e = thrown(static fn () => NBody::add([1.0, 2.0], [1.0, 2.0, 3.0]));
check($e->kind === ErrorKind::InvalidInput && $e->field === 'a', 'vector of 2 values');

$e = thrown(static fn () => NBody::hillRadiusU(
    new Measured(1.0, -1.0),
    Measured::exact(0.1),
    Measured::exact(1.0),
    Measured::exact(1.0),
));
check($e->kind === ErrorKind::BadStdDev, 'bad standard deviation: ' . $e->getMessage());

$near = NBody::hillRadiusU(
    new Measured(1.0, 0.01),
    Measured::exact(0.1),
    new Measured(1e-3, 1e-5),
    Measured::exact(1.0),
);
check($near->note === 0 && $near->isAvailable() && $near->stdDev > 0.0, 'result with a standard deviation');
check(NBody::errorKindName(1) !== '', 'error_kind_name');

echo "errors: PASS\n";
