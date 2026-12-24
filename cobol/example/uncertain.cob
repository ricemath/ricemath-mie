*> The fog droplet of fog.cob with measured inputs: a plain call, then the same call with -U.
*> Then a point near a limit: the result is valid and the note text names the input.
IDENTIFICATION DIVISION.
PROGRAM-ID. UNCERTAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMDETAIL.
COPY RMUNCERT.
01  RC PIC S9(9) COMP-5.
01  NO-PTR USAGE POINTER VALUE NULL.
01  X-PLAIN COMP-2.
01  R-IN COMP-2.
01  W-IN COMP-2.
01  N-IN COMP-2.
01  SHOWN PIC -ZZ9.9999.
01  TEXT-LEN PIC 9(4).
PROCEDURE DIVISION.
MAIN.
    *> The plain call: unchanged.
    MOVE 5.0 TO R-IN
    MOVE 0.55 TO W-IN
    MOVE 1.0 TO N-IN
    CALL STATIC "rm_mie_size_parameter" USING BY VALUE R-IN BY VALUE W-IN
        BY VALUE N-IN BY REFERENCE X-PLAIN BY REFERENCE DET RETURNING RC
    MOVE X-PLAIN TO SHOWN
    DISPLAY "plain size parameter " SHOWN
    *> The call with uncertainty: values, standard deviations, arrays by reference.
    MOVE 5.0 TO RMU-V(1)
    MOVE 0.55 TO RMU-V(2)
    MOVE 1.0 TO RMU-V(3)
    MOVE 0.1 TO RMU-S(1)
    MOVE 0.005 TO RMU-S(2)
    MOVE 0 TO RMU-S(3)
    CALL RM-SIZE-PARAMETER-U USING RMU-V(1) RMU-S(1) BY VALUE NO-PTR
        BY REFERENCE RMU-OUT-V(1) RMU-OUT-S(1) RMU-OUT-NOTE(1) RMU-GRAD(1) DET
        RETURNING RC
    IF RC NOT = 0 OR RMU-OUT-V(1) NOT = X-PLAIN OR RMU-OUT-NOTE(1) NOT = 0
        DISPLAY "size parameter with uncertainty failed, status " RC
        STOP RUN
    END-IF
    MOVE RMU-OUT-V(1) TO SHOWN
    DISPLAY "measured size parameter " SHOWN
    MOVE RMU-OUT-S(1) TO SHOWN
    DISPLAY "standard deviation " SHOWN
    *> Near a corner of the sampling formula: status 0, a note, and its text.
    MOVE 0.0005 TO RMU-V(1)
    MOVE 0.25 TO RMU-V(2)
    MOVE 0.001 TO RMU-S(1)
    MOVE 0.001 TO RMU-S(2)
    *> A dynamic CALL name is limited to 31 characters, so this long C name is a static literal (compile with -fstatic-call).
    CALL STATIC "rm_mie_henyey_greenstein_sample_propagate" USING RMU-V(1) RMU-S(1) BY VALUE NO-PTR
        BY REFERENCE RMU-OUT-V(1) RMU-OUT-S(1) RMU-OUT-NOTE(1) RMU-GRAD(1) DET
        RETURNING RC
    IF RC NOT = 0
        DISPLAY "sample failed, status " RC
        STOP RUN
    END-IF
    COMPUTE RMU-NOTE-KIND(1) = FUNCTION MOD(RMU-OUT-NOTE(1), 256)
    COMPUTE RMU-NOTE-INPUT(1) = RMU-OUT-NOTE(1) / 256
    IF RMU-NOTE-KIND(1) NOT = RM-MIE-NOTE-NEAR-LIMIT
        DISPLAY "expected a near_limit note, note " RMU-OUT-NOTE(1)
        STOP RUN
    END-IF
    CALL STATIC "rm_mie_note_text" USING BY VALUE RMU-OUT-NOTE(1)
        RETURNING RMU-NOTE-PTR
    SET ADDRESS OF RMU-NOTE-TEXT TO RMU-NOTE-PTR
    MOVE 0 TO TEXT-LEN
    INSPECT RMU-NOTE-TEXT TALLYING TEXT-LEN FOR CHARACTERS BEFORE INITIAL LOW-VALUE
    DISPLAY "note on input " RMU-NOTE-INPUT(1) ": " RMU-NOTE-TEXT(1:TEXT-LEN)
    STOP RUN.
