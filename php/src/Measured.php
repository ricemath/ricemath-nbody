<?php

declare(strict_types=1);

namespace RiceMath\Nbody;

/** A number with a standard deviation and a note. The note is 0 when there is nothing to report. */
final readonly class Measured
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note = 0,
    ) {
    }

    /** A number without uncertainty. */
    public static function exact(float $value): self
    {
        return new self($value, 0.0);
    }

    /** The kind of the note: 0 none, 1 near_limit, 2 unavailable. */
    public function noteKind(): int
    {
        return $this->note & 255;
    }

    /** False when value and stdDev are NaN because the library gave no valid deviation. */
    public function isAvailable(): bool
    {
        return $this->noteKind() !== 2;
    }

    /** The text of the note, from the C library. */
    public function noteText(): string
    {
        return NBody::noteText($this->note);
    }
}
