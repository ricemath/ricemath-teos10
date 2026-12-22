package com.ricemath.teos10;

/**
 * Thrown when the library rejects an input or cannot give a value. It holds the kind of the error
 * and the fields of the error detail of the C library.
 */
public final class Teos10Exception extends RuntimeException {
    private static final long serialVersionUID = 1L;

    private final ErrorKind kind;
    private final int position;
    private final Long expected;
    private final Long found;
    private final Long index;
    private final Double expectedValue;
    private final Double foundValue;
    private final String field;
    private final String reason;

    Teos10Exception(ErrorKind kind, int position, Long expected, Long found, Long index,
            Double expectedValue, Double foundValue, String field, String reason) {
        super(kind + (field.isEmpty() ? "" : " in " + field) + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.position = position;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
        this.field = field;
        this.reason = reason;
    }

    /**
     * Returns the kind of the error.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Returns the zero-based position of the failed argument or pair, or -1 when there is none.
     *
     * @return the position
     */
    public int position() {
        return position;
    }

    /**
     * Returns the expected count, or null when the library did not set it.
     *
     * @return the expected count
     */
    public Long expected() {
        return expected;
    }

    /**
     * Returns the count found, or null when the library did not set it.
     *
     * @return the count found
     */
    public Long found() {
        return found;
    }

    /**
     * Returns the index of the failed element, or null when the library did not set it.
     *
     * @return the index
     */
    public Long index() {
        return index;
    }

    /**
     * Returns the expected value, or null when the library did not set it.
     *
     * @return the expected value
     */
    public Double expectedValue() {
        return expectedValue;
    }

    /**
     * Returns the value found, or null when the library did not set it.
     *
     * @return the value found
     */
    public Double foundValue() {
        return foundValue;
    }

    /**
     * Returns the name of the failed argument, or an empty text.
     *
     * @return the field name
     */
    public String field() {
        return field;
    }

    /**
     * Returns the reason in plain words, or an empty text.
     *
     * @return the reason
     */
    public String reason() {
        return reason;
    }
}
