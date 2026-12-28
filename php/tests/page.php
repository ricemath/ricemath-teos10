<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

$page = file_get_contents(dirname(__DIR__) . '/README.md');
$checks = 0;
++$checks;
if (str_contains($page, '<!-- package: in preparation -->')) {
    fail('the page still says that the package is in preparation');
}
// The example and its output are on the page: run the example and compare.
$ok = preg_match('/^## Example\s.*?```php\n(.*?)```.*?```text\n(.*?)```/ms', $page, $m) === 1;
++$checks;
if (!$ok) {
    fail('the page has no ## Example with a php block and a text block');
    finish('page', $checks);
}
$dir = repo_root() . '/target/php/example';
if (!is_dir($dir . '/vendor')) {
    mkdir($dir . '/vendor', 0o777, true);
}
file_put_contents(
    $dir . '/vendor/autoload.php',
    '<?php spl_autoload_register(static function (string $c): void { $p = "RiceMath\\\\Teos10\\\\"; '
    . 'if (str_starts_with($c, $p)) { require ' . var_export(dirname(__DIR__) . '/src/', true)
    . ' . substr($c, strlen($p)) . ".php"; } });',
);
file_put_contents($dir . '/example.php', $m[1]);
$cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 '
    . escapeshellarg($dir . '/example.php') . ' 2>&1';
$got = trim((string) shell_exec($cmd));
++$checks;
if ($got !== trim($m[2])) {
    fail("the output of the example differs.\n--- page:\n" . trim($m[2]) . "\n--- run:\n$got");
}
finish('page', $checks);
