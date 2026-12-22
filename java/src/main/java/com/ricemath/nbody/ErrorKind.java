package com.ricemath.nbody;

/** The kind of an error of the C library. */
public enum ErrorKind {
    /** An input value or length is not valid. */
    INVALID_INPUT,
    /** The function has no value for this input. */
    NO_VALUE,
    /** A pointer was null. */
    NULL_POINTER,
    /** The library stopped a panic at the C boundary. */
    PANIC,
    /** The library gave a kind that this package does not know. */
    UNKNOWN_ERROR,
    /** The native library file could not be loaded. */
    LIBRARY_NOT_FOUND;

    /**
     * Maps the kind number of the C library to the enum.
     *
     * @param number the kind number, from 1 to 5
     * @return the kind
     */
    static ErrorKind fromNumber(int number) {
        return switch (number) {
            case 1 -> INVALID_INPUT;
            case 2 -> NO_VALUE;
            case 3 -> NULL_POINTER;
            case 4 -> PANIC;
            default -> UNKNOWN_ERROR;
        };
    }
}
