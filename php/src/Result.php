<?php

declare(strict_types=1);

namespace RiceMath\Nbody;

/** The named outputs of a call. Read a field as a property: $result->pos. */
final readonly class Result
{
    /** @param array<string, mixed> $fields */
    public function __construct(public array $fields)
    {
    }

    public function __get(string $name): mixed
    {
        if (!array_key_exists($name, $this->fields)) {
            throw new \OutOfBoundsException("no result field $name");
        }
        return $this->fields[$name];
    }

    public function __isset(string $name): bool
    {
        return array_key_exists($name, $this->fields);
    }
}
