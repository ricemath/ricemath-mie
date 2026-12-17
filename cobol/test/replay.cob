*> Replays the reference results of the repository test cases, bit for bit.
*> RICEMATH_MIE_RESULTS names the result files, separated by ':' (see README.md).
*> Generated shape: every function is a CALL STATIC of the C library.
IDENTIFICATION DIVISION.
PROGRAM-ID. REPLAY.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT RESULTS-FILE ASSIGN TO DYNAMIC PATH-NOW
        ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS FS.
DATA DIVISION.
FILE SECTION.
FD  RESULTS-FILE.
01  RESULTS-LINE PIC X(30000).
WORKING-STORAGE SECTION.
COPY RMDETAIL.
COPY RMCONST.
01  FS PIC XX.
01  PATHS PIC X(4096).
01  PATH-NOW PIC X(1024).
01  PATH-PTR PIC 9(5).
01  PATH-LEN PIC 9(5).
01  ROWS PIC 9(9) VALUE 0.
01  FAILURES PIC 9(9) VALUE 0.
01  F-R PIC X(4).
01  F-PREC PIC X(8).
01  F-FN PIC X(64).
01  F-PLACE PIC X(64).
01  F-IN PIC X(30000).
01  F-SEL PIC X(16).
01  F-ST PIC X(16).
01  F-RES PIC X(30000).
01  F-FLD PIC X(32).
01  TABCH PIC X VALUE X"09".
01  NIN PIC 9(5).
01  NEXP PIC 9(5).
01  NGOT PIC 9(5).
01  I PIC 9(9).
01  J PIC 9(9).
01  NX PIC 9(18) COMP-5.
01  NW PIC 9(18) COMP-5.
01  NM PIC 9(18) COMP-5.
01  TL PIC 9(18) COMP-5 VALUE 12000.
01  WL PIC 9(18) COMP-5 VALUE 40000.
01  RC PIC S9(9) COMP-5.
01  CODE-WANT PIC S9(9).
01  WORKB PIC X(640000).
01  ARGT.
    05 ARGB OCCURS 3000 PIC X(8).
01  ARGD REDEFINES ARGT.
    05 ARGV COMP-2 OCCURS 3000.
01  GOTT.
    05 GOTB OCCURS 3000 PIC X(8).
01  GOTD REDEFINES GOTT.
    05 GOTV COMP-2 OCCURS 3000.
01  EXPT.
    05 EXPB OCCURS 3000 PIC X(8).
01  CARR.
    05 CE OCCURS 8.
        10 CF1 COMP-1.
        10 CF2 COMP-1.
01  CARD REDEFINES CARR.
    05 CAD COMP-2 OCCURS 8.
01  RES COMP-2.
01  TRE COMP-2.
01  TIM COMP-2.
01  RESF COMP-1.
01  OUTC.
    05 OUTC-RE COMP-2.
    05 OUTC-IM COMP-2.
01  OUTCF.
    05 OUTCF-RE COMP-1.
    05 OUTCF-IM COMP-1.
01  ADTAB.
    05 AD OCCURS 12000.
        10 AD-RE COMP-2.
        10 AD-IM COMP-2.
01  BDTAB.
    05 BD OCCURS 12000.
        10 BD-RE COMP-2.
        10 BD-IM COMP-2.
01  AFTAB.
    05 AF OCCURS 12000.
        10 AF-RE COMP-1.
        10 AF-IM COMP-1.
01  BFTAB.
    05 BF OCCURS 12000.
        10 BF-RE COMP-1.
        10 BF-IM COMP-1.
01  XSDTAB.
    05 XSD COMP-2 OCCURS 1000.
01  WSDTAB.
    05 WSD COMP-2 OCCURS 1000.
01  XSFTAB.
    05 XSF COMP-1 OCCURS 1000.
01  WSFTAB.
    05 WSF COMP-1 OCCURS 1000.
01  HEXSRC PIC X(16).
01  HEXOUT PIC X(8).
01  HEXPOS PIC 9(5).
01  HEXV PIC 9(5).
01  HEXN PIC 9(5).
01  SEL-N PIC 9(5).
01  SEL-TXT PIC X(8).
01  SEL-CH PIC X.
01  SEL-A PIC 9(1).
01  FLD-LEN PIC 9(3).
01  NAME-LEN PIC 9(3).
01  UNK PIC 9 VALUE 0.

PROCEDURE DIVISION.
MAIN.
    ACCEPT PATHS FROM ENVIRONMENT "RICEMATH_MIE_RESULTS"
    IF PATHS = SPACES
        DISPLAY "replay: set RICEMATH_MIE_RESULTS"
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    MOVE 1 TO PATH-PTR
    PERFORM UNTIL PATH-PTR > 4096 OR PATHS(PATH-PTR:) = SPACES
        MOVE SPACES TO PATH-NOW
        UNSTRING PATHS DELIMITED BY ":" OR SPACE
            INTO PATH-NOW WITH POINTER PATH-PTR
        PERFORM READ-FILE
    END-PERFORM
    DISPLAY "replay: " ROWS " cases, " FAILURES " failed"
    IF FAILURES > 0 OR ROWS = 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

READ-FILE.
    OPEN INPUT RESULTS-FILE
    IF FS NOT = "00"
        DISPLAY "replay: cannot open " PATH-NOW
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    PERFORM UNTIL FS NOT = "00"
        READ RESULTS-FILE
        IF FS = "00" AND RESULTS-LINE(1:1) = "R" AND RESULTS-LINE(2:1) = TABCH
            PERFORM REPLAY-ROW
        END-IF
    END-PERFORM
    CLOSE RESULTS-FILE.

REPLAY-ROW.
    MOVE SPACES TO F-IN F-RES F-SEL F-FLD
    UNSTRING RESULTS-LINE DELIMITED BY TABCH
        INTO F-R F-PREC F-FN F-PLACE F-IN F-SEL F-ST F-RES F-FLD
    END-UNSTRING
    ADD 1 TO ROWS
    PERFORM COUNT-INPUTS
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NIN
        MOVE F-IN(17 * I - 16:16) TO HEXSRC
        PERFORM HEX-TO-BYTES
        MOVE HEXOUT TO ARGB(I)
    END-PERFORM
    MOVE 0 TO NGOT RC UNK
    MOVE LOW-VALUES TO DET
    EVALUATE TRUE
        WHEN F-FN = "terms" AND F-PREC = "f64"
            PERFORM RUN-TERMS-F64
        WHEN F-FN = "terms" AND F-PREC = "f32"
            PERFORM RUN-TERMS-F32
        WHEN F-FN = "work_len" AND F-PREC = "f64"
            PERFORM RUN-WORK-LEN-F64
        WHEN F-FN = "work_len" AND F-PREC = "f32"
            PERFORM RUN-WORK-LEN-F32
        WHEN F-FN = "size_parameter" AND F-PREC = "f64"
            PERFORM RUN-SIZE-PARAMETER-F64
        WHEN F-FN = "size_parameter" AND F-PREC = "f32"
            PERFORM RUN-SIZE-PARAMETER-F32
        WHEN F-FN = "radius_from_size_parameter" AND F-PREC = "f64"
            PERFORM RUN-RADIUS-FROM-SIZE-PARAMETER-F64
        WHEN F-FN = "radius_from_size_parameter" AND F-PREC = "f32"
            PERFORM RUN-RADIUS-FROM-SIZE-PARAMETER-F32
        WHEN F-FN = "wavelength_from_size_parameter" AND F-PREC = "f64"
            PERFORM RUN-WAVELENGTH-FROM-SIZE-PARAMETER-F64
        WHEN F-FN = "wavelength_from_size_parameter" AND F-PREC = "f32"
            PERFORM RUN-WAVELENGTH-FROM-SIZE-PARAMETER-F32
        WHEN F-FN = "mass_extinction_coefficient" AND F-PREC = "f64"
            PERFORM RUN-MASS-EXTINCTION-COEFFICIENT-F64
        WHEN F-FN = "mass_extinction_coefficient" AND F-PREC = "f32"
            PERFORM RUN-MASS-EXTINCTION-COEFFICIENT-F32
        WHEN F-FN = "cross_section" AND F-PREC = "f64"
            PERFORM RUN-CROSS-SECTION-F64
        WHEN F-FN = "cross_section" AND F-PREC = "f32"
            PERFORM RUN-CROSS-SECTION-F32
        WHEN F-FN = "efficiency_from_cross_section" AND F-PREC = "f64"
            PERFORM RUN-EFFICIENCY-FROM-CROSS-SECTION-F64
        WHEN F-FN = "efficiency_from_cross_section" AND F-PREC = "f32"
            PERFORM RUN-EFFICIENCY-FROM-CROSS-SECTION-F32
        WHEN F-FN = "henyey_greenstein_phase" AND F-PREC = "f64"
            PERFORM RUN-HENYEY-GREENSTEIN-PHASE-F64
        WHEN F-FN = "henyey_greenstein_phase" AND F-PREC = "f32"
            PERFORM RUN-HENYEY-GREENSTEIN-PHASE-F32
        WHEN F-FN = "henyey_greenstein_sample" AND F-PREC = "f64"
            PERFORM RUN-HENYEY-GREENSTEIN-SAMPLE-F64
        WHEN F-FN = "henyey_greenstein_sample" AND F-PREC = "f32"
            PERFORM RUN-HENYEY-GREENSTEIN-SAMPLE-F32
        WHEN F-FN = "rayleigh_phase" AND F-PREC = "f64"
            PERFORM RUN-RAYLEIGH-PHASE-F64
        WHEN F-FN = "rayleigh_phase" AND F-PREC = "f32"
            PERFORM RUN-RAYLEIGH-PHASE-F32
        WHEN F-FN = "rayleigh_phase_sample" AND F-PREC = "f64"
            PERFORM RUN-RAYLEIGH-PHASE-SAMPLE-F64
        WHEN F-FN = "rayleigh_phase_sample" AND F-PREC = "f32"
            PERFORM RUN-RAYLEIGH-PHASE-SAMPLE-F32
        WHEN F-FN = "relative_index" AND F-PREC = "f64"
            PERFORM RUN-RELATIVE-INDEX-F64
        WHEN F-FN = "relative_index" AND F-PREC = "f32"
            PERFORM RUN-RELATIVE-INDEX-F32
        WHEN F-FN = "rayleigh_q_sca" AND F-PREC = "f64"
            PERFORM RUN-RAYLEIGH-Q-SCA-F64
        WHEN F-FN = "rayleigh_q_sca" AND F-PREC = "f32"
            PERFORM RUN-RAYLEIGH-Q-SCA-F32
        WHEN F-FN = "rayleigh_q_abs" AND F-PREC = "f64"
            PERFORM RUN-RAYLEIGH-Q-ABS-F64
        WHEN F-FN = "rayleigh_q_abs" AND F-PREC = "f32"
            PERFORM RUN-RAYLEIGH-Q-ABS-F32
        WHEN F-FN = "rayleigh_q_ext" AND F-PREC = "f64"
            PERFORM RUN-RAYLEIGH-Q-EXT-F64
        WHEN F-FN = "rayleigh_q_ext" AND F-PREC = "f32"
            PERFORM RUN-RAYLEIGH-Q-EXT-F32
        WHEN F-FN = "rayleigh_q_back" AND F-PREC = "f64"
            PERFORM RUN-RAYLEIGH-Q-BACK-F64
        WHEN F-FN = "rayleigh_q_back" AND F-PREC = "f32"
            PERFORM RUN-RAYLEIGH-Q-BACK-F32
        WHEN F-FN = "rayleigh_q_ext_second_order" AND F-PREC = "f64"
            PERFORM RUN-RAYLEIGH-Q-EXT-SECOND-ORDER-F64
        WHEN F-FN = "rayleigh_q_ext_second_order" AND F-PREC = "f32"
            PERFORM RUN-RAYLEIGH-Q-EXT-SECOND-ORDER-F32
        WHEN F-FN = "anomalous_diffraction_q_ext" AND F-PREC = "f64"
            PERFORM RUN-ANOMALOUS-DIFFRACTION-Q-EXT-F64
        WHEN F-FN = "anomalous_diffraction_q_ext" AND F-PREC = "f32"
            PERFORM RUN-ANOMALOUS-DIFFRACTION-Q-EXT-F32
        WHEN F-FN = "anomalous_diffraction_q_abs" AND F-PREC = "f64"
            PERFORM RUN-ANOMALOUS-DIFFRACTION-Q-ABS-F64
        WHEN F-FN = "anomalous_diffraction_q_abs" AND F-PREC = "f32"
            PERFORM RUN-ANOMALOUS-DIFFRACTION-Q-ABS-F32
        WHEN F-FN = "q_ext" AND F-PREC = "f64"
            PERFORM RUN-Q-EXT-F64
        WHEN F-FN = "q_ext" AND F-PREC = "f32"
            PERFORM RUN-Q-EXT-F32
        WHEN F-FN = "q_sca" AND F-PREC = "f64"
            PERFORM RUN-Q-SCA-F64
        WHEN F-FN = "q_sca" AND F-PREC = "f32"
            PERFORM RUN-Q-SCA-F32
        WHEN F-FN = "q_abs" AND F-PREC = "f64"
            PERFORM RUN-Q-ABS-F64
        WHEN F-FN = "q_abs" AND F-PREC = "f32"
            PERFORM RUN-Q-ABS-F32
        WHEN F-FN = "q_pr" AND F-PREC = "f64"
            PERFORM RUN-Q-PR-F64
        WHEN F-FN = "q_pr" AND F-PREC = "f32"
            PERFORM RUN-Q-PR-F32
        WHEN F-FN = "q_back" AND F-PREC = "f64"
            PERFORM RUN-Q-BACK-F64
        WHEN F-FN = "q_back" AND F-PREC = "f32"
            PERFORM RUN-Q-BACK-F32
        WHEN F-FN = "asymmetry" AND F-PREC = "f64"
            PERFORM RUN-ASYMMETRY-F64
        WHEN F-FN = "asymmetry" AND F-PREC = "f32"
            PERFORM RUN-ASYMMETRY-F32
        WHEN F-FN = "q_ext_optical_theorem" AND F-PREC = "f64"
            PERFORM RUN-Q-EXT-OPTICAL-THEOREM-F64
        WHEN F-FN = "q_ext_optical_theorem" AND F-PREC = "f32"
            PERFORM RUN-Q-EXT-OPTICAL-THEOREM-F32
        WHEN F-FN = "lidar_ratio" AND F-PREC = "f64"
            PERFORM RUN-LIDAR-RATIO-F64
        WHEN F-FN = "lidar_ratio" AND F-PREC = "f32"
            PERFORM RUN-LIDAR-RATIO-F32
        WHEN F-FN = "single_scattering_albedo" AND F-PREC = "f64"
            PERFORM RUN-SINGLE-SCATTERING-ALBEDO-F64
        WHEN F-FN = "single_scattering_albedo" AND F-PREC = "f32"
            PERFORM RUN-SINGLE-SCATTERING-ALBEDO-F32
        WHEN F-FN = "forward_amplitude" AND F-PREC = "f64"
            PERFORM RUN-FORWARD-AMPLITUDE-F64
        WHEN F-FN = "forward_amplitude" AND F-PREC = "f32"
            PERFORM RUN-FORWARD-AMPLITUDE-F32
        WHEN F-FN = "back_amplitude" AND F-PREC = "f64"
            PERFORM RUN-BACK-AMPLITUDE-F64
        WHEN F-FN = "back_amplitude" AND F-PREC = "f32"
            PERFORM RUN-BACK-AMPLITUDE-F32
        WHEN F-FN = "mueller_s11" AND F-PREC = "f64"
            PERFORM RUN-MUELLER-S11-F64
        WHEN F-FN = "mueller_s11" AND F-PREC = "f32"
            PERFORM RUN-MUELLER-S11-F32
        WHEN F-FN = "mueller_s12" AND F-PREC = "f64"
            PERFORM RUN-MUELLER-S12-F64
        WHEN F-FN = "mueller_s12" AND F-PREC = "f32"
            PERFORM RUN-MUELLER-S12-F32
        WHEN F-FN = "mueller_s33" AND F-PREC = "f64"
            PERFORM RUN-MUELLER-S33-F64
        WHEN F-FN = "mueller_s33" AND F-PREC = "f32"
            PERFORM RUN-MUELLER-S33-F32
        WHEN F-FN = "mueller_s34" AND F-PREC = "f64"
            PERFORM RUN-MUELLER-S34-F64
        WHEN F-FN = "mueller_s34" AND F-PREC = "f32"
            PERFORM RUN-MUELLER-S34-F32
        WHEN F-FN = "phase_function" AND F-PREC = "f64"
            PERFORM RUN-PHASE-FUNCTION-F64
        WHEN F-FN = "phase_function" AND F-PREC = "f32"
            PERFORM RUN-PHASE-FUNCTION-F32
        WHEN F-FN = "linear_polarization" AND F-PREC = "f64"
            PERFORM RUN-LINEAR-POLARIZATION-F64
        WHEN F-FN = "linear_polarization" AND F-PREC = "f32"
            PERFORM RUN-LINEAR-POLARIZATION-F32
        WHEN F-FN = "amplitude_s1" AND F-PREC = "f64"
            PERFORM RUN-AMPLITUDE-S1-F64
        WHEN F-FN = "amplitude_s1" AND F-PREC = "f32"
            PERFORM RUN-AMPLITUDE-S1-F32
        WHEN F-FN = "amplitude_s2" AND F-PREC = "f64"
            PERFORM RUN-AMPLITUDE-S2-F64
        WHEN F-FN = "amplitude_s2" AND F-PREC = "f32"
            PERFORM RUN-AMPLITUDE-S2-F32
        WHEN F-FN = "coefficients" AND F-PREC = "f64"
            PERFORM RUN-COEFFICIENTS-F64
        WHEN F-FN = "coefficients" AND F-PREC = "f32"
            PERFORM RUN-COEFFICIENTS-F32
        WHEN F-FN = "internal_coefficients" AND F-PREC = "f64"
            PERFORM RUN-INTERNAL-COEFFICIENTS-F64
        WHEN F-FN = "internal_coefficients" AND F-PREC = "f32"
            PERFORM RUN-INTERNAL-COEFFICIENTS-F32
        WHEN F-FN = "mean_q_ext" AND F-PREC = "f64"
            PERFORM RUN-MEAN-Q-EXT-F64
        WHEN F-FN = "mean_q_ext" AND F-PREC = "f32"
            PERFORM RUN-MEAN-Q-EXT-F32
        WHEN F-FN = "mean_q_sca" AND F-PREC = "f64"
            PERFORM RUN-MEAN-Q-SCA-F64
        WHEN F-FN = "mean_q_sca" AND F-PREC = "f32"
            PERFORM RUN-MEAN-Q-SCA-F32
        WHEN F-FN = "mean_q_abs" AND F-PREC = "f64"
            PERFORM RUN-MEAN-Q-ABS-F64
        WHEN F-FN = "mean_q_abs" AND F-PREC = "f32"
            PERFORM RUN-MEAN-Q-ABS-F32
        WHEN OTHER
            MOVE 1 TO UNK
    END-EVALUATE
    COMPUTE CODE-WANT = FUNCTION NUMVAL(F-ST)
    IF UNK = 1
        PERFORM COMPLAIN-UNKNOWN
    ELSE
        IF F-FN(1:5) = "mean_"
            COMPUTE RC = FUNCTION MOD(RC, 256)
            COMPUTE CODE-WANT = FUNCTION MOD(CODE-WANT, 256)
        END-IF
        IF RC NOT = CODE-WANT
            PERFORM COMPLAIN-STATUS
        ELSE
            IF RC NOT = 0
                PERFORM CHECK-FIELD
            ELSE
                PERFORM CHECK-RESULT
            END-IF
        END-IF
    END-IF.

COUNT-INPUTS.
    MOVE 0 TO NIN
    IF F-IN(1:1) NOT = "-" AND F-IN(1:1) NOT = SPACE
        MOVE 1 TO NIN
        INSPECT F-IN TALLYING NIN FOR ALL ","
    END-IF.

CHECK-FIELD.
    IF F-FLD NOT = "-" AND F-FLD NOT = SPACES
        MOVE 0 TO NAME-LEN
        INSPECT F-FLD TALLYING NAME-LEN FOR CHARACTERS BEFORE INITIAL SPACE
        IF DET-FIELD(1:NAME-LEN) NOT = F-FLD(1:NAME-LEN)
            OR DET-FIELD(NAME-LEN + 1:1) NOT = LOW-VALUE
            PERFORM COMPLAIN-FIELD
        END-IF
    END-IF.

CHECK-RESULT.
    MOVE 0 TO NEXP
    IF F-RES(1:1) NOT = "-"
        MOVE 1 TO NEXP
        INSPECT F-RES TALLYING NEXP FOR ALL ","
    END-IF
    IF NEXP NOT = NGOT
        PERFORM COMPLAIN-RESULT
    ELSE
        PERFORM VARYING I FROM 1 BY 1 UNTIL I > NEXP
            MOVE F-RES(17 * I - 16:16) TO HEXSRC
            PERFORM HEX-TO-BYTES
            IF HEXOUT NOT = GOTB(I)
                PERFORM COMPLAIN-RESULT
                EXIT PERFORM
            END-IF
        END-PERFORM
    END-IF.

*> Keeps the count, then one term of a or b, named "n:part" in the selection column.
SELECT-TERM.
    IF F-SEL(1:1) = "-"
        PERFORM ALL-TERMS
    ELSE
        MOVE 3 TO NGOT
        MOVE 0 TO SEL-N
        UNSTRING F-SEL DELIMITED BY ":" INTO SEL-TXT SEL-CH
        COMPUTE SEL-N = FUNCTION NUMVAL(SEL-TXT)
        PERFORM TERM-PAIR
        MOVE TRE TO GOTV(2)
        MOVE TIM TO GOTV(3)
    END-IF.

*> The expected list is the count, the terms a(1..n), then the terms b(1..n), as re and im.
ALL-TERMS.
    COMPUTE NGOT = 1 + 4 * NM
    PERFORM VARYING SEL-N FROM 1 BY 1 UNTIL SEL-N > NM
        MOVE "a" TO SEL-CH
        PERFORM TERM-PAIR
        MOVE TRE TO GOTV(2 * SEL-N)
        MOVE TIM TO GOTV(2 * SEL-N + 1)
        MOVE "b" TO SEL-CH
        PERFORM TERM-PAIR
        MOVE TRE TO GOTV(2 * NM + 2 * SEL-N)
        MOVE TIM TO GOTV(2 * NM + 2 * SEL-N + 1)
    END-PERFORM.

TERM-PAIR.
    IF F-PREC = "f64"
        IF SEL-CH = "a"
            MOVE AD-RE(SEL-N) TO TRE
            MOVE AD-IM(SEL-N) TO TIM
        ELSE
            MOVE BD-RE(SEL-N) TO TRE
            MOVE BD-IM(SEL-N) TO TIM
        END-IF
    ELSE
        IF SEL-CH = "a"
            MOVE AF-RE(SEL-N) TO TRE
            MOVE AF-IM(SEL-N) TO TIM
        ELSE
            MOVE BF-RE(SEL-N) TO TRE
            MOVE BF-IM(SEL-N) TO TIM
        END-IF
    END-IF.

*> Sixteen hex digits (big end first) become the eight bytes of a double (little end first).
HEX-TO-BYTES.
    PERFORM VARYING J FROM 1 BY 1 UNTIL J > 8
        COMPUTE HEXPOS = 2 * J - 1
        PERFORM HEX-DIGIT-HI
        COMPUTE HEXN = HEXV * 16
        COMPUTE HEXPOS = 2 * J
        PERFORM HEX-DIGIT-LO
        ADD HEXV TO HEXN
        MOVE FUNCTION CHAR(HEXN + 1) TO HEXOUT(9 - J:1)
    END-PERFORM.

HEX-DIGIT-HI.
    PERFORM HEX-DIGIT.
HEX-DIGIT-LO.
    PERFORM HEX-DIGIT.
HEX-DIGIT.
    IF HEXSRC(HEXPOS:1) <= "9"
        COMPUTE HEXV = FUNCTION ORD(HEXSRC(HEXPOS:1)) - 49
    ELSE
        COMPUTE HEXV = FUNCTION ORD(HEXSRC(HEXPOS:1)) - 88
    END-IF.

COMPLAIN-STATUS.
    ADD 1 TO FAILURES
    IF FAILURES <= 20
        DISPLAY "FAILED status: " FUNCTION TRIM(F-FN) " " F-PREC " " FUNCTION TRIM(F-PLACE)
            " got " RC " want " CODE-WANT
    END-IF.
COMPLAIN-FIELD.
    ADD 1 TO FAILURES
    IF FAILURES <= 20
        DISPLAY "FAILED field: " FUNCTION TRIM(F-FN) " " FUNCTION TRIM(F-PLACE)
    END-IF.
COMPLAIN-RESULT.
    ADD 1 TO FAILURES
    IF FAILURES <= 20
        DISPLAY "FAILED result: " FUNCTION TRIM(F-FN) " " F-PREC " " FUNCTION TRIM(F-PLACE)
    END-IF.
COMPLAIN-UNKNOWN.
    ADD 1 TO FAILURES
    IF FAILURES <= 20
        DISPLAY "FAILED unknown function: " FUNCTION TRIM(F-FN) " " F-PREC
    END-IF.

RUN-TERMS-F64.
    CALL STATIC "rm_mie_terms" USING
        BY VALUE ARGV(1)
        BY REFERENCE NM
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        COMPUTE GOTV(1) = NM
    END-IF
    .
RUN-TERMS-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    CALL STATIC "rm_mie_terms_f32" USING
        BY VALUE CAD(1)
        BY REFERENCE NM
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        COMPUTE GOTV(1) = NM
    END-IF
    .
RUN-WORK-LEN-F64.
    CALL STATIC "rm_mie_work_len" USING
        BY VALUE ARGV(1)
        BY REFERENCE NM
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        COMPUTE GOTV(1) = NM
    END-IF
    .
RUN-WORK-LEN-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    CALL STATIC "rm_mie_work_len_f32" USING
        BY VALUE CAD(1)
        BY REFERENCE NM
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        COMPUTE GOTV(1) = NM
    END-IF
    .
RUN-SIZE-PARAMETER-F64.
    CALL STATIC "rm_mie_size_parameter" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-SIZE-PARAMETER-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE 0 TO CF2(2)
    MOVE ARGV(3) TO CF1(3)
    MOVE 0 TO CF2(3)
    CALL STATIC "rm_mie_size_parameter_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY VALUE CAD(3)
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-RADIUS-FROM-SIZE-PARAMETER-F64.
    CALL STATIC "rm_mie_radius_from_size_parameter" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-RADIUS-FROM-SIZE-PARAMETER-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE 0 TO CF2(2)
    MOVE ARGV(3) TO CF1(3)
    MOVE 0 TO CF2(3)
    CALL STATIC "rm_mie_radius_from_size_parameter_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY VALUE CAD(3)
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-WAVELENGTH-FROM-SIZE-PARAMETER-F64.
    CALL STATIC "rm_mie_wavelength_from_size_parameter" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-WAVELENGTH-FROM-SIZE-PARAMETER-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE 0 TO CF2(2)
    MOVE ARGV(3) TO CF1(3)
    MOVE 0 TO CF2(3)
    CALL STATIC "rm_mie_wavelength_from_size_parameter_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY VALUE CAD(3)
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-MASS-EXTINCTION-COEFFICIENT-F64.
    CALL STATIC "rm_mie_mass_extinction_coefficient" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-MASS-EXTINCTION-COEFFICIENT-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE 0 TO CF2(2)
    MOVE ARGV(3) TO CF1(3)
    MOVE 0 TO CF2(3)
    CALL STATIC "rm_mie_mass_extinction_coefficient_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY VALUE CAD(3)
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-CROSS-SECTION-F64.
    CALL STATIC "rm_mie_cross_section" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-CROSS-SECTION-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE 0 TO CF2(2)
    CALL STATIC "rm_mie_cross_section_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-EFFICIENCY-FROM-CROSS-SECTION-F64.
    CALL STATIC "rm_mie_efficiency_from_cross_section" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-EFFICIENCY-FROM-CROSS-SECTION-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE 0 TO CF2(2)
    CALL STATIC "rm_mie_efficiency_from_cross_section_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-HENYEY-GREENSTEIN-PHASE-F64.
    CALL STATIC "rm_mie_henyey_greenstein_phase" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-HENYEY-GREENSTEIN-PHASE-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE 0 TO CF2(2)
    CALL STATIC "rm_mie_henyey_greenstein_phase_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-HENYEY-GREENSTEIN-SAMPLE-F64.
    CALL STATIC "rm_mie_henyey_greenstein_sample" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-HENYEY-GREENSTEIN-SAMPLE-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE 0 TO CF2(2)
    CALL STATIC "rm_mie_henyey_greenstein_sample_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-RAYLEIGH-PHASE-F64.
    CALL STATIC "rm_mie_rayleigh_phase" USING
        BY VALUE ARGV(1)
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-RAYLEIGH-PHASE-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    CALL STATIC "rm_mie_rayleigh_phase_f32" USING
        BY VALUE CAD(1)
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-RAYLEIGH-PHASE-SAMPLE-F64.
    CALL STATIC "rm_mie_rayleigh_phase_sample" USING
        BY VALUE ARGV(1)
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-RAYLEIGH-PHASE-SAMPLE-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    CALL STATIC "rm_mie_rayleigh_phase_sample_f32" USING
        BY VALUE CAD(1)
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-RELATIVE-INDEX-F64.
    CALL STATIC "rm_mie_relative_index" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE OUTC
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 2 TO NGOT
        MOVE OUTC-RE TO GOTV(1)
        MOVE OUTC-IM TO GOTV(2)
    END-IF
    .
RUN-RELATIVE-INDEX-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE ARGV(2) TO CF2(1)
    MOVE ARGV(3) TO CF1(2)
    MOVE 0 TO CF2(2)
    CALL STATIC "rm_mie_relative_index_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE OUTCF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 2 TO NGOT
        MOVE OUTCF-RE TO GOTV(1)
        MOVE OUTCF-IM TO GOTV(2)
    END-IF
    .
RUN-RAYLEIGH-Q-SCA-F64.
    CALL STATIC "rm_mie_rayleigh_q_sca" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-RAYLEIGH-Q-SCA-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_rayleigh_q_sca_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-RAYLEIGH-Q-ABS-F64.
    CALL STATIC "rm_mie_rayleigh_q_abs" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-RAYLEIGH-Q-ABS-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_rayleigh_q_abs_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-RAYLEIGH-Q-EXT-F64.
    CALL STATIC "rm_mie_rayleigh_q_ext" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-RAYLEIGH-Q-EXT-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_rayleigh_q_ext_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-RAYLEIGH-Q-BACK-F64.
    CALL STATIC "rm_mie_rayleigh_q_back" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-RAYLEIGH-Q-BACK-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_rayleigh_q_back_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-RAYLEIGH-Q-EXT-SECOND-ORDER-F64.
    CALL STATIC "rm_mie_rayleigh_q_ext_second_order" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-RAYLEIGH-Q-EXT-SECOND-ORDER-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_rayleigh_q_ext_second_order_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-ANOMALOUS-DIFFRACTION-Q-EXT-F64.
    CALL STATIC "rm_mie_anomalous_diffraction_q_ext" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-ANOMALOUS-DIFFRACTION-Q-EXT-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_anomalous_diffraction_q_ext_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-ANOMALOUS-DIFFRACTION-Q-ABS-F64.
    CALL STATIC "rm_mie_anomalous_diffraction_q_abs" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-ANOMALOUS-DIFFRACTION-Q-ABS-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_anomalous_diffraction_q_abs_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-Q-EXT-F64.
    CALL STATIC "rm_mie_q_ext" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-Q-EXT-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_q_ext_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-Q-SCA-F64.
    CALL STATIC "rm_mie_q_sca" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-Q-SCA-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_q_sca_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-Q-ABS-F64.
    CALL STATIC "rm_mie_q_abs" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-Q-ABS-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_q_abs_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-Q-PR-F64.
    CALL STATIC "rm_mie_q_pr" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-Q-PR-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_q_pr_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-Q-BACK-F64.
    CALL STATIC "rm_mie_q_back" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-Q-BACK-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_q_back_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-ASYMMETRY-F64.
    CALL STATIC "rm_mie_asymmetry" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-ASYMMETRY-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_asymmetry_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-Q-EXT-OPTICAL-THEOREM-F64.
    CALL STATIC "rm_mie_q_ext_optical_theorem" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-Q-EXT-OPTICAL-THEOREM-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_q_ext_optical_theorem_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-LIDAR-RATIO-F64.
    CALL STATIC "rm_mie_lidar_ratio" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-LIDAR-RATIO-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_lidar_ratio_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-SINGLE-SCATTERING-ALBEDO-F64.
    CALL STATIC "rm_mie_single_scattering_albedo" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-SINGLE-SCATTERING-ALBEDO-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_single_scattering_albedo_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-FORWARD-AMPLITUDE-F64.
    CALL STATIC "rm_mie_forward_amplitude" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE OUTC
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 2 TO NGOT
        MOVE OUTC-RE TO GOTV(1)
        MOVE OUTC-IM TO GOTV(2)
    END-IF
    .
RUN-FORWARD-AMPLITUDE-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_forward_amplitude_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE OUTCF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 2 TO NGOT
        MOVE OUTCF-RE TO GOTV(1)
        MOVE OUTCF-IM TO GOTV(2)
    END-IF
    .
RUN-BACK-AMPLITUDE-F64.
    CALL STATIC "rm_mie_back_amplitude" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE OUTC
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 2 TO NGOT
        MOVE OUTC-RE TO GOTV(1)
        MOVE OUTC-IM TO GOTV(2)
    END-IF
    .
RUN-BACK-AMPLITUDE-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_back_amplitude_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE OUTCF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 2 TO NGOT
        MOVE OUTCF-RE TO GOTV(1)
        MOVE OUTCF-IM TO GOTV(2)
    END-IF
    .
RUN-MUELLER-S11-F64.
    CALL STATIC "rm_mie_mueller_s11" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY VALUE ARGV(4)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-MUELLER-S11-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    MOVE ARGV(4) TO CF1(3)
    MOVE 0 TO CF2(3)
    CALL STATIC "rm_mie_mueller_s11_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY VALUE CAD(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-MUELLER-S12-F64.
    CALL STATIC "rm_mie_mueller_s12" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY VALUE ARGV(4)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-MUELLER-S12-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    MOVE ARGV(4) TO CF1(3)
    MOVE 0 TO CF2(3)
    CALL STATIC "rm_mie_mueller_s12_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY VALUE CAD(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-MUELLER-S33-F64.
    CALL STATIC "rm_mie_mueller_s33" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY VALUE ARGV(4)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-MUELLER-S33-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    MOVE ARGV(4) TO CF1(3)
    MOVE 0 TO CF2(3)
    CALL STATIC "rm_mie_mueller_s33_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY VALUE CAD(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-MUELLER-S34-F64.
    CALL STATIC "rm_mie_mueller_s34" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY VALUE ARGV(4)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-MUELLER-S34-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    MOVE ARGV(4) TO CF1(3)
    MOVE 0 TO CF2(3)
    CALL STATIC "rm_mie_mueller_s34_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY VALUE CAD(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-PHASE-FUNCTION-F64.
    CALL STATIC "rm_mie_phase_function" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY VALUE ARGV(4)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-PHASE-FUNCTION-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    MOVE ARGV(4) TO CF1(3)
    MOVE 0 TO CF2(3)
    CALL STATIC "rm_mie_phase_function_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY VALUE CAD(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-LINEAR-POLARIZATION-F64.
    CALL STATIC "rm_mie_linear_polarization" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY VALUE ARGV(4)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RES
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-LINEAR-POLARIZATION-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    MOVE ARGV(4) TO CF1(3)
    MOVE 0 TO CF2(3)
    CALL STATIC "rm_mie_linear_polarization_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY VALUE CAD(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE RESF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-AMPLITUDE-S1-F64.
    CALL STATIC "rm_mie_amplitude_s1" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY VALUE ARGV(4)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE OUTC
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 2 TO NGOT
        MOVE OUTC-RE TO GOTV(1)
        MOVE OUTC-IM TO GOTV(2)
    END-IF
    .
RUN-AMPLITUDE-S1-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    MOVE ARGV(4) TO CF1(3)
    MOVE 0 TO CF2(3)
    CALL STATIC "rm_mie_amplitude_s1_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY VALUE CAD(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE OUTCF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 2 TO NGOT
        MOVE OUTCF-RE TO GOTV(1)
        MOVE OUTCF-IM TO GOTV(2)
    END-IF
    .
RUN-AMPLITUDE-S2-F64.
    CALL STATIC "rm_mie_amplitude_s2" USING
        BY VALUE ARGV(1)
        BY VALUE ARGV(2)
        BY VALUE ARGV(3)
        BY VALUE ARGV(4)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE OUTC
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 2 TO NGOT
        MOVE OUTC-RE TO GOTV(1)
        MOVE OUTC-IM TO GOTV(2)
    END-IF
    .
RUN-AMPLITUDE-S2-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    MOVE ARGV(4) TO CF1(3)
    MOVE 0 TO CF2(3)
    CALL STATIC "rm_mie_amplitude_s2_f32" USING
        BY VALUE CAD(1)
        BY VALUE CAD(2)
        BY VALUE CAD(3)
        BY REFERENCE WORKB
        BY VALUE WL
        BY REFERENCE OUTCF
        BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 2 TO NGOT
        MOVE OUTCF-RE TO GOTV(1)
        MOVE OUTCF-IM TO GOTV(2)
    END-IF
    .
RUN-COEFFICIENTS-F64.
    CALL STATIC "rm_mie_coefficients" USING BY VALUE ARGV(1) BY VALUE ARGV(2) BY VALUE ARGV(3)
        BY REFERENCE ADTAB BY VALUE TL BY REFERENCE BDTAB BY VALUE TL
        BY REFERENCE NM BY REFERENCE DET RETURNING RC
    IF RC = 0
        COMPUTE GOTV(1) = NM
        PERFORM SELECT-TERM
    END-IF
    .
RUN-COEFFICIENTS-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_coefficients_f32" USING BY VALUE CAD(1) BY VALUE CAD(2)
        BY REFERENCE AFTAB BY VALUE TL BY REFERENCE BFTAB BY VALUE TL
        BY REFERENCE NM BY REFERENCE DET RETURNING RC
    IF RC = 0
        COMPUTE GOTV(1) = NM
        PERFORM SELECT-TERM
    END-IF
    .
RUN-INTERNAL-COEFFICIENTS-F64.
    CALL STATIC "rm_mie_internal_coefficients" USING BY VALUE ARGV(1) BY VALUE ARGV(2) BY VALUE ARGV(3)
        BY REFERENCE ADTAB BY VALUE TL BY REFERENCE BDTAB BY VALUE TL
        BY REFERENCE NM BY REFERENCE DET RETURNING RC
    IF RC = 0
        COMPUTE GOTV(1) = NM
        PERFORM SELECT-TERM
    END-IF
    .
RUN-INTERNAL-COEFFICIENTS-F32.
    MOVE ARGV(1) TO CF1(1)
    MOVE 0 TO CF2(1)
    MOVE ARGV(2) TO CF1(2)
    MOVE ARGV(3) TO CF2(2)
    CALL STATIC "rm_mie_internal_coefficients_f32" USING BY VALUE CAD(1) BY VALUE CAD(2)
        BY REFERENCE AFTAB BY VALUE TL BY REFERENCE BFTAB BY VALUE TL
        BY REFERENCE NM BY REFERENCE DET RETURNING RC
    IF RC = 0
        COMPUTE GOTV(1) = NM
        PERFORM SELECT-TERM
    END-IF
    .
RUN-MEAN-Q-EXT-F64.
    COMPUTE NX = ARGV(3)
    COMPUTE NW = NIN - 3 - NX
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NX
        MOVE ARGV(3 + I) TO XSD(I)
    END-PERFORM
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NW
        MOVE ARGV(3 + NX + I) TO WSD(I)
    END-PERFORM
    CALL STATIC "rm_mie_mean_q_ext" USING BY REFERENCE XSDTAB BY VALUE NX
        BY REFERENCE WSDTAB BY VALUE NW BY VALUE ARGV(1) BY VALUE ARGV(2)
        BY REFERENCE WORKB BY VALUE WL BY REFERENCE RES BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-MEAN-Q-EXT-F32.
    COMPUTE NX = ARGV(3)
    COMPUTE NW = NIN - 3 - NX
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NX
        MOVE ARGV(3 + I) TO XSF(I)
    END-PERFORM
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NW
        MOVE ARGV(3 + NX + I) TO WSF(I)
    END-PERFORM
    MOVE ARGV(1) TO CF1(1)
    MOVE ARGV(2) TO CF2(1)
    CALL STATIC "rm_mie_mean_q_ext_f32" USING BY REFERENCE XSFTAB BY VALUE NX
        BY REFERENCE WSFTAB BY VALUE NW BY VALUE CAD(1)
        BY REFERENCE WORKB BY VALUE WL BY REFERENCE RESF BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-MEAN-Q-SCA-F64.
    COMPUTE NX = ARGV(3)
    COMPUTE NW = NIN - 3 - NX
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NX
        MOVE ARGV(3 + I) TO XSD(I)
    END-PERFORM
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NW
        MOVE ARGV(3 + NX + I) TO WSD(I)
    END-PERFORM
    CALL STATIC "rm_mie_mean_q_sca" USING BY REFERENCE XSDTAB BY VALUE NX
        BY REFERENCE WSDTAB BY VALUE NW BY VALUE ARGV(1) BY VALUE ARGV(2)
        BY REFERENCE WORKB BY VALUE WL BY REFERENCE RES BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-MEAN-Q-SCA-F32.
    COMPUTE NX = ARGV(3)
    COMPUTE NW = NIN - 3 - NX
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NX
        MOVE ARGV(3 + I) TO XSF(I)
    END-PERFORM
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NW
        MOVE ARGV(3 + NX + I) TO WSF(I)
    END-PERFORM
    MOVE ARGV(1) TO CF1(1)
    MOVE ARGV(2) TO CF2(1)
    CALL STATIC "rm_mie_mean_q_sca_f32" USING BY REFERENCE XSFTAB BY VALUE NX
        BY REFERENCE WSFTAB BY VALUE NW BY VALUE CAD(1)
        BY REFERENCE WORKB BY VALUE WL BY REFERENCE RESF BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
RUN-MEAN-Q-ABS-F64.
    COMPUTE NX = ARGV(3)
    COMPUTE NW = NIN - 3 - NX
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NX
        MOVE ARGV(3 + I) TO XSD(I)
    END-PERFORM
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NW
        MOVE ARGV(3 + NX + I) TO WSD(I)
    END-PERFORM
    CALL STATIC "rm_mie_mean_q_abs" USING BY REFERENCE XSDTAB BY VALUE NX
        BY REFERENCE WSDTAB BY VALUE NW BY VALUE ARGV(1) BY VALUE ARGV(2)
        BY REFERENCE WORKB BY VALUE WL BY REFERENCE RES BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RES TO GOTV(1)
    END-IF
    .
RUN-MEAN-Q-ABS-F32.
    COMPUTE NX = ARGV(3)
    COMPUTE NW = NIN - 3 - NX
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NX
        MOVE ARGV(3 + I) TO XSF(I)
    END-PERFORM
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NW
        MOVE ARGV(3 + NX + I) TO WSF(I)
    END-PERFORM
    MOVE ARGV(1) TO CF1(1)
    MOVE ARGV(2) TO CF2(1)
    CALL STATIC "rm_mie_mean_q_abs_f32" USING BY REFERENCE XSFTAB BY VALUE NX
        BY REFERENCE WSFTAB BY VALUE NW BY VALUE CAD(1)
        BY REFERENCE WORKB BY VALUE WL BY REFERENCE RESF BY REFERENCE DET
        RETURNING RC
    IF RC = 0
        MOVE 1 TO NGOT
        MOVE RESF TO GOTV(1)
    END-IF
    .
