<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Teos10\ErrorKind;
use RiceMath\Teos10\Measured;
use RiceMath\Teos10\Teos10;
use RiceMath\Teos10\Teos10Exception;

/** Replay the value files in double and in float. Return the number of rows. */
function replay_values(string $file, bool $f32): int
{
    $eps = $f32 ? 2 ** -23 : 2 ** -52;
    $col = [];
    $rows = 0;
    foreach (file(repo_root() . "/tests/fixtures/$file", FILE_IGNORE_NEW_LINES) as $line) {
        if ($line === '' || $line[0] === '#') {
            continue;
        }
        $c = explode("\t", $line);
        if ($c[0] === 'function') {
            $col = array_flip($c);
            continue;
        }
        ++$rows;
        $args = [];
        if ($c[$col['variant']] !== '-') {
            foreach (explode(',', $c[$col['variant']]) as $v) {
                $args[] = (int) $v;
            }
        }
        for ($i = 1; $i <= 7; ++$i) {
            if ($c[$col["a$i"]] !== '-') {
                $args[] = num($c[$col["a$i"]]);
            }
        }
        replay_row("$file {$c[0]} " . implode(' ', array_map(fn ($a) => var_export($a, true), $args)), camel($c[0]) . ($f32 ? 'F32' : ''), $args, [
            'error' => $c[$col['error']], 'o' => $c[$col['o']],
            'unit' => num($c[$col['k']]) * $eps * num($c[$col['scale']]), 'x' => $c[$col['x']],
        ]);
    }
    return $rows;
}

/** Compare one row. */
function replay_row(string $at, string $method, array $args, array $want): void
{
    try {
        $y = Teos10::$method(...$args);
    } catch (Teos10Exception $e) {
        $kind = $want['error'] === 'NoValue' ? ErrorKind::NoValue : ErrorKind::InvalidInput;
        if ($want['error'] === '-' || $e->kind !== $kind) {
            fail("$at: unexpected " . $e->getMessage());
        }
        return;
    }
    if ($want['error'] !== '-') {
        fail("$at: expected {$want['error']}");
        return;
    }
    $o = num($want['o']);
    if (!is_float($y) || !(abs($y - $o) <= $want['unit'])) {
        fail("$at: y=" . var_export($y, true) . " o=" . var_export($o, true) . " bound={$want['unit']}");
        return;
    }
    if ($want['x'] !== '-' && !(abs($y - num($want['x'])) <= $want['unit'] + abs(num($want['x']) - $o))) {
        fail("$at: route X differs");
    }
}

/** Replay the freezing_air files. */
function replay_air(bool $f32): int
{
    $eps = $f32 ? 2 ** -23 : 2 ** -52;
    $rows = 0;
    $file = repo_root() . '/tests/data/' . ($f32 ? 'freezing_air_f32.tsv' : 'freezing_air.tsv');
    foreach (file($file, FILE_IGNORE_NEW_LINES) as $line) {
        if ($line === '' || $line[0] === '#' || str_starts_with($line, 'function')) {
            continue;
        }
        $c = explode("\t", $line);
        ++$rows;
        $m = camel($c[0]) . ($f32 ? 'F32' : '');
        try {
            $y = Teos10::$m(num($c[1]), num($c[2]), num($c[3]));
            if ($c[4] !== '-' || !(abs($y - num($c[5])) <= num($c[7]) * $eps * num($c[6]))) {
                fail("$line: got $y");
            }
        } catch (Teos10Exception $e) {
            if ($c[4] !== 'InvalidInput:' . $e->field || $e->kind !== ErrorKind::InvalidInput) {
                fail("$line: " . $e->getMessage());
            }
        }
    }
    return $rows;
}

/** Replay the uncertain reference: value, standard deviation and gradient. */
function replay_uncertain(): int
{
    $spread = 0.01;
    $lines = file(repo_root() . '/tests/data/uncertain_reference.tsv', FILE_IGNORE_NEW_LINES);
    $count = 0;
    foreach (array_slice($lines, 2) as $line) {
        $f = explode("\t", $line);
        $fn = $f[0];
        $orders = [];
        $sw = str_starts_with($fn, 'sw:');
        if ($sw) {
            $fn = substr($fn, 3);
        } elseif (str_starts_with($fn, 'gibbs_ice_')) {
            $orders = array_map('intval', explode('_', substr($fn, 10)));
            $fn = 'gibbs_ice';
        }
        $nIn = $sw || $fn === 'pt_from_t_ice' ? 3 : 2;
        $in = [];
        $want = [];
        $var = 0.0;
        $scale = 0.0;
        for ($i = 0; $i < $nIn; ++$i) {
            $in[] = (float) $f[1 + $i];
            $want[] = (float) $f[5 + $i];
            $scale = max($scale, abs($want[$i]));
            $var += $want[$i] ** 2 * $spread ** 2;
        }
        $m = camel($fn);
        $r = Teos10::{$m . 'Measured'}(...$orders, ...array_map(fn ($x) => new Measured($x, $spread), $in));
        $p = Teos10::{$m . 'Propagate'}(...$orders, ...[$in, array_fill(0, $nIn, $spread)]);
        $value = (float) $f[4];
        $std = sqrt($var);
        if (abs($r->value - $value) > 1e-9 * abs($value) + 1e-12) {
            fail("$line: value {$r->value}");
        }
        if (abs($r->stdDev - $std) > 1e-9 * $std + 1e-11 * $scale * $spread) {
            fail("$line: stdDev {$r->stdDev} against $std");
        }
        for ($i = 0; $i < $nIn; ++$i) {
            if (abs($p[0]->gradient[$i] - $want[$i]) > 1e-9 * abs($want[$i]) + 1e-11 * $scale) {
                fail("$line: gradient $i {$p[0]->gradient[$i]} against {$want[$i]}");
            }
        }
        ++$count;
    }
    return $count;
}

$rows = replay_values('values.tsv', false) + replay_values('values_f32.tsv', true)
    + replay_air(false) + replay_air(true) + replay_uncertain();
echo "no replay data: the float form of the uncertain calls (the data has the double form only)\n";
finish('replay', $rows);
