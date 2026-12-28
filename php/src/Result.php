<?php

declare(strict_types=1);

namespace RiceMath\Teos10;

/** A result with its standard deviation and its note. */
final readonly class Result
{
    /**
     * @param int $note 0 for none, 1 near_limit, 2 unavailable (value and stdDev are NaN);
     *                  the code is the kind plus 256 times (input position + 1)
     * @param list<float>|null $gradient the derivatives with respect to the inputs
     */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public ?string $noteText,
        public ?array $gradient = null,
    ) {
    }
}
