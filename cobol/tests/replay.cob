>>SOURCE FORMAT FREE
*> Replay of the fixture rows through the C library, called from COBOL.
*> Input: the file named by RICEMATH_TEOS10_RESULTS (the rows that the
*> fixture_results example of the wasm crate writes: bits of each argument and
*> of each result as 16 hex digits). Every value row must give the same bits;
*> every error row must give the same status code and the same field name.
IDENTIFICATION DIVISION.
PROGRAM-ID. REPLAY.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT RESULTS ASSIGN TO DYNAMIC WS-PATH
        ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS WS-FS.
DATA DIVISION.
FILE SECTION.
FD RESULTS.
01 RESULT-LINE PIC X(400).
WORKING-STORAGE SECTION.
COPY RMTEOS10.
COPY RMTEOS10U.
01 WS-PATH       PIC X(256).
01 WS-FS         PIC XX.
01 WS-TAG        PIC X(8).
01 WS-PREC       PIC X(8).
01 WS-NAME       PIC X(48).
01 WS-ROWID      PIC X(32).
01 WS-ARGS       PIC X(160).
01 WS-CODE       PIC X(8).
01 WS-RES        PIC X(64).
01 WS-FIELD      PIC X(32).
01 WS-RESULTS    USAGE BINARY-LONG.
01 WS-OIDX       USAGE BINARY-LONG.
01 WS-POS        USAGE BINARY-LONG.
01 WS-U-IDX      USAGE BINARY-LONG.
01 WS-U-HITS     USAGE BINARY-LONG OCCURS 16 TIMES.
01 WS-U-ROWS     USAGE BINARY-LONG VALUE 0.
01 WS-FN         PIC X(80).
01 WS-NARGS      PIC 9(2).
01 WS-PTR        PIC 9(4).
01 WS-TOK        PIC X(20).
01 WS-HEX        PIC X(16).
01 WS-IDX        PIC 9(2).
01 WS-I          PIC 9(2).
01 WS-DIGIT      PIC 9(3).
01 WS-BYTE       PIC 9(3).
01 WS-WANT-CODE  PIC S9(9).
01 WS-ROWS       PIC 9(6) VALUE 0.
01 WS-SKIPPED    PIC 9(6) VALUE 0.
01 WS-FAILS      PIC 9(6) VALUE 0.
01 WS-END        PIC 9(6) VALUE 0.
01 WS-END-TXT    PIC X(16).
01 RC            USAGE BINARY-LONG.
01 NS            USAGE BINARY-LONG UNSIGNED.
01 NT            USAGE BINARY-LONG UNSIGNED.
01 NP            USAGE BINARY-LONG UNSIGNED.
01 ARG-BYTES.
   05 ARG-D OCCURS 7 TIMES USAGE COMP-2.
01 ARG-BYTES-X REDEFINES ARG-BYTES.
   05 ARG-B OCCURS 7 TIMES PIC X(8).
01 ARG-F-TABLE.
   05 ARG-F OCCURS 7 TIMES USAGE COMP-1.
01 WANT-GRP.
   05 WANT-D USAGE COMP-2.
01 WANT-X REDEFINES WANT-GRP PIC X(8).
01 GOT-GRP.
   05 GOT-D USAGE COMP-2.
01 GOT-X REDEFINES GOT-GRP PIC X(8).
01 OUT-TABLE.
   05 OUT-D OCCURS 3 USAGE COMP-2.
01 OUT-TABLE-F.
   05 OUT-F OCCURS 3 USAGE COMP-1.
01 ORD-TABLE.
   05 ORD-V OCCURS 7 USAGE BINARY-LONG UNSIGNED.
01 WS-F2D        USAGE COMP-2.
01 WS-F2D-X REDEFINES WS-F2D PIC X(8).
01 WS-DET-FIELD  PIC X(32).

PROCEDURE DIVISION.
MAIN.
    ACCEPT WS-PATH FROM ENVIRONMENT "RICEMATH_TEOS10_RESULTS"
    IF WS-PATH = SPACES
        MOVE "target/cobol/fixture_results.tsv" TO WS-PATH
    END-IF
    OPEN INPUT RESULTS
    IF WS-FS NOT = "00"
        DISPLAY "cannot open results file, status " WS-FS
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    PERFORM UNTIL WS-FS NOT = "00"
        READ RESULTS
            AT END MOVE "10" TO WS-FS
            NOT AT END PERFORM ONE-LINE
        END-READ
    END-PERFORM
    CLOSE RESULTS
    PERFORM VARYING WS-U-IDX FROM 1 BY 1 UNTIL WS-U-IDX > 16
        IF WS-U-HITS(WS-U-IDX) = 0
            ADD 1 TO WS-FAILS
            DISPLAY "missing uncertain replay entry " WS-U-IDX
        END-IF
    END-PERFORM
    DISPLAY "uncertain replay rows=" WS-U-ROWS
    DISPLAY "REPLAY rows=" WS-ROWS " f32-rows-skipped=" WS-SKIPPED " failures=" WS-FAILS
    IF WS-ROWS = 0 OR WS-ROWS NOT = WS-END OR WS-FAILS > 0
        DISPLAY "REPLAY FAILED"
        MOVE 1 TO RETURN-CODE
    ELSE
        DISPLAY "REPLAY PASSED"
    END-IF
    STOP RUN.

ONE-LINE.
    IF RESULT-LINE(1:4) = "END "
        MOVE RESULT-LINE(5:16) TO WS-END-TXT
        COMPUTE WS-END = FUNCTION NUMVAL(WS-END-TXT)
        EXIT PARAGRAPH
    END-IF
    UNSTRING RESULT-LINE DELIMITED BY X"09" INTO
        WS-TAG WS-PREC WS-NAME WS-ROWID WS-ARGS WS-CODE WS-RES WS-FIELD
    END-UNSTRING
    ADD 1 TO WS-ROWS
    *> f32 rows are not run: cobc widens a COMP-1 passed BY VALUE to a double, so the
    *> C library would read the wrong bits. freezing_air.cob shows the work-around.
    IF WS-PREC = "f32"
        ADD 1 TO WS-SKIPPED
        EXIT PARAGRAPH
    END-IF
    PERFORM PARSE-ARGS
    PERFORM CALL-IT
    PERFORM CHECK-IT
    PERFORM CHECK-UNCERTAIN.

PARSE-ARGS.
    MOVE 1 TO WS-PTR
    MOVE 0 TO WS-NARGS
    PERFORM UNTIL WS-PTR > 160 OR WS-ARGS(WS-PTR:1) = SPACE
        MOVE SPACES TO WS-TOK
        UNSTRING WS-ARGS DELIMITED BY "," OR SPACE
            INTO WS-TOK WITH POINTER WS-PTR
        END-UNSTRING
        ADD 1 TO WS-NARGS
        MOVE WS-TOK(1:16) TO WS-HEX
        PERFORM HEX-TO-BYTES
        MOVE WANT-X TO ARG-B(WS-NARGS)
        IF WS-PREC = "f32"
            MOVE ARG-D(WS-NARGS) TO ARG-F(WS-NARGS)
        END-IF
    END-PERFORM.

*> WS-HEX (big-endian hex of an IEEE double) to WANT-X (little-endian bytes)
HEX-TO-BYTES.
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 8
        COMPUTE WS-IDX = 2 * (WS-I - 1) + 1
        PERFORM HEX-DIGIT-HI
        PERFORM HEX-DIGIT-LO
        MOVE FUNCTION CHAR(WS-BYTE + 1) TO WANT-X(9 - WS-I:1)
    END-PERFORM.

HEX-DIGIT-HI.
    PERFORM DIGIT-OF
    COMPUTE WS-BYTE = 16 * WS-DIGIT.

HEX-DIGIT-LO.
    ADD 1 TO WS-IDX
    PERFORM DIGIT-OF
    ADD WS-DIGIT TO WS-BYTE.

DIGIT-OF.
    COMPUTE WS-DIGIT = FUNCTION ORD(WS-HEX(WS-IDX:1)) - 1
    IF WS-DIGIT >= 97
        COMPUTE WS-DIGIT = WS-DIGIT - 87
    ELSE
        COMPUTE WS-DIGIT = WS-DIGIT - 48
    END-IF.

CALL-IT.
    MOVE SPACES TO WS-FN
    IF WS-PREC = "f32"
        STRING "rm_teos10_" DELIMITED BY SIZE
               WS-NAME DELIMITED BY SPACE
               "_f32" DELIMITED BY SIZE INTO WS-FN
    ELSE
        STRING "rm_teos10_" DELIMITED BY SIZE
               WS-NAME DELIMITED BY SPACE INTO WS-FN
    END-IF
    INITIALIZE RM-ERROR-DETAIL
    MOVE 0 TO OUT-D(1) OUT-F(1)
    COPY dispatch.
    .

CHECK-IT.
    COMPUTE WS-WANT-CODE = FUNCTION NUMVAL(WS-CODE)
    IF RC NOT = WS-WANT-CODE
        ADD 1 TO WS-FAILS
        DISPLAY "FAIL " WS-NAME " " WS-ROWID " code " RC " want " WS-WANT-CODE
        EXIT PARAGRAPH
    END-IF
    IF WS-WANT-CODE NOT = 0
        MOVE RM-DETAIL-FIELD TO WS-DET-FIELD
        INSPECT WS-DET-FIELD REPLACING ALL LOW-VALUE BY SPACE
        IF WS-FIELD NOT = "-" AND WS-DET-FIELD NOT = WS-FIELD
            ADD 1 TO WS-FAILS
            DISPLAY "FAIL " WS-NAME " " WS-ROWID " field " WS-DET-FIELD " want " WS-FIELD
        END-IF
        EXIT PARAGRAPH
    END-IF
    MOVE 1 TO WS-POS WS-OIDX
    PERFORM UNTIL WS-POS > 64 OR WS-RES(WS-POS:1) = SPACE
        MOVE WS-RES(WS-POS:16) TO WS-HEX
        PERFORM HEX-TO-BYTES
        MOVE OUT-D(WS-OIDX) TO GOT-D
        IF GOT-X NOT = WANT-X
            ADD 1 TO WS-FAILS
            DISPLAY "FAIL " WS-NAME " " WS-ROWID
                " component " WS-OIDX " value differs in bits"
        END-IF
        ADD 17 TO WS-POS
        ADD 1 TO WS-OIDX
    END-PERFORM.

*> Replay the public -U aliases with exact inputs: same values and errors as
*> the plain call, zero spread and no note. Existing uncertain.cob covers
*> nonzero spreads and independent oracle gradients for the ice functions.
CHECK-UNCERTAIN.
    PERFORM VARYING WS-U-IDX FROM 1 BY 1 UNTIL WS-U-IDX > WS-NARGS
        MOVE ARG-D(WS-U-IDX) TO RM-U-VALUE(WS-U-IDX)
        MOVE 0 TO RM-U-STD-DEV(WS-U-IDX)
    END-PERFORM
    MOVE 0 TO WS-RESULTS
    EVALUATE WS-NAME
    WHEN "adiabatic_lapse_rate_ice"
        ADD 1 TO WS-U-HITS(1)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_adiabatic_lapse_rate_ice_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "alpha_on_beta"
        ADD 1 TO WS-U-HITS(2)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_alpha_on_beta_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "alpha_wrt_t_ice"
        ADD 1 TO WS-U-HITS(3)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_alpha_wrt_t_ice_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "chem_potential_water_ice"
        ADD 1 TO WS-U-HITS(4)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_chem_potential_water_ice_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "cp_ice"
        ADD 1 TO WS-U-HITS(5)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_cp_ice_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "ct_first_derivatives"
        ADD 1 TO WS-U-HITS(6)
        MOVE 2 TO WS-RESULTS
        CALL "rm_teos10_ct_first_derivatives_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "ct_first_derivatives_wrt_t"
        ADD 1 TO WS-U-HITS(7)
        MOVE 3 TO WS-RESULTS
        CALL "rm_teos10_ct_first_derivatives_wrt_t_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "ct_freezing_first_derivatives"
        ADD 1 TO WS-U-HITS(8)
        MOVE 2 TO WS-RESULTS
        CALL "rm_teos10_ct_freezing_first_derivatives_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "ct_from_enthalpy"
        ADD 1 TO WS-U-HITS(9)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_ct_from_enthalpy_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "ct_from_entropy"
        ADD 1 TO WS-U-HITS(10)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_ct_from_entropy_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "ct_maxdensity"
        ADD 1 TO WS-U-HITS(11)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_ct_maxdensity_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "dynamic_enthalpy"
        ADD 1 TO WS-U-HITS(12)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_dynamic_enthalpy_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "enthalpy_ice"
        ADD 1 TO WS-U-HITS(13)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_enthalpy_ice_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "entropy_from_ct"
        ADD 1 TO WS-U-HITS(14)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_entropy_from_ct_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "entropy_from_pt"
        ADD 1 TO WS-U-HITS(15)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_entropy_from_pt_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "entropy_ice"
        ADD 1 TO WS-U-HITS(16)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_entropy_ice_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    END-EVALUATE
    IF WS-RESULTS = 0
        EXIT PARAGRAPH
    END-IF
    ADD 1 TO WS-U-ROWS
    PERFORM VARYING WS-U-IDX FROM 1 BY 1 UNTIL WS-U-IDX > WS-RESULTS
        MOVE RM-U-OUT-VALUE(WS-U-IDX) TO OUT-D(WS-U-IDX)
        IF RC = 0 AND (RM-U-OUT-STD-DEV(WS-U-IDX) NOT = 0
            OR RM-U-OUT-NOTE(WS-U-IDX) NOT = 0)
            ADD 1 TO WS-FAILS
            DISPLAY "FAIL exact uncertainty " WS-NAME " " WS-ROWID
        END-IF
    END-PERFORM
    PERFORM CHECK-IT.
