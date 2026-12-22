package com.ricemath.mie;

/** Plain Java checks for the native binding. */
public final class BindingTest {
    private BindingTest() {}

    /** Run the binding checks.
     * @param args unused
     */
    public static void main(String[] args) {
        if (!(Mie.sizeParameter(0.5, 0.55, 1.0) > 0)) {
            throw new AssertionError("size parameter");
        }
    }
}
