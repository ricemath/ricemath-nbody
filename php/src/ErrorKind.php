<?php

declare(strict_types=1);

namespace RiceMath\Nbody;

/** The kind of an error of the library. The numbers are the codes of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;
    case BadStdDev = 6;
    case BadCorrelation = 7;
    case Unavailable = 8;
    /** The C library was not found or could not be loaded. */
    case Library = 100;

    /** Give the kind of a number; unknown numbers give UnknownError. */
    public static function fromKind(int $kind): self
    {
        return self::tryFrom($kind) ?? self::UnknownError;
    }
}
