<?php

declare(strict_types=1);

namespace RiceMath\Nbody;

/** Find and load the C library. */
final class Library
{
    private static ?\FFI $ffi = null;

    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load();
    }

    /** The file name of the library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_nbody_capi.dylib',
            'Windows' => 'ricemath_nbody_capi.dll',
            default => 'libricemath_nbody_capi.so',
        };
    }

    /** The places that the loader tries, in order. */
    public static function candidates(): array
    {
        $list = [];
        $env = getenv('RICEMATH_NBODY_LIB');
        if (is_string($env) && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . '/lib/' . self::fileName();
        $list[] = self::fileName();
        return $list;
    }

    private static function load(): \FFI
    {
        if (!extension_loaded('ffi')) {
            throw NbodyException::library('the PHP extension ffi is not loaded');
        }
        $code = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as $path) {
            if (str_contains($path, '/') && !is_file($path)) {
                $tried[] = "$path (no such file)";
                continue;
            }
            try {
                return \FFI::cdef($code, $path);
            } catch (\FFI\Exception $e) {
                $tried[] = "$path (" . $e->getMessage() . ')';
            }
        }
        throw NbodyException::library('the C library was not found; tried: ' . implode('; ', $tried));
    }
}
