<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

// Read the function names of the C headers now, and need a wrapper call or a reason for each.
$names = [];
foreach (glob(repo_root() . '/capi/include/*.h') as $header) {
    $text = preg_replace('~/\*.*?\*/~s', '', file_get_contents($header));
    preg_match_all('/\b(rm_teos10_\w+)\s*\(/', $text, $m);
    foreach ($m[1] as $name) {
        $names[$name] = true;
    }
}
if ($names === []) {
    fail('no function name was found in the C headers');
}
$source = '';
foreach (glob(dirname(__DIR__) . '/src/*.php') as $file) {
    $source .= file_get_contents($file);
}
$reasons = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) as $line) {
    $parts = explode("\t", $line);
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    if (count($parts) !== 2 || trim($parts[1]) === '') {
        fail("not-in-this-package.tsv: a line needs a function, a tab and a reason: $line");
        continue;
    }
    $reasons['rm_teos10_' . $parts[0]] = $parts[1];
}
$checks = 0;
foreach (array_keys($names) as $name) {
    ++$checks;
    $called = str_contains($source, "'$name'") || preg_match("/->$name\\(/", $source) === 1;
    if (!$called && !isset($reasons[$name])) {
        fail("$name has no PHP call and no line in not-in-this-package.tsv");
    }
}
foreach (array_keys($reasons) as $name) {
    if (!isset($names[$name])) {
        fail("not-in-this-package.tsv names $name, which is not in the headers");
    }
}
echo count($reasons) . " functions are in not-in-this-package.tsv with a reason\n";
finish('coverage', $checks);
