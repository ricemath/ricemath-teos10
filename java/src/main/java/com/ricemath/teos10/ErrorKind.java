package com.ricemath.teos10;

/** The kind of an error of the library. */
public enum ErrorKind {
    /** An input is outside the domain of the function. */
    INVALID_INPUT,
    /** The function has no value for these inputs. */
    NO_VALUE,
    /** An iteration did not reach its limit. */
    NO_CONVERGENCE,
    /** A required pointer was null. */
    NULL_POINTER,
    /** The library stopped inside a call. */
    PANIC,
    /** A standard deviation is negative, infinite or NaN. */
    INVALID_STD_DEV,
    /** The standard deviation of an output cannot be given. */
    STD_DEV_UNAVAILABLE,
    /** The library gave a kind that this package does not know. */
    UNKNOWN_ERROR;

    static ErrorKind fromNumber(int kind) {
        return switch (kind) {
            case 1 -> INVALID_INPUT;
            case 2 -> NO_VALUE;
            case 3 -> NO_CONVERGENCE;
            case 4 -> NULL_POINTER;
            case 5 -> PANIC;
            case 7 -> INVALID_STD_DEV;
            case 8 -> STD_DEV_UNAVAILABLE;
            default -> UNKNOWN_ERROR;
        };
    }
}
