package com.ricemath.mie;

/** Check loader paths in a fresh process, before native class initialization. */
public final class LoaderTest {
    private LoaderTest() {}

    /** Exercise a configured loader path.
     * @param args success or failure
     */
    public static void main(String[] args) {
        try {
            if (Mie.version().isBlank()) throw new AssertionError("empty version");
            if (!args[0].equals("success")) throw new AssertionError("missing library accepted");
        } catch (UnsatisfiedLinkError error) {
            if (!args[0].equals("failure")) throw error;
            if (!error.getMessage().contains("ricemath.mie.lib")
                || !error.getMessage().contains(System.mapLibraryName("ricemath_mie_capi"))) {
                throw new AssertionError("incomplete loader diagnostic", error);
            }
        }
        System.out.println("loader " + args[0] + ": OK");
    }
}
