<?php

declare(strict_types=1);

// Shared start of the test programs: every notice, warning or deprecation is a failure.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $msg, string $file, int $line): bool {
    fwrite(STDERR, "FAIL PHP message ($no): $msg in $file:$line\n");
    exit(1);
});
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Teos10\\';
    if (str_starts_with($class, $prefix)) {
        require dirname(__DIR__) . '/src/' . substr($class, strlen($prefix)) . '.php';
    }
});

/** Return the root of the repository. */
function repo_root(): string
{
    return dirname(__DIR__, 2);
}

/** Print a failure line and count it. */
function fail(string $text): void
{
    global $failures;
    $failures[] = $text;
    if (count($failures) <= 20) {
        echo "FAIL $text\n";
    }
}

/** End the test: exit 1 when a failure was seen. */
function finish(string $name, int $checks): never
{
    global $failures;
    $n = count($failures ?? []);
    echo "$name: $checks checks, $n failures\n";
    exit($checks > 0 && $n === 0 ? 0 : 1);
}

/** Read a number of a data file, with nan and inf. */
function num(string $s): float
{
    return match (strtolower($s)) {
        'nan' => NAN,
        'inf', '+inf', 'infinity' => INF,
        '-inf', '-infinity' => -INF,
        default => (float) $s,
    };
}

/** Return the PHP method name for a C name. */
function camel(string $s): string
{
    $parts = explode('_', $s);
    return $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
}

$failures = [];
