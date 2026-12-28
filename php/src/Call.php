<?php

declare(strict_types=1);

namespace RiceMath\Nbody;

/**
 * Run one C call from the plan that tools/gen_php.py wrote for it.
 *
 * A plan entry is [kind, name, ctype, size, hasLength]. The kinds: in, io (array with a length),
 * work (zero array that the library uses), out (output), vec and arr (array with no length),
 * corr (array or null), s (number), m (Measured), M and U (output records), og (gradient),
 * nodes and order (tree workspace), d (error detail).
 */
final class Call
{
    private const ARRAY_KINDS = ['in', 'io', 'vec', 'arr'];
    private const TREE_CELLS = 65;

    /**
     * @param list<array{0:string,1:string,2:string,3:int,4:bool}> $plan
     * @param list<mixed> $args
     */
    public static function run(string $symbol, string $form, array $plan, array $args): mixed
    {
        $ffi = Library::ffi();
        if ($form !== 'status') {
            $value = $ffi->$symbol(...$args);
            return $form === 'string' ? $value : (int) $value;
        }
        $bodies = self::bodies($plan, $args);
        $values = self::arrayLength($plan, $args);
        $cargs = [];
        $outs = [];
        $next = 0;
        $detail = null;
        foreach ($plan as $entry) {
            [$kind, $name, $ctype, $size, $hasLength] = $entry;
            $user = in_array($kind, ['in', 'io', 'vec', 'arr', 'corr', 'm', 's'], true);
            $arg = $user ? $args[$next++] : null;
            $held = self::prepare($ffi, $entry, $arg, $bodies, $values);
            foreach ($held['c'] as $c) {
                $cargs[] = $c;
            }
            if ($kind === 'd') {
                $detail = $held['c'][0];
            }
            if ($held['out'] !== null) {
                $outs[] = [$entry, $held['out'], $held['count']];
            }
        }
        $code = (int) $ffi->$symbol(...$cargs);
        if ($code !== 0) {
            $kind = (int) $ffi->rm_nbody_error_kind($code);
            throw NbodyException::fromDetail($code, $kind, $detail);
        }
        return self::collect($symbol, $outs);
    }

    /** The number of bodies: the length of the first array, divided by its values per body. */
    private static function bodies(array $plan, array $args): int
    {
        $next = 0;
        foreach ($plan as [$kind, , , $size, ]) {
            if (in_array($kind, self::ARRAY_KINDS, true)) {
                return $kind === 'in' || $kind === 'io' ? intdiv(count($args[$next]), $size) : 1;
            }
            if (in_array($kind, ['corr', 'm', 's'], true)) {
                ++$next;
            }
        }
        return 1;
    }

    /** The length of the first array of an input with no length (the propagate calls). */
    private static function arrayLength(array $plan, array $args): int
    {
        $next = 0;
        foreach ($plan as [$kind, , , , ]) {
            if ($kind === 'arr') {
                return count($args[$next]);
            }
            if (in_array($kind, ['in', 'io', 'vec', 'corr', 'm', 's'], true)) {
                ++$next;
            }
        }
        return 0;
    }

    /** @return array{c: list<mixed>, out: mixed, count: int} */
    private static function prepare(\FFI $ffi, array $entry, mixed $arg, int $bodies, int $values): array
    {
        [$kind, $name, $ctype, $size, $hasLength] = $entry;
        $none = ['c' => [], 'out' => null, 'count' => 0];
        switch ($kind) {
            case 'in':
            case 'io':
                $count = count($arg);
                if ($count % $size !== 0) {
                    throw NbodyException::invalidInput($name, "the length must be a multiple of $size");
                }
                $c = self::fill($ffi, $ctype, $arg, $name);
                return ['c' => [$c, intdiv($count, $size)], 'out' => $kind === 'io' ? $c : null, 'count' => $count];
            case 'vec':
                if (count($arg) !== 3) {
                    throw NbodyException::invalidInput($name, 'the vector needs 3 values');
                }
                return ['c' => [self::fill($ffi, $ctype, $arg, $name)], 'out' => null, 'count' => 0];
            case 'arr':
                return ['c' => [self::fill($ffi, $ctype, $arg, $name)], 'out' => null, 'count' => 0];
            case 'corr':
                return ['c' => [$arg === null ? null : self::fill($ffi, $ctype, $arg, $name)], 'out' => null, 'count' => 0];
            case 's':
                return ['c' => [in_array($ctype, ['double', 'float'], true) ? (float) $arg : (int) $arg], 'out' => null, 'count' => 0];
            case 'm':
                $m = $ffi->new($ctype);
                $m->value = $arg->value;
                $m->std_dev = $arg->stdDev;
                return ['c' => [$m], 'out' => null, 'count' => 0];
            case 'work':
                return ['c' => [$ffi->new($ctype . '[' . max(1, $bodies * $size) . ']'), $bodies], 'out' => null, 'count' => 0];
            case 'out':
                $count = $hasLength ? $bodies * $size : ($ctype === 'int32_t' || str_starts_with($name, 'out_') ? $size : $size);
                $c = $ffi->new($ctype . '[' . max(1, $count) . ']');
                return ['c' => $hasLength ? [$c, $bodies] : [$c], 'out' => $c, 'count' => $count];
            case 'og':
                $count = max(1, $values) * ($bodies > 0 ? 1 : 1) * self::outputCount($ctype, $values);
                $c = $ffi->new($ctype . '[' . max(1, $count) . ']');
                return ['c' => [$c], 'out' => $c, 'count' => $count];
            case 'M':
            case 'U':
                $c = $ffi->new($ctype);
                return ['c' => [\FFI::addr($c)], 'out' => $c, 'count' => 0];
            case 'nodes':
                $cells = max(1, self::TREE_CELLS * $bodies);
                $bytes = $cells * (int) ($ctype === 'void' ? self::nodeSize($ffi, $entry) : 1);
                return ['c' => [$ffi->new('char[' . max(1, $bytes) . ']'), $cells], 'out' => null, 'count' => 0];
            case 'order':
                return ['c' => [$ffi->new('size_t[' . max(1, $bodies) . ']'), $bodies], 'out' => null, 'count' => 0];
            case 'd':
                $c = $ffi->new($ctype);
                return ['c' => [\FFI::addr($c)], 'out' => null, 'count' => 0];
        }
        return $none;
    }

    private static function outputCount(string $ctype, int $values): int
    {
        return 1 + 2 * ($values > 0 && $ctype === 'never' ? 1 : 0);
    }

    private static function nodeSize(\FFI $ffi, array $entry): int
    {
        return 0;
    }

    /** @param list<float|int> $values */
    private static function fill(\FFI $ffi, string $ctype, array $values, string $name): \FFI\CData
    {
        $c = $ffi->new($ctype . '[' . max(1, count($values)) . ']');
        $isFloat = $ctype === 'double' || $ctype === 'float';
        $i = 0;
        foreach ($values as $v) {
            if (!is_int($v) && !is_float($v)) {
                throw NbodyException::invalidInput($name, 'the array holds only numbers');
            }
            $c[$i++] = $isFloat ? (float) $v : (int) $v;
        }
        return $c;
    }

    /** @param list<array{0: array, 1: \FFI\CData, 2: int}> $outs */
    private static function collect(string $symbol, array $outs): mixed
    {
        $fields = [];
        foreach ($outs as [$entry, $c, $count]) {
            [$kind, $name, $ctype, $size] = $entry;
            if ($kind === 'M') {
                $fields[self::field($name)] = self::measured($c);
            } elseif ($kind === 'U') {
                $fields[self::field($name)] = new Result([
                    'length' => self::measured($c->length),
                    'mass' => self::measured($c->mass),
                    'time' => self::measured($c->time),
                ]);
            } else {
                $list = [];
                for ($i = 0; $i < $count; ++$i) {
                    $list[] = $c[$i];
                }
                $scalar = $kind === 'out' && $count === 1;
                $fields[self::field($name)] = $scalar ? $list[0] : $list;
            }
        }
        if (count($fields) === 1) {
            $only = reset($fields);
            if ($only instanceof Result && str_contains($symbol, 'henon_units')) {
                return $only;
            }
            return $only;
        }
        return new Result($fields);
    }

    private static function measured(\FFI\CData $c): Measured
    {
        return new Measured((float) $c->value, (float) $c->std_dev, (int) $c->note);
    }

    private static function field(string $name): string
    {
        if ($name === 'out') {
            return 'value';
        }
        $name = str_starts_with($name, 'out_') ? substr($name, 4) : $name;
        $parts = explode('_', $name);
        return $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
    }
}
