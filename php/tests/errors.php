<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Teos10\Bulk;
use RiceMath\Teos10\ErrorKind;
use RiceMath\Teos10\Measured;
use RiceMath\Teos10\Teos10;
use RiceMath\Teos10\Teos10Exception;

$checks = 0;
/** Check one condition. */
function expect(bool $ok, string $what): void
{
    global $checks;
    ++$checks;
    if (!$ok) {
        fail($what);
    }
}

try {
    Teos10::rhoT(-1.0, 10.0, 1000.0);
    expect(false, 'a negative salinity gives an error');
} catch (Teos10Exception $e) {
    expect($e->kind === ErrorKind::InvalidInput, 'kind of a negative salinity');
    expect($e->field === 'sa', 'field of a negative salinity: ' . $e->field);
    expect($e->position === 0, 'position of a negative salinity');
    expect($e->reason !== '', 'the reason is not empty');
    expect($e->status === ($e->kind->value + 256), 'status is the kind plus 256 times (position + 1)');
}
try {
    Teos10::rhoTF32(NAN, 10.0, 1000.0);
    expect(false, 'NaN gives an error in float');
} catch (Teos10Exception $e) {
    expect($e->kind === ErrorKind::InvalidInput, 'NaN is invalid input');
}
try {
    Teos10::nSquaredProfile([35.0, 35.1], [10.0], [0.0, 10.0], 9.8);
    expect(false, 'arrays of different lengths give an error');
} catch (Teos10Exception $e) {
    expect($e->kind === ErrorKind::Other, 'different lengths: the package reports it');
}
try {
    Bulk::call('no_such_function', [[1.0]]);
    expect(false, 'an unknown bulk function gives an error');
} catch (Teos10Exception $e) {
    expect(str_contains($e->getMessage(), 'no_such_function'), 'the error names the function');
}
try {
    Teos10::rhoTMeasured(new Measured(35.0, -1.0), new Measured(10.0, 0.0), new Measured(0.0, 0.0));
    expect(false, 'a negative standard deviation gives an error');
} catch (Teos10Exception $e) {
    expect($e->kind === ErrorKind::InvalidStdDev, 'kind of a negative std_dev: ' . $e->kind->name);
}
$near = Teos10::rhoTMeasured(new Measured(0.01, 0.01), new Measured(10.0, 0.0), new Measured(0.0, 0.0));
expect($near->note !== 0 && $near->noteText !== null, 'a value near a limit has a note');
$plain = Teos10::rhoTMeasured(new Measured(35.0, 0.01), new Measured(10.0, 0.0), new Measured(0.0, 0.0));
expect($plain->note === 0 && $plain->noteText === null && $plain->stdDev > 0.0, 'a normal result has no note');
$p = Teos10::rhoTPropagate([35.0, 10.0, 0.0], [0.01, 0.0, 0.0], [[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
expect(abs($p[0]->stdDev - $plain->stdDev) < 1e-12, 'propagate with a unit correlation matrix');
try {
    Teos10::rhoTPropagate([35.0], [0.01]);
    expect(false, 'a wrong number of values gives an error');
} catch (Teos10Exception $e) {
    expect($e->kind === ErrorKind::Other, 'wrong number of values');
}
finish('errors', $checks);
