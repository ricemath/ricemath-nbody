<?php

declare(strict_types=1);

// Load the classes of this package without Composer.

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Nbody\\';
    if (str_starts_with($class, $prefix)) {
        require __DIR__ . '/' . substr($class, strlen($prefix)) . '.php';
    }
});
