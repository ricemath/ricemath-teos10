<?php

declare(strict_types=1);

namespace RiceMath\Teos10;

/** The one exception of the package. It has the fields of the C error detail. */
final class Teos10Exception extends \RuntimeException
{
    public function __construct(
        string $message,
        public readonly ErrorKind $kind,
        public readonly int $status = 0,
        public readonly ?int $position = null,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        parent::__construct($message, $status);
    }

    /** Make the exception of a failed call from its status code and its detail record. */
    public static function fromDetail(int $status, \FFI\CData $d): self
    {
        $set = (int) $d->set;
        $field = \FFI::string($d->field);
        $reason = \FFI::string($d->reason);
        $position = ($status >> 8) > 0 ? ($status >> 8) - 1 : null;
        $kind = ErrorKind::fromCode($status);
        $text = $kind->name . ($field !== '' ? ' (' . $field . ')' : '')
            . ($reason !== '' ? ': ' . $reason : '');
        return new self(
            $text,
            $kind,
            $status,
            $position,
            $field,
            $reason,
            ($set & 1) !== 0 ? (int) $d->expected : null,
            ($set & 2) !== 0 ? (int) $d->found : null,
            ($set & 4) !== 0 ? (int) $d->index : null,
            ($set & 8) !== 0 ? (float) $d->expected_value : null,
            ($set & 16) !== 0 ? (float) $d->found_value : null,
        );
    }

    /** Make the exception of a fault of the package. */
    public static function other(string $message): self
    {
        return new self($message, ErrorKind::Other);
    }
}
