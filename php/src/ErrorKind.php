<?php

declare(strict_types=1);

namespace RiceMath\Teos10;

/** The kind of an error of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NoConvergence = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    case InvalidStdDev = 7;
    case StdDevUnavailable = 8;
    /** A fault of the package itself: the library is missing, or an argument has a wrong size. */
    case Other = 0;

    /** Return the kind of a status code of the C library. */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code & 255) ?? self::Other;
    }
}
