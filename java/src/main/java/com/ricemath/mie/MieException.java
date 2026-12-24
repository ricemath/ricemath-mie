package com.ricemath.mie;

/** A rejected native call, including all caller-owned C error detail fields. */
public final class MieException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The C library's error categories. */
    public enum Kind {
        /** Success, used only by the C code decoder. */ OK,
        /** An input is invalid. */ INVALID_INPUT,
        /** No finite result exists. */ NO_VALUE,
        /** A required C pointer was null. */ NULL_POINTER,
        /** The native calculation panicked. */ PANIC,
        /** An error category unknown to this binding. */ UNKNOWN_ERROR,
        /** A standard deviation is negative, infinite or NaN. */ BAD_STD_DEV,
        /** The correlation matrix is not valid. */ BAD_CORRELATION,
        /** Every output is unavailable. */ UNAVAILABLE
    }

    /** Error category. */ public final Kind kind;
    /** Validity flags: expected=1, found=2, index=4, expectedValue=8, foundValue=16. */ public final int set;
    /** Required count, when set bit 1 is present. */ public final long expected;
    /** Actual count, when set bit 2 is present. */ public final long found;
    /** Offending index, when set bit 4 is present. */ public final long index;
    /** Required value, when set bit 8 is present. */ public final double expectedValue;
    /** Actual value, when set bit 16 is present. */ public final double foundValue;
    /** Core argument name. */ public final String field;
    /** Native reason. */ public final String reason;
    /** Zero-based C argument position, or -1 when absent. */ public final int position;

    MieException(int code, int set, long expected, long found, long index,
                 double expectedValue, double foundValue, String field, String reason) {
        super(kindOf(code) + " " + field + ": " + reason + " [set=" + set
            + ", expected=" + expected + ", found=" + found + ", index=" + index
            + ", expectedValue=" + expectedValue + ", foundValue=" + foundValue + "]");
        this.kind = kindOf(code);
        this.position = (code >>> 8) - 1;
        this.set = set;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
        this.field = field;
        this.reason = reason;
    }

    static Kind kindOf(int code) {
        return switch (code & 255) {
            case 0 -> Kind.OK;
            case 1 -> Kind.INVALID_INPUT;
            case 2 -> Kind.NO_VALUE;
            case 3 -> Kind.NULL_POINTER;
            case 4 -> Kind.PANIC;
            case 6 -> Kind.BAD_STD_DEV;
            case 7 -> Kind.BAD_CORRELATION;
            case 8 -> Kind.UNAVAILABLE;
            default -> Kind.UNKNOWN_ERROR;
        };
    }
}
