<?php

declare(strict_types=1);

namespace RiceMath\Teos10;

/** One function over whole columns of numbers. */
final class Bulk
{
    /** Return the id of a function by its C name without the prefix, for example rho_t. */
    public static function functionId(string $name): int
    {
        return (int) Native::ffi()->rm_teos10_bulk_function_id($name);
    }

    /** Return the number of input columns of a function. */
    public static function inputCount(int $id): int
    {
        return (int) Native::ffi()->rm_teos10_bulk_input_count($id);
    }

    /** Return the number of result columns of a function. */
    public static function outputCount(int $id): int
    {
        return (int) Native::ffi()->rm_teos10_bulk_output_count($id);
    }

    /**
     * Run a function over columns.
     *
     * @param list<list<float>> $columns one list of numbers for each input
     * @return array{columns: list<list<float>>, status: list<int>} A bad row has NaN and a
     *         status that is not 0.
     */
    public static function call(string $name, array $columns): array
    {
        $ffi = Native::ffi();
        $id = self::functionId($name);
        if ($id < 0) {
            throw Teos10Exception::other("unknown bulk function: $name");
        }
        $rows = $columns === [] ? 0 : \count($columns[0]);
        $nOut = self::outputCount($id);
        $in = $ffi->new('double*[' . max(\count($columns), 1) . ']');
        $out = $ffi->new('double*[' . max($nOut, 1) . ']');
        $keep = [];
        foreach ($columns as $i => $col) {
            if (\count($col) !== $rows) {
                throw Teos10Exception::other('the columns have different lengths');
            }
            $buf = $ffi->new('double[' . max($rows, 1) . ']');
            foreach (array_values($col) as $r => $x) {
                $buf[$r] = (float) $x;
            }
            $keep[] = $buf;
            $in[$i] = \FFI::addr($buf[0]);
        }
        $outBufs = [];
        for ($k = 0; $k < $nOut; ++$k) {
            $outBufs[$k] = $ffi->new('double[' . max($rows, 1) . ']');
            $out[$k] = \FFI::addr($outBufs[$k][0]);
        }
        $status = $ffi->new('int32_t[' . max($rows, 1) . ']');
        $code = $ffi->rm_teos10_bulk_call(
            $id,
            $rows,
            $in,
            \count($columns),
            $out,
            $nOut,
            $status,
        );
        if ($code !== 0) {
            throw new Teos10Exception("bulk call failed with status $code", ErrorKind::Other, $code);
        }
        $result = [];
        foreach ($outBufs as $buf) {
            $result[] = self::list($buf, $rows);
        }
        return ['columns' => $result, 'status' => array_map('intval', self::list($status, $rows))];
    }

    /** @return list<float|int> */
    private static function list(\FFI\CData $buf, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; ++$i) {
            $out[] = $buf[$i];
        }
        return $out;
    }
}
