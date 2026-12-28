<?php

declare(strict_types=1);

namespace RiceMath\Teos10;

use FFI;

/** Loads the C library and runs the calls. The methods of Teos10 use it. */
final class Native
{
    private const NAMES = [
        'libricemath_teos10_capi.so',
        'libricemath_teos10_capi.dylib',
        'ricemath_teos10_capi.dll',
    ];

    private static ?FFI $ffi = null;

    /** Return the FFI object. Load the library on the first call. */
    public static function ffi(): FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        if (!class_exists(FFI::class)) {
            throw Teos10Exception::other('the PHP extension ffi is not loaded');
        }
        $decl = file_get_contents(__DIR__ . '/declarations.h');
        if ($decl === false) {
            throw Teos10Exception::other('cannot read declarations.h');
        }
        $tried = [];
        foreach (self::candidates() as $path) {
            try {
                self::$ffi = FFI::cdef($decl, $path);
                return self::$ffi;
            } catch (FFI\Exception $e) {
                $tried[] = $path . ' (' . $e->getMessage() . ')';
            }
        }
        throw Teos10Exception::other(
            'cannot load the C library; tried: ' . implode('; ', $tried),
        );
    }

    /**
     * Return the library paths in the order of the search.
     *
     * @return list<string>
     */
    public static function candidates(): array
    {
        $list = [];
        $env = getenv('RICEMATH_TEOS10_LIB');
        if (\is_string($env) && $env !== '') {
            $list[] = $env;
        }
        foreach (self::NAMES as $name) {
            $list[] = \dirname(__DIR__) . '/lib/' . $name;
        }
        return array_merge($list, self::NAMES);
    }

    /** Return the common length of the arrays, or throw. */
    public static function sameLength(array ...$arrays): int
    {
        $n = \count($arrays[0]);
        foreach ($arrays as $a) {
            if (\count($a) !== $n) {
                throw Teos10Exception::other('the arrays have different lengths');
            }
        }
        return $n;
    }

    /**
     * Run a plain call.
     *
     * @param array<int, mixed> $args numbers, integers and arrays of numbers
     * @param array<string, int> $outs the result names and their lengths
     * @return array<string, list<float>>
     */
    public static function call(string $fn, string $ctype, array $args, array $outs): array
    {
        $ffi = self::ffi();
        $c = [];
        foreach ($args as $a) {
            $c[] = \is_array($a) ? self::vector($ffi, $ctype, $a) : $a;
        }
        $bufs = [];
        foreach ($outs as $name => $len) {
            $bufs[$name] = $ffi->new($ctype . '[' . max($len, 1) . ']');
            $c[] = $bufs[$name];
        }
        $detail = $ffi->new('rm_teos10_error_detail');
        $c[] = FFI::addr($detail);
        $status = $ffi->{$fn}(...$c);
        if ($status !== 0) {
            throw Teos10Exception::fromDetail($status, $detail);
        }
        $result = [];
        foreach ($outs as $name => $len) {
            $result[$name] = self::floats($bufs[$name], $len);
        }
        return $result;
    }

    /**
     * Run a call with measured inputs.
     *
     * @param array<int, int|Measured> $args
     * @return list<Result>
     */
    public static function measured(string $fn, string $ctype, int $count, array $args): array
    {
        $ffi = self::ffi();
        $suffix = $ctype === 'float' ? '_f32' : '';
        $c = [];
        foreach ($args as $a) {
            if ($a instanceof Measured) {
                $m = $ffi->new('rm_measured' . $suffix);
                $m->value = $a->value;
                $m->std_dev = $a->stdDev;
                $a = $m;
            }
            $c[] = $a;
        }
        $out = $ffi->new('rm_measured_out' . $suffix . '[' . $count . ']');
        $detail = $ffi->new('rm_teos10_error_detail');
        $status = $ffi->{$fn}(...$c, ...[$out, FFI::addr($detail)]);
        if ($status !== 0) {
            throw Teos10Exception::fromDetail($status, $detail);
        }
        $list = [];
        for ($i = 0; $i < $count; ++$i) {
            $list[] = self::resultOf($out[$i]->value, $out[$i]->std_dev, $out[$i]->note, null);
        }
        return $list;
    }

    /**
     * Run a propagate call.
     *
     * @param array{int, int} $shape the number of inputs and the number of results
     * @param list<int> $ints the integer arguments (orders)
     * @param array{array, array, array|null} $data values, standard deviations, correlations
     * @return list<Result>
     */
    public static function propagate(string $fn, string $ctype, array $shape, array $ints, array $data): array
    {
        [$nIn, $nOut] = $shape;
        [$values, $stds, $corr] = $data;
        if (\count($values) !== $nIn || \count($stds) !== $nIn) {
            throw Teos10Exception::other("the function needs $nIn values and $nIn standard deviations");
        }
        $ffi = self::ffi();
        $c = $ints;
        $c[] = self::vector($ffi, $ctype, array_values($values));
        $c[] = self::vector($ffi, $ctype, array_values($stds));
        $c[] = $corr === null ? null : self::vector($ffi, $ctype, self::flatten($corr, $nIn));
        $val = $ffi->new($ctype . '[' . $nOut . ']');
        $dev = $ffi->new($ctype . '[' . $nOut . ']');
        $note = $ffi->new('int32_t[' . $nOut . ']');
        $grad = $ffi->new($ctype . '[' . ($nOut * $nIn) . ']');
        $detail = $ffi->new('rm_teos10_error_detail');
        $status = $ffi->{$fn}(...$c, ...[$val, $dev, $note, $grad, FFI::addr($detail)]);
        if ($status !== 0) {
            throw Teos10Exception::fromDetail($status, $detail);
        }
        $list = [];
        for ($i = 0; $i < $nOut; ++$i) {
            $g = self::floats($grad, $nOut * $nIn);
            $list[] = self::resultOf($val[$i], $dev[$i], $note[$i], \array_slice($g, $i * $nIn, $nIn));
        }
        return $list;
    }

    /**
     * Return a flat list of n*n numbers from rows or from a flat list.
     *
     * @return list<float>
     */
    private static function flatten(array $corr, int $n): array
    {
        $flat = [];
        array_walk_recursive($corr, static function ($x) use (&$flat): void {
            $flat[] = (float) $x;
        });
        if (\count($flat) !== $n * $n) {
            throw Teos10Exception::other("the correlation matrix needs $n by $n numbers");
        }
        return $flat;
    }

    private static function resultOf(float $value, float $std, int $note, ?array $gradient): Result
    {
        $text = $note === 0 ? null : self::ffiText($note);
        return new Result($value, $std, $note, $text, $gradient);
    }

    private static function ffiText(int $note): string
    {
        return Info::noteText($note);
    }

    private static function vector(FFI $ffi, string $ctype, array $values): FFI\CData
    {
        $v = $ffi->new($ctype . '[' . max(\count($values), 1) . ']');
        $i = 0;
        foreach ($values as $x) {
            $v[$i++] = (float) $x;
        }
        return $v;
    }

    /** @return list<float> */
    private static function floats(FFI\CData $buf, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; ++$i) {
            $out[] = (float) $buf[$i];
        }
        return $out;
    }
}
