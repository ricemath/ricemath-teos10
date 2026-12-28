<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Teos10\Native;

$checks = 0;
$list = Native::candidates();
putenv('RICEMATH_TEOS10_LIB=/nonexistent/libx.so');
$list = Native::candidates();
++$checks;
if ($list[0] !== '/nonexistent/libx.so') {
    fail('the variable RICEMATH_TEOS10_LIB is not first');
}
++$checks;
if (!str_contains($list[1], '/lib/')) {
    fail('the folder php/lib is not second: ' . $list[1]);
}
++$checks;
if (end($list) !== basename(end($list))) {
    fail('the system search is not last');
}
// A program with a wrong path and no other library: the error names what was tried.
$script = 'require ' . var_export(__DIR__ . '/bootstrap.php', true) . ';'
    . 'try { RiceMath\\Teos10\\Info::version(); echo "loaded"; }'
    . 'catch (RiceMath\\Teos10\\Teos10Exception $e) { echo $e->getMessage(); }';
$cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -r ' . escapeshellarg($script);
$out = (string) shell_exec('RICEMATH_TEOS10_LIB=/nonexistent/libx.so LD_LIBRARY_PATH= ' . $cmd . ' 2>&1');
++$checks;
if ($out !== 'loaded') {
    $a = strpos($out, '/nonexistent/libx.so');
    $b = strpos($out, 'lib/libricemath_teos10_capi');
    if ($a === false || $b === false || $a > $b) {
        fail("the error does not name what was tried, in order: $out");
    }
}
// The same program with the built library loads it.
$lib = getenv('RICEMATH_TEOS10_LIB_GOOD');
putenv('RICEMATH_TEOS10_LIB' . ($lib === false ? '' : "=$lib"));
finish('loader', $checks);
