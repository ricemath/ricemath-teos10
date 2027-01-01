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
    SELECT REF ASSIGN TO DYNAMIC WS-REF-PATH
        ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS WS-REF-FS.
DATA DIVISION.
FILE SECTION.
FD RESULTS.
01 RESULT-LINE PIC X(400).
FD REF.
01 REF-LINE PIC X(900).
WORKING-STORAGE SECTION.
COPY RMTEOS10.
COPY RMTEOS10U.
01 WS-REF-PATH   PIC X(256).
01 WS-REF-FS     PIC XX.
01 WS-DATA       PIC 9 VALUE 0.
01 WS-TOKENS     PIC X(80) OCCURS 12 TIMES.
01 WS-ERRCOL     USAGE BINARY-LONG.
01 WS-OUTCOL     USAGE BINARY-LONG.
01 WS-SCALECOL   USAGE BINARY-LONG.
01 WS-KCOL       USAGE BINARY-LONG.
01 WS-XCOL       USAGE BINARY-LONG.
01 WS-COMPONENT  USAGE BINARY-LONG.
01 WS-FREEZE-N   USAGE BINARY-LONG VALUE 0.
01 WS-ORACLE     USAGE COMP-2.
01 WS-BOUND      USAGE COMP-2.
01 WS-X         USAGE COMP-2.
01 WS-ERROR      PIC X(64).
01 WS-ERR-KIND   PIC X(32).
01 WS-ERR-FIELD  PIC X(32).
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
01 WS-U-HITS     USAGE BINARY-LONG OCCURS 43 TIMES.
01 WS-U-ROWS     USAGE BINARY-LONG VALUE 0.
01 WS-U-RAW BASED.
   05 WS-U-RAW-V PIC X(8) OCCURS 9 TIMES.
01 WS-PLAIN-RC   USAGE BINARY-LONG.
01 WS-CONTEXT    PIC X(9).
01 WS-U-UNAVAILABLE USAGE BINARY-LONG VALUE 0.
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
01 WS-STATS-SIZE USAGE BINARY-DOUBLE UNSIGNED.
01 WS-STATS-AGAIN USAGE BINARY-DOUBLE UNSIGNED.
01 WS-VERSION-PTR USAGE POINTER.
01 WS-VERSION PIC X(32) BASED.
01 WS-VERSION-TEXT PIC X(32).
01 WS-BULK-ID    USAGE BINARY-DOUBLE.
01 WS-BULK-ARG   USAGE BINARY-LONG UNSIGNED.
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
01 WS-C-NUMBER   PIC X(81).
01 WS-PARSE-RC   USAGE BINARY-LONG.
01 WS-SCAN-NAME  PIC X(6) VALUE "sscanf".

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
    PERFORM CHECK-METADATA
    MOVE 1 TO WS-DATA
    MOVE "f64" TO WS-PREC
    MOVE "tests/data/ice_props.tsv" TO WS-REF-PATH
    PERFORM RUN-DATA
    MOVE "tests/data/ice_props2.tsv" TO WS-REF-PATH
    PERFORM RUN-DATA
    MOVE "tests/data/entropy_conv.tsv" TO WS-REF-PATH
    PERFORM RUN-DATA
    MOVE "tests/data/ct_derivs.tsv" TO WS-REF-PATH
    PERFORM RUN-DATA
    MOVE "tests/data/ct_props2.tsv" TO WS-REF-PATH
    PERFORM RUN-DATA
    MOVE "tests/data/ct_props3.tsv" TO WS-REF-PATH
    PERFORM RUN-DATA
    MOVE "tests/data/freezing3.tsv" TO WS-REF-PATH
    PERFORM RUN-DATA
    MOVE "tests/data/freezing2.tsv" TO WS-REF-PATH
    PERFORM RUN-DATA
    MOVE "tests/data/melting.tsv" TO WS-REF-PATH
    PERFORM RUN-DATA
    MOVE "tests/data/geo_frazil.tsv" TO WS-REF-PATH
    PERFORM RUN-DATA
    PERFORM VARYING WS-U-IDX FROM 1 BY 1 UNTIL WS-U-IDX > 43
        IF WS-U-HITS(WS-U-IDX) = 0
            ADD 1 TO WS-FAILS
            DISPLAY "missing uncertain replay entry " WS-U-IDX
        END-IF
    END-PERFORM
    DISPLAY "uncertain replay rows=" WS-U-ROWS
        " unavailable=" WS-U-UNAVAILABLE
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
    IF WS-DATA = 1
        PERFORM CHECK-ORACLE
        EXIT PARAGRAPH
    END-IF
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
    MOVE "uncertain" TO WS-CONTEXT
    MOVE RC TO WS-PLAIN-RC
    SET ADDRESS OF WS-U-RAW TO ADDRESS OF RM-U-VALUE(1)
    PERFORM VARYING WS-U-IDX FROM 1 BY 1 UNTIL WS-U-IDX > WS-NARGS
        MOVE ARG-B(WS-U-IDX) TO WS-U-RAW-V(WS-U-IDX)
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
    WHEN "frazil_properties"
        ADD 1 TO WS-U-HITS(17)
        MOVE 3 TO WS-RESULTS
        CALL "rm_teos10_frazil_properties_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "frazil_properties_potential"
        ADD 1 TO WS-U-HITS(18)
        MOVE 3 TO WS-RESULTS
        CALL "rm_teos10_frazil_properties_potential_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "frazil_ratios_adiabatic"
        ADD 1 TO WS-U-HITS(19)
        MOVE 3 TO WS-RESULTS
        CALL "rm_teos10_frazil_ratios_adiabatic_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "geostrophic_velocity"
        ADD 1 TO WS-U-HITS(20)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_geostrophic_velocity_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "helmholtz_energy_ice"
        ADD 1 TO WS-U-HITS(21)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_helmholtz_energy_ice_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "internal_energy"
        ADD 1 TO WS-U-HITS(22)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_internal_energy_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "internal_energy_ice"
        ADD 1 TO WS-U-HITS(23)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_internal_energy_ice_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "kappa_ice"
        ADD 1 TO WS-U-HITS(24)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_kappa_ice_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "kappa_t_ice"
        ADD 1 TO WS-U-HITS(25)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_kappa_t_ice_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "latentheat_melting"
        ADD 1 TO WS-U-HITS(26)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_latentheat_melting_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "melting_ice_into_seawater"
        ADD 1 TO WS-U-HITS(27)
        MOVE 2 TO WS-RESULTS
        CALL "rm_teos10_melting_ice_into_seawater_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "pot_enthalpy_ice_freezing"
        ADD 1 TO WS-U-HITS(28)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_pot_enthalpy_ice_freezing_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "pressure_coefficient_ice"
        ADD 1 TO WS-U-HITS(29)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_pressure_coefficient_ice_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "pressure_freezing_ct"
        ADD 1 TO WS-U-HITS(30)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_pressure_freezing_ct_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "pt0_from_t_ice"
        ADD 1 TO WS-U-HITS(31)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_pt0_from_t_ice_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "pt_first_derivatives"
        ADD 1 TO WS-U-HITS(32)
        MOVE 2 TO WS-RESULTS
        CALL "rm_teos10_pt_first_derivatives_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "pt_from_entropy"
        ADD 1 TO WS-U-HITS(33)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_pt_from_entropy_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "pt_from_t_ice"
        ADD 1 TO WS-U-HITS(34)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_pt_from_t_ice_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "sa_freezing_from_ct"
        ADD 1 TO WS-U-HITS(35)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_sa_freezing_from_ct_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "sa_freezing_from_t"
        ADD 1 TO WS-U-HITS(36)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_sa_freezing_from_t_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "sa_from_rho"
        ADD 1 TO WS-U-HITS(37)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_sa_from_rho_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "sound_speed_ice"
        ADD 1 TO WS-U-HITS(38)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_sound_speed_ice_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "specvol_anom_standard"
        ADD 1 TO WS-U-HITS(39)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_specvol_anom_standard_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "specvol_ice"
        ADD 1 TO WS-U-HITS(40)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_specvol_ice_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "t_freezing_dp"
        ADD 1 TO WS-U-HITS(41)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_t_freezing_dp_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "t_freezing_dsa"
        ADD 1 TO WS-U-HITS(42)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_t_freezing_dsa_propagate" USING
            BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
            BY VALUE RM-U-NO-CORR
            BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
            RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1)
            RM-ERROR-DETAIL RETURNING RC
        END-CALL
    WHEN "t_from_pt0_ice"
        ADD 1 TO WS-U-HITS(43)
        MOVE 1 TO WS-RESULTS
        CALL "rm_teos10_t_from_pt0_ice_propagate" USING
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
    *> The array interface requests a full gradient even for exact inputs.
    *> Unlike scalar measured calls, a singular salinity slope is unavailable.
    IF RC = RM-TEOS10-STD-DEV-UNAVAILABLE AND WS-PLAIN-RC = 0
        AND ARG-D(1) = 0
        AND WS-NAME NOT = "adiabatic_lapse_rate_ice"
        AND WS-NAME NOT = "alpha_wrt_t_ice"
        AND WS-NAME NOT = "chem_potential_water_ice"
        AND WS-NAME NOT = "cp_ice"
        AND WS-NAME NOT = "enthalpy_ice"
        AND WS-NAME NOT = "entropy_ice"
        AND WS-NAME NOT = "helmholtz_energy_ice"
        AND WS-NAME NOT = "internal_energy_ice"
        AND WS-NAME NOT = "kappa_ice"
        AND WS-NAME NOT = "kappa_t_ice"
        AND WS-NAME NOT = "pressure_coefficient_ice"
        AND WS-NAME NOT = "pt0_from_t_ice"
        AND WS-NAME NOT = "pt_from_t_ice"
        AND WS-NAME NOT = "sound_speed_ice"
        AND WS-NAME NOT = "specvol_ice"
        AND WS-NAME NOT = "t_from_pt0_ice"
        ADD 1 TO WS-U-UNAVAILABLE
        EXIT PARAGRAPH
    END-IF
    PERFORM VARYING WS-U-IDX FROM 1 BY 1 UNTIL WS-U-IDX > WS-RESULTS
        MOVE RM-U-OUT-VALUE(WS-U-IDX) TO OUT-D(WS-U-IDX)
        IF RC = 0 AND (RM-U-OUT-STD-DEV(WS-U-IDX) NOT = 0
            OR RM-U-OUT-NOTE(WS-U-IDX) NOT = 0)
            ADD 1 TO WS-FAILS
            DISPLAY "FAIL exact uncertainty " WS-NAME " " WS-ROWID
        END-IF
    END-PERFORM
    IF WS-REF-PATH = "tests/data/geo_frazil.tsv"
        PERFORM GEO-CHECK
    ELSE
        PERFORM CHECK-IT
    END-IF.

*> The native stream defaults to seed functions. Read the generated extension
*> tables directly, applying their route O and X bounds to each component.
RUN-DATA.
    OPEN INPUT REF
    IF WS-REF-FS NOT = "00"
        ADD 1 TO WS-FAILS
        DISPLAY "cannot open " WS-REF-PATH
        EXIT PARAGRAPH
    END-IF
    PERFORM UNTIL WS-REF-FS NOT = "00"
        READ REF
            AT END MOVE "10" TO WS-REF-FS
            NOT AT END PERFORM DATA-ROW
        END-READ
    END-PERFORM
    CLOSE REF.

DATA-ROW.
    IF REF-LINE(1:1) = "#" OR REF-LINE(1:8) = "function"
        EXIT PARAGRAPH
    END-IF
    INITIALIZE WS-TOKENS(1) WS-TOKENS(2) WS-TOKENS(3)
        WS-TOKENS(4) WS-TOKENS(5) WS-TOKENS(6) WS-TOKENS(7)
        WS-TOKENS(8) WS-TOKENS(9) WS-TOKENS(10) WS-TOKENS(11) WS-TOKENS(12)
    UNSTRING REF-LINE DELIMITED BY X"09" INTO
        WS-TOKENS(1) WS-TOKENS(2) WS-TOKENS(3) WS-TOKENS(4)
        WS-TOKENS(5) WS-TOKENS(6) WS-TOKENS(7) WS-TOKENS(8)
        WS-TOKENS(9) WS-TOKENS(10) WS-TOKENS(11)
    END-UNSTRING
    MOVE WS-TOKENS(1) TO WS-NAME
    IF WS-REF-PATH = "tests/data/geo_frazil.tsv" AND WS-NAME = "coriolis"
        MOVE "geostrophic_velocity" TO WS-NAME
    END-IF
    MOVE 0 TO WS-NARGS
    EVALUATE WS-NAME
    WHEN "adiabatic_lapse_rate_ice" MOVE 2 TO WS-NARGS
    WHEN "alpha_on_beta" MOVE 3 TO WS-NARGS
    WHEN "alpha_wrt_t_ice" MOVE 2 TO WS-NARGS
    WHEN "chem_potential_water_ice" MOVE 2 TO WS-NARGS
    WHEN "cp_ice" MOVE 2 TO WS-NARGS
    WHEN "ct_first_derivatives" MOVE 2 TO WS-NARGS
    WHEN "ct_first_derivatives_wrt_t" MOVE 3 TO WS-NARGS
    WHEN "ct_freezing_first_derivatives" MOVE 2 TO WS-NARGS
    WHEN "ct_from_enthalpy" MOVE 3 TO WS-NARGS
    WHEN "ct_from_entropy" MOVE 2 TO WS-NARGS
    WHEN "ct_maxdensity" MOVE 2 TO WS-NARGS
    WHEN "dynamic_enthalpy" MOVE 3 TO WS-NARGS
    WHEN "enthalpy_ice" MOVE 2 TO WS-NARGS
    WHEN "entropy_from_ct" MOVE 2 TO WS-NARGS
    WHEN "entropy_from_pt" MOVE 2 TO WS-NARGS
    WHEN "entropy_ice" MOVE 2 TO WS-NARGS
    WHEN "frazil_properties" MOVE 3 TO WS-NARGS
    WHEN "frazil_properties_potential" MOVE 3 TO WS-NARGS
    WHEN "frazil_ratios_adiabatic" MOVE 3 TO WS-NARGS
    WHEN "geostrophic_velocity" MOVE 4 TO WS-NARGS
    WHEN "helmholtz_energy_ice" MOVE 2 TO WS-NARGS
    WHEN "internal_energy" MOVE 3 TO WS-NARGS
    WHEN "internal_energy_ice" MOVE 2 TO WS-NARGS
    WHEN "kappa_ice" MOVE 2 TO WS-NARGS
    WHEN "kappa_t_ice" MOVE 2 TO WS-NARGS
    WHEN "latentheat_melting" MOVE 2 TO WS-NARGS
    WHEN "melting_ice_into_seawater" MOVE 5 TO WS-NARGS
    WHEN "pot_enthalpy_ice_freezing" MOVE 2 TO WS-NARGS
    WHEN "pressure_coefficient_ice" MOVE 2 TO WS-NARGS
    WHEN "pressure_freezing_ct" MOVE 2 TO WS-NARGS
    WHEN "pt0_from_t_ice" MOVE 2 TO WS-NARGS
    WHEN "pt_first_derivatives" MOVE 2 TO WS-NARGS
    WHEN "pt_from_entropy" MOVE 2 TO WS-NARGS
    WHEN "pt_from_t_ice" MOVE 3 TO WS-NARGS
    WHEN "sa_freezing_from_ct" MOVE 2 TO WS-NARGS
    WHEN "sa_freezing_from_t" MOVE 2 TO WS-NARGS
    WHEN "sa_from_rho" MOVE 3 TO WS-NARGS
    WHEN "sound_speed_ice" MOVE 2 TO WS-NARGS
    WHEN "specvol_anom_standard" MOVE 3 TO WS-NARGS
    WHEN "specvol_ice" MOVE 2 TO WS-NARGS
    WHEN "t_freezing_dp" MOVE 2 TO WS-NARGS
    WHEN "t_freezing_dsa" MOVE 2 TO WS-NARGS
    WHEN "t_from_pt0_ice" MOVE 2 TO WS-NARGS
    END-EVALUATE
    IF WS-NARGS = 0
        EXIT PARAGRAPH
    END-IF
    IF WS-REF-PATH = "tests/data/geo_frazil.tsv"
        PERFORM GEO-ROW
        EXIT PARAGRAPH
    END-IF
    MOVE 1 TO WS-COMPONENT
    MOVE 2 TO WS-POS
    MOVE 4 TO WS-ERRCOL
    MOVE 5 TO WS-OUTCOL
    MOVE 6 TO WS-SCALECOL
    MOVE 7 TO WS-KCOL
    MOVE 8 TO WS-XCOL
    EVALUATE WS-REF-PATH
    WHEN "tests/data/ice_props2.tsv"
        MOVE 5 TO WS-ERRCOL
        MOVE 6 TO WS-OUTCOL
        MOVE 7 TO WS-SCALECOL
        MOVE 8 TO WS-KCOL
        MOVE 9 TO WS-XCOL
    WHEN "tests/data/ct_derivs.tsv"
        COMPUTE WS-COMPONENT = FUNCTION NUMVAL(WS-TOKENS(5)) + 1
        MOVE 6 TO WS-ERRCOL
        MOVE 7 TO WS-OUTCOL
        MOVE 8 TO WS-SCALECOL
        MOVE 9 TO WS-KCOL
        MOVE 10 TO WS-XCOL
    WHEN "tests/data/ct_props2.tsv"
    WHEN "tests/data/ct_props3.tsv"
        MOVE 3 TO WS-POS
        MOVE 6 TO WS-ERRCOL
        MOVE 7 TO WS-OUTCOL
        MOVE 9 TO WS-SCALECOL
        MOVE 10 TO WS-KCOL
        MOVE 11 TO WS-XCOL
    WHEN "tests/data/melting.tsv"
        MOVE 3 TO WS-POS
        MOVE 8 TO WS-ERRCOL
        MOVE 9 TO WS-OUTCOL
        MOVE 10 TO WS-SCALECOL
        MOVE 11 TO WS-KCOL
        MOVE 12 TO WS-XCOL
        IF WS-TOKENS(2) = "ct" MOVE 2 TO WS-COMPONENT END-IF
    WHEN "tests/data/freezing3.tsv"
        IF WS-NAME = "ct_freezing_first_derivatives"
            COMPUTE WS-COMPONENT = FUNCTION MOD(WS-FREEZE-N, 2) + 1
            ADD 1 TO WS-FREEZE-N
        END-IF
    END-EVALUATE
    PERFORM VARYING WS-U-IDX FROM 1 BY 1 UNTIL WS-U-IDX > WS-NARGS
        EVALUATE FUNCTION TRIM(WS-TOKENS(WS-POS))
        WHEN "nan" MOVE X"000000000000F87F" TO WANT-X
            MOVE WANT-X TO ARG-B(WS-U-IDX)
        WHEN "inf" MOVE X"000000000000F07F" TO WANT-X
            MOVE WANT-X TO ARG-B(WS-U-IDX)
        WHEN "-inf" MOVE X"000000000000F0FF" TO WANT-X
            MOVE WANT-X TO ARG-B(WS-U-IDX)
        WHEN OTHER
            *> C strtod semantics: NUMVAL-F can round a decimal one ULP away
            *> from the Rust parser, which changes density inversion at SA = 0.
            MOVE LOW-VALUES TO WS-C-NUMBER
            STRING FUNCTION TRIM(WS-TOKENS(WS-POS)) DELIMITED BY SIZE
                INTO WS-C-NUMBER
            END-STRING
            CALL WS-SCAN-NAME USING BY REFERENCE WS-C-NUMBER Z"%lf"
                ARG-D(WS-U-IDX) RETURNING WS-PARSE-RC
            END-CALL
            IF WS-PARSE-RC NOT = 1
                ADD 1 TO WS-FAILS
                DISPLAY "FAIL decimal input " WS-TOKENS(WS-POS)
            END-IF
        END-EVALUATE
        ADD 1 TO WS-POS
    END-PERFORM
    MOVE WS-TOKENS(WS-ERRCOL) TO WS-ERROR
    MOVE "plain" TO WS-CONTEXT
    PERFORM CALL-IT
    PERFORM CHECK-ORACLE
    PERFORM CHECK-UNCERTAIN.

CHECK-ORACLE.
    IF WS-ERROR NOT = "-"
        MOVE SPACES TO WS-ERR-KIND WS-ERR-FIELD
        UNSTRING WS-ERROR DELIMITED BY ":" INTO WS-ERR-KIND WS-ERR-FIELD
        END-UNSTRING
        MOVE RM-DETAIL-FIELD TO WS-DET-FIELD
        INSPECT WS-DET-FIELD REPLACING ALL LOW-VALUE BY SPACE
        IF (WS-ERR-KIND = "InvalidInput" AND
            (FUNCTION MOD(RC, 256) NOT = 1 OR WS-DET-FIELD NOT = WS-ERR-FIELD))
            OR (WS-ERR-KIND = "NoValue" AND FUNCTION MOD(RC, 256) NOT = 2)
            ADD 1 TO WS-FAILS
            DISPLAY "FAIL oracle error " WS-CONTEXT " " WS-NAME " " WS-ERROR " rc " RC
        END-IF
        EXIT PARAGRAPH
    END-IF
    COMPUTE WS-ORACLE = FUNCTION NUMVAL-F(WS-TOKENS(WS-OUTCOL))
    COMPUTE WS-BOUND = FUNCTION NUMVAL-F(WS-TOKENS(WS-SCALECOL))
        * FUNCTION NUMVAL-F(WS-TOKENS(WS-KCOL)) * 2.220446049250313E-16
    IF RC NOT = 0 OR FUNCTION ABS(OUT-D(WS-COMPONENT) - WS-ORACLE) > WS-BOUND
        ADD 1 TO WS-FAILS
        DISPLAY "FAIL oracle O " WS-CONTEXT " " WS-NAME
            " component " WS-COMPONENT " rc " RC
            " args " ARG-D(1) " " ARG-D(2) " " ARG-D(3)
            " expected " WS-ORACLE
    END-IF
    IF WS-TOKENS(WS-XCOL) NOT = "-"
        COMPUTE WS-X = FUNCTION NUMVAL-F(WS-TOKENS(WS-XCOL))
        IF FUNCTION ABS(OUT-D(WS-COMPONENT) - WS-X) >
            WS-BOUND + FUNCTION ABS(WS-X - WS-ORACLE)
            ADD 1 TO WS-FAILS
            DISPLAY "FAIL oracle X " WS-NAME " component " WS-COMPONENT
        END-IF
    END-IF.

*> Given a bulk function name, when resolved, then counts match its signature;
*> unknown names and ids return -1. These helpers return integers, not status.
CHECK-METADATA.
    *> Given the C ABI, size is positive and stable; version is a nonempty C string.
    CALL "rm_teos10_bulk_stats_size" RETURNING WS-STATS-SIZE END-CALL
    CALL "rm_teos10_bulk_stats_size" RETURNING WS-STATS-AGAIN END-CALL
    IF WS-STATS-SIZE = 0 OR WS-STATS-SIZE NOT = WS-STATS-AGAIN
        ADD 1 TO WS-FAILS
        DISPLAY "FAIL bulk stats size"
    END-IF
    CALL "rm_teos10_version" RETURNING WS-VERSION-PTR END-CALL
    IF WS-VERSION-PTR = NULL
        ADD 1 TO WS-FAILS
        DISPLAY "FAIL null version"
    ELSE
        SET ADDRESS OF WS-VERSION TO WS-VERSION-PTR
        MOVE SPACES TO WS-VERSION-TEXT
        STRING WS-VERSION DELIMITED BY LOW-VALUE INTO WS-VERSION-TEXT
        END-STRING
        IF WS-VERSION-TEXT = SPACES
            ADD 1 TO WS-FAILS
            DISPLAY "FAIL empty version"
        END-IF
    END-IF
    CALL "rm_teos10_bulk_function_id" USING
        BY REFERENCE Z"rho_t" RETURNING WS-BULK-ID
    END-CALL
    IF WS-BULK-ID < 0
        ADD 1 TO WS-FAILS
    ELSE
        MOVE WS-BULK-ID TO WS-BULK-ARG
        CALL "rm_teos10_bulk_input_count" USING
            BY VALUE WS-BULK-ARG RETURNING RC
        END-CALL
        IF RC NOT = 3 ADD 1 TO WS-FAILS END-IF
        CALL "rm_teos10_bulk_output_count" USING
            BY VALUE WS-BULK-ARG RETURNING RC
        END-CALL
        IF RC NOT = 1 ADD 1 TO WS-FAILS END-IF
    END-IF
    CALL "rm_teos10_bulk_function_id" USING
        BY REFERENCE Z"unknown" RETURNING WS-BULK-ID
    END-CALL
    IF WS-BULK-ID NOT = -1 ADD 1 TO WS-FAILS END-IF
    MOVE 4294967295 TO WS-BULK-ARG
    CALL "rm_teos10_bulk_input_count" USING
        BY VALUE WS-BULK-ARG RETURNING RC
    END-CALL
    IF RC NOT = -1 ADD 1 TO WS-FAILS END-IF
    CALL "rm_teos10_bulk_output_count" USING
        BY VALUE WS-BULK-ARG RETURNING RC
    END-CALL
    IF RC NOT = -1 ADD 1 TO WS-FAILS END-IF.

*> Given the independent geostrophy/frazil table, when each plain and exact
*> uncertain call runs, then every component meets the Rust replay tolerance.
GEO-ROW.
    PERFORM VARYING WS-U-IDX FROM 1 BY 1 UNTIL WS-U-IDX > 3
        COMPUTE ARG-D(WS-U-IDX) = FUNCTION NUMVAL-F(WS-TOKENS(WS-U-IDX + 1))
    END-PERFORM
    IF WS-NAME = "geostrophic_velocity"
        COMPUTE ARG-D(4) = FUNCTION NUMVAL-F(WS-TOKENS(2))
        MOVE 1 TO ARG-D(1)
        MOVE 3 TO ARG-D(2)
        MOVE 50000 TO ARG-D(3)
    END-IF
    PERFORM CALL-IT
    PERFORM GEO-CHECK
    PERFORM CHECK-UNCERTAIN.

GEO-CHECK.
    IF RC NOT = 0
        ADD 1 TO WS-FAILS
        DISPLAY "FAIL geo status " WS-NAME " " RC
        EXIT PARAGRAPH
    END-IF
    IF WS-NAME = "geostrophic_velocity"
        COMPUTE WS-ORACLE = 2 / (FUNCTION NUMVAL-F(WS-TOKENS(3)) * 50000)
        IF FUNCTION ABS(OUT-D(1) - WS-ORACLE) > 1.0E-14 * FUNCTION ABS(WS-ORACLE)
            ADD 1 TO WS-FAILS
            DISPLAY "FAIL velocity value"
        END-IF
        EXIT PARAGRAPH
    END-IF
    PERFORM VARYING WS-COMPONENT FROM 1 BY 1 UNTIL WS-COMPONENT > 3
        COMPUTE WS-ORACLE = FUNCTION NUMVAL-F(WS-TOKENS(WS-COMPONENT + 4))
        COMPUTE WS-BOUND = 1.0E-8 * FUNCTION MAX(FUNCTION ABS(WS-ORACLE), 1.0E-12)
        IF WS-NAME NOT = "frazil_ratios_adiabatic" AND WS-COMPONENT < 3
            COMPUTE WS-BOUND = WS-BOUND / 10
        END-IF
        IF FUNCTION ABS(OUT-D(WS-COMPONENT) - WS-ORACLE) > WS-BOUND
            ADD 1 TO WS-FAILS
            DISPLAY "FAIL geo component " WS-NAME " " WS-COMPONENT
        END-IF
    END-PERFORM.
