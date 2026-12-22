package com.ricemath.quad;

import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.*;

/** An error returned by the C library, with a copy of all detail fields. */
public final class QuadException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** Error classification. */
    public final Quad.ErrorKind kind;
    /** Encoded C error, for diagnostics. */
    public final int code;
    /** Bit mask of the fields present. */
    public final int set;
    /** Expected count, unsigned bits. */
    public final long expected;
    /** Observed count, unsigned bits. */
    public final long found;
    /** Offending index, unsigned bits. */
    public final long index;
    /** Expected numeric value. */
    public final double expectedValue;
    /** Observed numeric value. */
    public final double foundValue;
    /** Argument name, or empty. */
    public final String field;
    /** Explanation, or empty. */
    public final String reason;
    QuadException(int code, MemorySegment detail) {
        super(Quad.errorKind(code) + " field=" + detail.getString(48)
            + " reason=" + detail.getString(80) + " set=" + detail.get(JAVA_INT, 4)
            + " expected=" + detail.get(JAVA_LONG, 8) + " found=" + detail.get(JAVA_LONG, 16)
            + " index=" + detail.get(JAVA_LONG, 24) + " expectedValue=" + detail.get(JAVA_DOUBLE, 32)
            + " foundValue=" + detail.get(JAVA_DOUBLE, 40));
        this.kind = Quad.errorKind(code);
        this.code = code;
        set = detail.get(JAVA_INT, 4);
        expected = detail.get(JAVA_LONG, 8); found = detail.get(JAVA_LONG, 16);
        index = detail.get(JAVA_LONG, 24);
        expectedValue = detail.get(JAVA_DOUBLE, 32); foundValue = detail.get(JAVA_DOUBLE, 40);
        field = detail.getString(48); reason = detail.getString(80);
    }
}
