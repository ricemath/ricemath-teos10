<?php

declare(strict_types=1);

namespace RiceMath\Teos10;

/** Text and code helpers of the C library. */
final class Info
{
    /** Return the version of the C library. */
    public static function version(): string
    {
        return \FFI::string(Native::ffi()->rm_teos10_version());
    }

    /** Return the kind of a status code, as a number. */
    public static function errorKind(int $status): int
    {
        return Native::ffi()->rm_teos10_error_kind($status);
    }

    /** Return the name of the kind of a status code. */
    public static function errorKindName(int $status): string
    {
        return \FFI::string(Native::ffi()->rm_teos10_error_kind_name($status));
    }

    /** Return the text of a note of an uncertain result. */
    public static function noteText(int $note): string
    {
        return \FFI::string(Native::ffi()->rm_teos10_note_text($note));
    }
}
