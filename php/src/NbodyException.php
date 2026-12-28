<?php

declare(strict_types=1);

namespace RiceMath\Nbody;

/** The one exception of the package. It has the fields of the C error detail. */
final class NbodyException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $field,
        public readonly string $reason,
        public readonly int $argument = -1,
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        $text = $kind->name . ($field === '' ? '' : ", field $field") . ($reason === '' ? '' : ": $reason");
        parent::__construct($text, $kind->value);
    }

    /** An error that the PHP code finds before it calls C. */
    public static function invalidInput(string $field, string $reason): self
    {
        return new self(ErrorKind::InvalidInput, $field, $reason);
    }

    /** An error for a library that was not found. */
    public static function library(string $reason): self
    {
        return new self(ErrorKind::Library, '', $reason);
    }

    /** Read the error detail record that the C call filled. */
    public static function fromDetail(int $code, int $kind, \FFI\CData $d): self
    {
        $set = (int) $d->set;
        $field = \FFI::string($d->field);
        $reason = \FFI::string($d->reason);
        return new self(
            ErrorKind::fromKind($kind),
            $field,
            $reason,
            ($code >> 8) - 1,
            ($set & 1) !== 0 ? (int) $d->expected : null,
            ($set & 2) !== 0 ? (int) $d->found : null,
            ($set & 4) !== 0 ? (int) $d->index : null,
            ($set & 8) !== 0 ? (float) $d->expected_value : null,
            ($set & 16) !== 0 ? (float) $d->found_value : null,
        );
    }
}
