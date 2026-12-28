<?php

declare(strict_types=1);

// Given the replay data of the Java tests, when the PHP calls run, then each result agrees
// at the tolerance of the Java test, in double and in float.

require __DIR__ . '/bootstrap.php';

use RiceMath\Nbody\ErrorKind;
use RiceMath\Nbody\NBody;
use RiceMath\Nbody\NbodyException;
use RiceMath\Nbody\Result;

function method(string $function, bool $single): string
{
    $parts = explode('_', $function . ($single ? '_f32' : ''));
    return $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
}

/** @return list<float> */
function state(array $pos, array $vel): array
{
    $out = [];
    for ($j = 0; $j < intdiv(count($pos), 3); ++$j) {
        array_push($out, ...array_slice($pos, 3 * $j, 3), ...array_slice($vel, 3 * $j, 3));
    }
    return $out;
}

/** @return list<float> */
function flat(mixed $value): array
{
    if ($value instanceof Result) {
        $f = $value->fields;
        if (isset($f['distance'])) {
            return [(float) $f['i'], (float) $f['j'], (float) $f['distance']];
        }
        return isset($f['vel']) && !isset($f['value']) && count($f) === 2
            ? state($f['pos'], $f['vel']) : array_merge($f['pos'], $f['vel']);
    }
    return is_array($value) ? $value : [(float) $value];
}

/** Run one function of the fixture file on one system; return the flat result. */
function replay(string $function, string $label, string $arguments, array $system, bool $single): array
{
    $n = intdiv(count($system), 7);
    $mu = $pos = $vel = [];
    for ($j = 0; $j < $n; ++$j) {
        $mu[] = $system[7 * $j];
        array_push($pos, ...array_slice($system, 7 * $j + 1, 3));
        array_push($vel, ...array_slice($system, 7 * $j + 4, 3));
    }
    if ($label === 'short_pos') {
        $pos = array_slice($pos, 0, max(0, count($pos) - 3));
    }
    if ($label === 'short_vel') {
        $vel = array_slice($vel, 0, max(0, count($vel) - 3));
    }
    $a = numbers($arguments);
    $call = [NBody::class, method($function, $single)];
    switch ($function) {
        case 'accelerations':
            return flat($call($mu, $pos, $a[0]));
        case 'energy':
        case 'virial_ratio':
            return flat($call($mu, $pos, $vel, $a[0]));
        case 'momentum':
            return flat($call($mu, $vel));
        case 'angular_momentum':
            return flat($call($mu, $pos, $vel));
        case 'center_of_mass':
            return flat($call($mu, $pos, $vel));
        case 'to_jacobi':
        case 'from_jacobi':
        case 'to_center_of_mass_frame':
            return flat($call($mu, $pos, $vel));
        case 'min_free_fall_time':
            return flat($call($mu, $pos));
        case 'min_crossing_time':
            return flat($call($pos, $vel));
        case 'closest_pair':
            return flat($call($pos));
        case 'hill_radius':
            return flat($call($a[0], $a[1], $a[2], $a[3]));
        case 'linear_closest_approach':
            return flat($call(array_slice($a, 0, 3), array_slice($a, 3, 3), array_slice($a, 6, 3), array_slice($a, 9, 3), $a[12]));
        case 'leapfrog_kdk':
        case 'leapfrog_dkd':
        case 'yoshida4':
        case 'yoshida6':
        case 'triple_jump6':
        case 'triple_jump8':
            return flat($call($mu, $pos, $vel, $a[0], $a[1], (int) $a[2]));
    }
    throw new LogicException("unhandled reference function $function");
}

// The jacobi and frame results hold pos and vel with 3 values per body, joined as state.
function fixtureReplay(): array
{
    $systems = [];
    foreach (file(repoRoot() . '/tests/fixtures/systems.tsv', FILE_IGNORE_NEW_LINES) as $line) {
        if ($line === '' || $line[0] === '#' || str_starts_with($line, 'system')) {
            continue;
        }
        $f = explode("\t", $line);
        $systems[$f[0]] = numbers($f[2]);
    }
    $checked = 0;
    $skipped = [];
    foreach ([false, true] as $single) {
        $names = $single ? ['cases_f32.tsv', 'yoshida6_f32.tsv'] : ['cases.tsv', 'yoshida6.tsv'];
        $previous = '';
        $result = null;
        $fault = null;
        foreach ($names as $name) {
            foreach (file(repoRoot() . "/tests/fixtures/$name", FILE_IGNORE_NEW_LINES) as $line) {
                if ($line === '' || $line[0] === '#' || str_starts_with($line, 'function')) {
                    continue;
                }
                $f = explode("\t", $line);
                $key = implode('/', [$f[0], $f[1], $f[2], $f[3]]) . ($single ? '/f32' : '');
                if ($key !== $previous) {
                    $previous = $key;
                    [$result, $fault] = [null, null];
                    if ($f[1] === 'short_acc' || $f[1] === 'short_out') {
                        $skipped[$f[0] . '/' . $f[1]] = 'the work array is private in PHP: only the C bridge can be short';
                        $fault = false;
                    } else {
                        try {
                            $result = replay($f[0], $f[1], $f[2], $systems[$f[3]] ?? [], $single);
                        } catch (NbodyException $e) {
                            $fault = $e;
                        }
                    }
                }
                if ($fault === false) {
                    continue;
                }
                if ($f[5] !== '-') {
                    check($fault instanceof NbodyException, "$key expected {$f[5]}");
                    if (str_starts_with($f[5], 'InvalidInput:')) {
                        check($fault->kind === ErrorKind::InvalidInput && $fault->field === substr($f[5], 13), "$key: " . $fault->getMessage());
                    } else {
                        check($fault->kind === ErrorKind::NoValue, "$key: " . $fault->getMessage());
                    }
                } else {
                    check($fault === null && $result !== null, "$key: " . ($fault?->getMessage() ?? 'no result'));
                    $got = $result[(int) $f[4]];
                    $want = number($f[6]);
                    $bound = number($f[8]) * 2.0 ** ($single ? -23 : -52) * number($f[7]);
                    check(is_finite($got) && abs($got - $want) <= $bound, $key . '[' . $f[4] . '] ' . $got . ' != ' . $want . ' bound ' . $bound);
                    if ($f[9] !== '-') {
                        check(abs($got - number($f[9])) <= $bound + abs(number($f[9]) - $want), "$key route X");
                    }
                }
                ++$checked;
            }
        }
    }
    foreach (array_keys($skipped) as $name) {
        echo "replay: not compared: $name (", $skipped[$name], ")\n";
    }
    return [$checked];
}

function close(float $got, float $want, float $bound, string $label): void
{
    check(is_finite($got) && abs($got - $want) <= $bound, "$label: $got != $want");
}

function treeReference(): void
{
    $rows = dataRows('tree');
    $mu = $pos = [];
    foreach ($rows as $r) {
        $mu[] = $r[0];
        array_push($pos, $r[1], $r[2], $r[3]);
    }
    foreach ([false, true] as $single) {
        foreach (['accelerationsTiledNhp07' => [1, 5, 48, 1000], 'accelerationsTreeBh86' => [1e-10]] as $name => $lasts) {
            foreach ($lasts as $last) {
                $call = [NBody::class, $name . ($single ? 'F32' : '')];
                $got = $call($mu, $pos, 0.05, $last);
                foreach ($rows as $j => $r) {
                    $norm = sqrt($r[4] ** 2 + $r[5] ** 2 + $r[6] ** 2);
                    $error = 0.0;
                    for ($c = 0; $c < 3; ++$c) {
                        $error = hypot($error, $got[3 * $j + $c] - $r[4 + $c]);
                    }
                    check($error / $norm < ($single ? 2e-5 : 1e-12), "$name reference body $j");
                }
            }
        }
    }
    check(NBody::treeNodeSize() % NBody::treeNodeAlign() === 0, 'f64 tree layout');
    check(NBody::treeNodeSizeF32() % NBody::treeNodeAlignF32() === 0, 'f32 tree layout');
}

function unitReference(): void
{
    $rows = dataRows('units');
    $n = count($rows) - 1;
    $mu = $pos = $vel = [];
    for ($j = 0; $j < $n; ++$j) {
        $mu[] = $rows[$j][0];
        array_push($pos, ...array_slice($rows[$j], 1, 3));
        array_push($vel, ...array_slice($rows[$j], 4, 3));
    }
    foreach ([false, true] as $single) {
        $f = $single ? 'F32' : '';
        $tol = $single ? 2e-5 : 1e-12;
        $r = [NBody::class, 'toHenonHm86' . $f]($mu, $pos, $vel);
        $unit = $r->value;
        foreach ([1, 0, 2] as $j => $at) {
            close($unit[$j], $rows[$n][$at], $tol * abs($unit[$j]), 'unit size');
        }
        for ($j = 0; $j < $n; ++$j) {
            close($r->mu[$j], $rows[$j][7], $tol * max(1e-3, abs($rows[$j][7])), 'scaled mass');
            for ($c = 0; $c < 3; ++$c) {
                close($r->pos[3 * $j + $c], $rows[$j][8 + $c], $tol * max(1e-3, abs($rows[$j][8 + $c])), 'scaled position');
                close($r->vel[3 * $j + $c], $rows[$j][11 + $c], $tol * max(1e-3, abs($rows[$j][11 + $c])), 'scaled velocity');
            }
        }
        $computed = [NBody::class, 'henonUnitsHm86' . $f]($unit[1], $unit[0], 1.0);
        foreach ($computed as $j => $v) {
            close($v, $unit[$j], $tol * abs($unit[$j]), 'Henon constructor');
        }
        $p = [NBody::class, 'toPhysical' . $f]($unit[0], $unit[1], $unit[2], $r->pos, $r->vel);
        $back = [NBody::class, 'fromPhysical' . $f]($unit[0], $unit[1], $unit[2], $p->pos, $p->vel);
        foreach ($back->pos as $j => $v) {
            close($v, $r->pos[$j], $tol * max(1e-3, abs($r->pos[$j])), 'position round trip');
            close($back->vel[$j], $r->vel[$j], $tol * max(1e-3, abs($r->vel[$j])), 'velocity round trip');
        }
    }
}

function hybridReference(): void
{
    $rows = dataRows('hybrid');
    $n = count($rows);
    $mu = $pos = $vel = $rc = [];
    foreach ($rows as $r) {
        $mu[] = $r[1];
        array_push($pos, $r[2], $r[3], 0.0);
        array_push($vel, $r[4], $r[5], 0.0);
        $rc[] = 0.08;
    }
    foreach ([false, true] as $single) {
        $f = $single ? 'F32' : '';
        foreach (['hybridC99', 'hybridDll98'] as $name) {
            $call = [NBody::class, $name . $f];
            $r = $name === 'hybridC99'
                ? $call($mu, $pos, $vel, $rc, 0.1, 60, 8)
                : $call($mu, $pos, $vel, $rc, 0.1, 60, 4, 3, 0.5);
            for ($j = 0; $j < $n; ++$j) {
                for ($c = 0; $c < 2; ++$c) {
                    close($r->pos[3 * $j + $c], $rows[$j][6 + $c], $single ? 1e-4 : 5e-5, "$name pos");
                    close($r->vel[3 * $j + $c], $rows[$j][8 + $c], $single ? 1e-4 : 5e-5, "$name vel");
                }
            }
        }
    }
}

[$checked] = fixtureReplay();
echo "replay: fixtures PASS ($checked O/X and error rows, double and float)\n";
treeReference();
echo "replay: tree PASS\n";
unitReference();
echo "replay: units PASS\n";
hybridReference();
echo "replay: hybrid PASS\n";
$other = ['changeover', 'collision', 'inertia', 'kepler_drift', 'leapfrog_compensated', 'pair_elements',
    'suzuki', 'wisdom_holman'];
echo 'replay: no PHP replay yet for the data files ', implode(', ', $other), " (named, not a failure)\n";
