<?php

declare(strict_types=1);

// Common code of the plain test programs: autoload, no PHP message allowed, check helpers.

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): never {
    fwrite(STDERR, "FAIL: PHP message: $text ($file:$line)\n");
    exit(1);
});

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Nbody\\';
    if (str_starts_with($class, $prefix)) {
        require __DIR__ . '/../src/' . substr($class, strlen($prefix)) . '.php';
    }
});

/** Stop the program with exit code 1 when the condition is false. */
function check(bool $condition, string $message): void
{
    if (!$condition) {
        fwrite(STDERR, "FAIL: $message\n");
        exit(1);
    }
}

/** The root of the repository. */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/** Read a number of a data file: nan, inf and -inf are allowed. */
function number(string $text): float
{
    return match ($text) {
        'nan' => NAN,
        'inf' => INF,
        '-inf' => -INF,
        default => (float) $text,
    };
}

/** @return list<float> */
function numbers(string $text): array
{
    if ($text === '-' || $text === '') {
        return [];
    }
    return array_map('number', explode(',', $text));
}

/** @return list<list<float>> the rows of a tests/data file */
function dataRows(string $name): array
{
    $rows = [];
    foreach (file(repoRoot() . "/tests/data/$name.tsv", FILE_IGNORE_NEW_LINES) as $line) {
        if ($line !== '' && $line[0] !== '#') {
            $rows[] = numbers(str_replace("\t", ',', $line));
        }
    }
    return $rows;
}
