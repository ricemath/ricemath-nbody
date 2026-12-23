package com.ricemath.nbody;

import java.util.OptionalDouble;
import java.util.OptionalLong;

/** Raised when the C library rejects a call, or when the library cannot be loaded. */
public final class NBodyException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The error category. */
    private final ErrorKind kind;
    /** The C argument index, or -1 for a Java check. */
    private final int argument;
    /** The invalid field name. */
    private final String field;
    /** The reason that the call failed. */
    private final String reason;
    private final transient Long expected;
    private final transient Long found;
    private final transient Long index;
    private final transient Double expectedValue;
    private final transient Double foundValue;

    NBodyException(ErrorKind kind, int argument, String field, String reason, Long expected, Long found,
        Long index, Double expectedValue, Double foundValue, String name) {
        super(name + ", field " + field + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.argument = argument;
        this.field = field;
        this.reason = reason;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
    }

    NBodyException(ErrorKind kind, String field, String reason, Long expected, Long found) {
        this(kind, -1, field, reason, expected, found, null, null, null, kind.name());
    }

    NBodyException(ErrorKind kind, String field, String message) {
        super(message);
        this.kind = kind;
        this.argument = -1;
        this.field = field;
        this.reason = message;
        this.expected = null;
        this.found = null;
        this.index = null;
        this.expectedValue = null;
        this.foundValue = null;
    }

    /**
     * Gives the error kind.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Gives the zero-based position of the argument that the C library names, or -1.
     *
     * @return the position
     */
    public int argument() {
        return argument;
    }

    /**
     * Gives the name of the field that the C library names.
     *
     * @return the field name, empty when none
     */
    public String field() {
        return field;
    }

    /**
     * Gives the reason text of the C library.
     *
     * @return the reason, empty when none
     */
    public String reason() {
        return reason;
    }

    /**
     * Gives the expected count or size, when the library sets it.
     *
     * @return the value or empty
     */
    public OptionalLong expected() {
        return expected == null ? OptionalLong.empty() : OptionalLong.of(expected);
    }

    /**
     * Gives the found count or size, when the library sets it.
     *
     * @return the value or empty
     */
    public OptionalLong found() {
        return found == null ? OptionalLong.empty() : OptionalLong.of(found);
    }

    /**
     * Gives the index of the bad element, when the library sets it.
     *
     * @return the value or empty
     */
    public OptionalLong index() {
        return index == null ? OptionalLong.empty() : OptionalLong.of(index);
    }

    /**
     * Gives the expected value, when the library sets it.
     *
     * @return the value or empty
     */
    public OptionalDouble expectedValue() {
        return expectedValue == null ? OptionalDouble.empty() : OptionalDouble.of(expectedValue);
    }

    /**
     * Gives the found value, when the library sets it.
     *
     * @return the value or empty
     */
    public OptionalDouble foundValue() {
        return foundValue == null ? OptionalDouble.empty() : OptionalDouble.of(foundValue);
    }
}
