*> Tests of the -U entries: the reference table, covariance, exact inputs, errors and notes.
*> Run from the repository root (the table is tests/data/uncertain_reference.tsv).
IDENTIFICATION DIVISION.
PROGRAM-ID. UNCERTAINTY.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT REF-FILE ASSIGN TO "tests/data/uncertain_reference.tsv"
        ORGANIZATION LINE SEQUENTIAL.
DATA DIVISION.
FILE SECTION.
FD  REF-FILE.
01  REF-REC PIC X(300).
WORKING-STORAGE SECTION.
COPY RMDETAIL.
COPY RMCONST.
COPY RMUNCERT.
01  RC PIC S9(9) COMP-5.
01  KIND PIC S9(9) COMP-5.
01  NO-PTR USAGE POINTER VALUE NULL.
01  FAILURES PIC 9(6) VALUE 0.
01  ROWS PIC 9(6) VALUE 0.
01  EOF-FLAG PIC X VALUE "N".
01  F-NAME PIC X(60).
01  F-INPUTS PIC X(120).
01  F-IDX PIC X(8).
01  F-WANT PIC X(60).
01  F-PART PIC X(40) OCCURS 3.
01  NPARTS PIC 9(4).
01  NAME-LEN PIC 9(4).
01  FN-NAME PIC X(60).
01  PROC-NAME PIC X(100).
01  OUT-K PIC 9(4).
01  IDX PIC 9(4).
01  WANT COMP-2.
01  GOT COMP-2.
01  TOL COMP-2.
01  PLAIN COMP-2.
01  WORK-LEN PIC 9(18) COMP-5.
01  WORK-BUF PIC X(16000).
01  NAN-BYTES PIC X(8) VALUE X"000000000000F87F".
01  NAN-VAL REDEFINES NAN-BYTES COMP-2.
01  INF-BYTES PIC X(8) VALUE X"000000000000F07F".
01  INF-VAL REDEFINES INF-BYTES COMP-2.
01  VAR-SUM COMP-2.
01  SD-WANT COMP-2.
01  I PIC 9(4).
01  J PIC 9(4).
01  TEXT-LEN PIC 9(4).
PROCEDURE DIVISION.
MAIN.
    PERFORM CHECK-REFERENCE
    PERFORM CHECK-COVARIANCE
    PERFORM CHECK-EXACT
    PERFORM CHECK-ERRORS
    PERFORM CHECK-NOTES
    IF FAILURES NOT = 0
        DISPLAY "FAILED: " FAILURES " checks"
        MOVE 1 TO RETURN-CODE
    ELSE
        DISPLAY "cobol uncertainty tests passed (" ROWS " reference rows)"
    END-IF
    STOP RUN.

*> The gradient of each row of the table: values, standard deviations and gradient.
CHECK-REFERENCE.
    OPEN INPUT REF-FILE
    PERFORM UNTIL EOF-FLAG = "Y"
        READ REF-FILE
            AT END MOVE "Y" TO EOF-FLAG
            NOT AT END
                IF REF-REC(1:1) NOT = "#" AND REF-REC NOT = SPACES
                    PERFORM CHECK-ROW
                END-IF
        END-READ
    END-PERFORM
    CLOSE REF-FILE
    IF ROWS < 100
        DISPLAY "FAILED: too few reference rows " ROWS
        ADD 1 TO FAILURES
    END-IF.

CHECK-ROW.
    MOVE SPACES TO F-PART(1) F-PART(2) F-PART(3)
    UNSTRING REF-REC DELIMITED BY X"09"
        INTO F-NAME F-INPUTS F-IDX F-WANT
    MOVE 0 TO NPARTS
    UNSTRING F-INPUTS DELIMITED BY ";"
        INTO F-PART(1) F-PART(2) F-PART(3) TALLYING IN NPARTS
    MOVE 0 TO NAME-LEN
    INSPECT F-NAME TALLYING NAME-LEN FOR CHARACTERS BEFORE INITIAL SPACE
    MOVE 1 TO OUT-K
    MOVE F-NAME TO FN-NAME
    IF NAME-LEN > 3 AND F-NAME(NAME-LEN - 2:3) = "_re"
        MOVE SPACES TO FN-NAME
        MOVE F-NAME(1:NAME-LEN - 3) TO FN-NAME
    END-IF
    IF NAME-LEN > 3 AND F-NAME(NAME-LEN - 2:3) = "_im"
        MOVE SPACES TO FN-NAME
        MOVE F-NAME(1:NAME-LEN - 3) TO FN-NAME
        MOVE 2 TO OUT-K
    END-IF
    MOVE SPACES TO PROC-NAME
    STRING "rm_mie_" DELIMITED BY SIZE
        FN-NAME DELIMITED BY SPACE
        "_propagate" DELIMITED BY SIZE INTO PROC-NAME
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
        MOVE 0 TO RMU-V(I)
        MOVE 0 TO RMU-S(I)
    END-PERFORM
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NPARTS
        COMPUTE RMU-V(I) = FUNCTION NUMVAL-F(F-PART(I))
    END-PERFORM
    *> libcob resolves a dynamic CALL name only up to 31 characters, so each long C name is a static literal (compile with -fstatic-call).
    EVALUATE PROC-NAME
        WHEN "rm_mie_anomalous_diffraction_q_abs_propagate"
            CALL STATIC "rm_mie_anomalous_diffraction_q_abs_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN "rm_mie_anomalous_diffraction_q_ext_propagate"
            CALL STATIC "rm_mie_anomalous_diffraction_q_ext_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN "rm_mie_cross_section_propagate"
            CALL STATIC "rm_mie_cross_section_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN "rm_mie_efficiency_from_cross_section_propagate"
            CALL STATIC "rm_mie_efficiency_from_cross_section_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN "rm_mie_henyey_greenstein_phase_propagate"
            CALL STATIC "rm_mie_henyey_greenstein_phase_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN "rm_mie_henyey_greenstein_sample_propagate"
            CALL STATIC "rm_mie_henyey_greenstein_sample_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN "rm_mie_mass_extinction_coefficient_propagate"
            CALL STATIC "rm_mie_mass_extinction_coefficient_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN "rm_mie_radius_from_size_parameter_propagate"
            CALL STATIC "rm_mie_radius_from_size_parameter_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN "rm_mie_rayleigh_phase_propagate"
            CALL STATIC "rm_mie_rayleigh_phase_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN "rm_mie_rayleigh_phase_sample_propagate"
            CALL STATIC "rm_mie_rayleigh_phase_sample_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN "rm_mie_rayleigh_q_abs_propagate"
            CALL STATIC "rm_mie_rayleigh_q_abs_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN "rm_mie_rayleigh_q_back_propagate"
            CALL STATIC "rm_mie_rayleigh_q_back_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN "rm_mie_rayleigh_q_ext_propagate"
            CALL STATIC "rm_mie_rayleigh_q_ext_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN "rm_mie_rayleigh_q_ext_second_order_propagate"
            CALL STATIC "rm_mie_rayleigh_q_ext_second_order_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN "rm_mie_rayleigh_q_sca_propagate"
            CALL STATIC "rm_mie_rayleigh_q_sca_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN "rm_mie_relative_index_propagate"
            CALL STATIC "rm_mie_relative_index_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN "rm_mie_size_parameter_propagate"
            CALL STATIC "rm_mie_size_parameter_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN "rm_mie_wavelength_from_size_parameter_propagate"
            CALL STATIC "rm_mie_wavelength_from_size_parameter_propagate"
            USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
                BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
                BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
            RETURNING RC
        WHEN OTHER
            MOVE -1 TO RC
    END-EVALUATE
    COMPUTE IDX = FUNCTION NUMVAL(F-IDX) + 1 + (OUT-K - 1) * NPARTS
    COMPUTE WANT = FUNCTION NUMVAL-F(F-WANT)
    IF RC NOT = 0
        DISPLAY "FAILED " F-NAME " status " RC
        ADD 1 TO FAILURES
    ELSE
        MOVE RMU-GRAD(IDX) TO GOT
        COMPUTE TOL = 1.0E-9 * FUNCTION MAX(FUNCTION ABS(WANT), 1.0E-12)
        IF FUNCTION ABS(GOT - WANT) > TOL OR RMU-OUT-S(OUT-K) NOT = 0
            DISPLAY "FAILED " F-NAME " " F-INPUTS " got " GOT " want " WANT
            ADD 1 TO FAILURES
        END-IF
    END-IF
    ADD 1 TO ROWS.

*> Nominal values equal the plain result bits; the variance is the full covariance sum.
CHECK-COVARIANCE.
    MOVE 0.5 TO RMU-V(1)
    MOVE 0.55 TO RMU-V(2)
    MOVE 1.33 TO RMU-V(3)
    MOVE 0.01 TO RMU-S(1)
    MOVE 0.02 TO RMU-S(2)
    MOVE 0.03 TO RMU-S(3)
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 9
        MOVE 0 TO RMU-R(I)
    END-PERFORM
    MOVE 1 TO RMU-R(1) RMU-R(5) RMU-R(9)
    MOVE 0.5 TO RMU-R(2) RMU-R(4)
    MOVE -0.25 TO RMU-R(6) RMU-R(8)
    CALL RM-SIZE-PARAMETER-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
        BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
        BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
        RETURNING RC
    IF RC NOT = 0
        DISPLAY "FAILED covariance status " RC
        ADD 1 TO FAILURES
    ELSE
        CALL STATIC "rm_mie_size_parameter" USING BY VALUE RMU-V(1)
            BY VALUE RMU-V(2) BY VALUE RMU-V(3) BY REFERENCE PLAIN BY REFERENCE DET
            RETURNING RC
        IF PLAIN NOT = RMU-OUT-V(1)
            DISPLAY "FAILED plain bits " PLAIN " " RMU-OUT-V(1)
            ADD 1 TO FAILURES
        END-IF
        MOVE 0 TO VAR-SUM
        PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
            PERFORM VARYING J FROM 1 BY 1 UNTIL J > 3
                COMPUTE VAR-SUM = VAR-SUM + RMU-GRAD(I) * RMU-GRAD(J)
                    * RMU-S(I) * RMU-S(J) * RMU-R((I - 1) * 3 + J)
            END-PERFORM
        END-PERFORM
        COMPUTE SD-WANT = FUNCTION SQRT(VAR-SUM)
        IF FUNCTION ABS(SD-WANT - RMU-OUT-S(1)) > 1.0E-12 * SD-WANT
            DISPLAY "FAILED covariance sd " RMU-OUT-S(1) " want " SD-WANT
            ADD 1 TO FAILURES
        END-IF
    END-IF
    *> Without a correlation the inputs are independent.
    CALL RM-SIZE-PARAMETER-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
        BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
        BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
        RETURNING RC
    MOVE 0 TO VAR-SUM
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
        COMPUTE VAR-SUM = VAR-SUM + (RMU-GRAD(I) * RMU-S(I)) ** 2
    END-PERFORM
    COMPUTE SD-WANT = FUNCTION SQRT(VAR-SUM)
    IF RC NOT = 0 OR FUNCTION ABS(SD-WANT - RMU-OUT-S(1)) > 1.0E-12 * SD-WANT
        DISPLAY "FAILED independent sd " RMU-OUT-S(1) " want " SD-WANT
        ADD 1 TO FAILURES
    END-IF.

*> Partly exact inputs drop out of the variance; entirely exact inputs give zero.
CHECK-EXACT.
    MOVE 0 TO RMU-S(2) RMU-S(3)
    MOVE 0.01 TO RMU-S(1)
    CALL RM-SIZE-PARAMETER-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
        BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
        BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
        RETURNING RC
    COMPUTE SD-WANT = FUNCTION ABS(RMU-GRAD(1)) * 0.01
    IF RC NOT = 0 OR FUNCTION ABS(SD-WANT - RMU-OUT-S(1)) > 1.0E-12 * SD-WANT
        DISPLAY "FAILED partly exact " RMU-OUT-S(1) " want " SD-WANT
        ADD 1 TO FAILURES
    END-IF
    MOVE 0 TO RMU-S(1)
    CALL RM-SIZE-PARAMETER-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
        BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
        BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
        RETURNING RC
    IF RC NOT = 0 OR RMU-OUT-S(1) NOT = 0
        DISPLAY "FAILED exact " RMU-OUT-S(1)
        ADD 1 TO FAILURES
    END-IF.

*> Bad standard deviations and a plain error are named by status and field.
CHECK-ERRORS.
    MOVE 0.01 TO RMU-S(1) RMU-S(2) RMU-S(3)
    MOVE -0.01 TO RMU-S(2)
    PERFORM CALL-SIZE
    PERFORM EXPECT-STD-DEV
    MOVE NAN-VAL TO RMU-S(2)
    PERFORM CALL-SIZE
    PERFORM EXPECT-STD-DEV
    MOVE INF-VAL TO RMU-S(2)
    PERFORM CALL-SIZE
    PERFORM EXPECT-STD-DEV
    MOVE 0.01 TO RMU-S(2)
    *> An invalid nominal value is a plain invalid_input error naming the input.
    MOVE -0.5 TO RMU-V(1)
    PERFORM CALL-SIZE
    CALL STATIC "rm_mie_error_kind" USING BY VALUE RC RETURNING KIND
    IF KIND NOT = RM-MIE-INVALID-INPUT OR DET-FIELD(1:6) NOT = "radius"
        DISPLAY "FAILED invalid nominal " RC " " DET-FIELD(1:12)
        ADD 1 TO FAILURES
    END-IF
    MOVE 0.5 TO RMU-V(1).

CALL-SIZE.
    CALL RM-SIZE-PARAMETER-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
        BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
        BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET
        RETURNING RC.

EXPECT-STD-DEV.
    CALL STATIC "rm_mie_error_kind" USING BY VALUE RC RETURNING KIND
    IF KIND NOT = RM-MIE-BAD-STD-DEV OR DET-FIELD(1:7) NOT = "std_dev"
        DISPLAY "FAILED bad std_dev " RC " " DET-FIELD(1:12)
        ADD 1 TO FAILURES
    END-IF.

*> Near a limit the result is valid (status 0) and the note names the input.
CHECK-NOTES.
    MOVE 0.0005 TO RMU-V(1)
    MOVE 0.25 TO RMU-V(2)
    MOVE 0.001 TO RMU-S(1)
    MOVE 0.001 TO RMU-S(2)
    CALL STATIC "rm_mie_henyey_greenstein_sample_propagate" USING BY REFERENCE RMU-V(1)
        BY REFERENCE RMU-S(1) BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1)
        BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
        BY REFERENCE DET RETURNING RC
    COMPUTE RMU-NOTE-KIND(1) = FUNCTION MOD(RMU-OUT-NOTE(1), 256)
    COMPUTE RMU-NOTE-INPUT(1) = RMU-OUT-NOTE(1) / 256
    IF RC NOT = 0 OR RMU-NOTE-KIND(1) NOT = RM-MIE-NOTE-NEAR-LIMIT
        OR RMU-NOTE-INPUT(1) NOT = 1
        DISPLAY "FAILED near limit " RC " " RMU-OUT-NOTE(1)
        ADD 1 TO FAILURES
    ELSE
        CALL STATIC "rm_mie_note_text" USING BY VALUE RMU-OUT-NOTE(1)
            RETURNING RMU-NOTE-PTR
        SET ADDRESS OF RMU-NOTE-TEXT TO RMU-NOTE-PTR
        MOVE 0 TO TEXT-LEN
        INSPECT RMU-NOTE-TEXT TALLYING TEXT-LEN FOR CHARACTERS
            BEFORE INITIAL LOW-VALUE
        IF TEXT-LEN < 10 OR RMU-NOTE-TEXT(1:10) NOT = "near_limit"
            DISPLAY "FAILED note text: " RMU-NOTE-TEXT(1:TEXT-LEN)
            ADD 1 TO FAILURES
        END-IF
    END-IF.
