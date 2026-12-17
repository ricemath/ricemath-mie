*> The struct rm_mie_error_detail of capi/include/ricemath_mie.h (208 bytes).
*> Pass it BY REFERENCE as the last argument of every function.
01  DET.
    05 DET-CODE PIC S9(9) COMP-5.
    05 DET-SET PIC 9(9) COMP-5.
    05 DET-EXPECTED PIC 9(18) COMP-5.
    05 DET-FOUND PIC 9(18) COMP-5.
    05 DET-INDEX PIC 9(18) COMP-5.
    05 DET-EXPECTED-VALUE COMP-2.
    05 DET-FOUND-VALUE COMP-2.
    05 DET-FIELD PIC X(32).
    05 DET-REASON PIC X(128).
