<?php

declare(strict_types=1);

namespace RiceMath\Mie;

/** The kind of a failure. The values 1 to 8 are the kinds of the C library. */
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
    /** The C library could not be loaded. It has no C code. */
    case LoadFailed = 1000;

    /** Give the kind of a C status code (`code & 255`). */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code & 255) ?? self::UnknownError;
    }
}
