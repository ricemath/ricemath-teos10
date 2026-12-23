>>SOURCE FORMAT FREE
*> Compare t_freezing_air and ct_freezing_air, called from COBOL, with the
*> reference files tests/data/freezing_air.tsv (f64) and freezing_air_f32.tsv
*> (f32), read in place, at the tolerance of the Rust test:
*> |y - o| <= k * eps * scale. A row with an error name must give status 1
*> (invalid input) and the field name of the row in the error detail.
*> Run from the repository root with the library on the loader path:
*>   cobc -x -free -fstatic-call -I cobol/copybooks cobol/tests/freezing_air.cob \
*>        -L target/release -l ricemath_teos10_capi -o target/freezing_air
IDENTIFICATION DIVISION.
PROGRAM-ID. FREEZING-AIR.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT REF ASSIGN TO DYNAMIC WS-PATH
        ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS WS-FS.
DATA DIVISION.
FILE SECTION.
FD REF.
01 REF-LINE PIC X(600).
WORKING-STORAGE SECTION.
COPY RMTEOS10.
01 WS-PATH    PIC X(256).
01 WS-FS      PIC XX.
01 WS-SINGLE  PIC 9 VALUE 0.
01 WS-FN      PIC X(40).
01 WS-NAME    PIC X(24).
01 WS-TOK     PIC X(64) OCCURS 8 TIMES.
01 WS-ERR     PIC X(64).
01 WS-ERR-KIND  PIC X(24).
01 WS-ERR-FIELD PIC X(32).
01 WS-ROWS    PIC 9(6) VALUE 0.
01 WS-FAILS   PIC 9(6) VALUE 0.
01 RC         USAGE BINARY-LONG.
01 WS-K       USAGE COMP-2.
01 WS-SCALE   USAGE COMP-2.
01 WS-O       USAGE COMP-2.
01 WS-EPS     USAGE COMP-2.
01 WS-TOLER   USAGE COMP-2.
01 WS-DIFF    USAGE COMP-2.
01 ARG-D      USAGE COMP-2 OCCURS 3 TIMES.
01 ARG-F      USAGE COMP-1 OCCURS 3 TIMES.
*> cobc calls a C function with no prototype, so a COMP-1 BY VALUE is widened to a double
*> and the f32 export reads the wrong bits. Each f32 argument is therefore sent as a double
*> whose low 4 bytes are the float (x86-64 and AArch64 little endian: the callee reads them).
01 ARG-PACK.
   05 ARG-PACK-ITEM OCCURS 3 TIMES.
      10 ARG-PACK-F USAGE COMP-1.
      10 ARG-PACK-PAD PIC X(4).
01 ARG-PACK-X REDEFINES ARG-PACK.
   05 ARG-PD     USAGE COMP-2 OCCURS 3 TIMES.
01 OUT-D      USAGE COMP-2 VALUE 0.
01 OUT-F      USAGE COMP-1 VALUE 0.
01 WS-SPECIAL.
   05 WS-SPECIAL-D USAGE COMP-2.
01 WS-SPECIAL-X REDEFINES WS-SPECIAL PIC X(8).
01 WS-I       PIC 9.
PROCEDURE DIVISION.
MAIN.
    MOVE "tests/data/freezing_air.tsv" TO WS-PATH
    MOVE 0 TO WS-SINGLE
    PERFORM RUN-FILE
    MOVE "tests/data/freezing_air_f32.tsv" TO WS-PATH
    MOVE 1 TO WS-SINGLE
    PERFORM RUN-FILE
    DISPLAY "freezing_air: " WS-ROWS " rows, " WS-FAILS " differences"
    IF WS-ROWS < 200 OR WS-FAILS > 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

RUN-FILE.
    OPEN INPUT REF
    IF WS-FS NOT = "00"
        DISPLAY "cannot open " WS-PATH
        MOVE 2 TO RETURN-CODE
        STOP RUN
    END-IF
    PERFORM UNTIL WS-FS NOT = "00"
        READ REF
            AT END MOVE "10" TO WS-FS
            NOT AT END PERFORM DO-ROW
        END-READ
    END-PERFORM
    CLOSE REF.

DO-ROW.
    IF REF-LINE(1:1) = "#" OR REF-LINE(1:8) = "function"
        EXIT PARAGRAPH
    END-IF
    MOVE SPACES TO WS-TOK(1) WS-TOK(2) WS-TOK(3) WS-TOK(4)
                   WS-TOK(5) WS-TOK(6) WS-TOK(7) WS-TOK(8)
    UNSTRING REF-LINE DELIMITED BY X"09" INTO
        WS-TOK(1) WS-TOK(2) WS-TOK(3) WS-TOK(4)
        WS-TOK(5) WS-TOK(6) WS-TOK(7) WS-TOK(8)
    END-UNSTRING
    ADD 1 TO WS-ROWS
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 3
        PERFORM TOKEN-TO-ARG
    END-PERFORM
    MOVE 0 TO OUT-D OUT-F
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 3
        MOVE ARG-F(WS-I) TO ARG-PACK-F(WS-I)
        MOVE LOW-VALUES TO ARG-PACK-PAD(WS-I)
    END-PERFORM
    INITIALIZE RM-ERROR-DETAIL
    *> literal CALLs: a CALL by a name in a variable is not linked by -fstatic-call
    EVALUATE TRUE
    WHEN WS-TOK(1) = "t_freezing_air" AND WS-SINGLE = 1
        CALL "rm_teos10_t_freezing_air_f32" USING BY VALUE ARG-PD(1) ARG-PD(2) ARG-PD(3)
            BY REFERENCE OUT-F RM-ERROR-DETAIL RETURNING RC
        MOVE OUT-F TO OUT-D
    WHEN WS-TOK(1) = "t_freezing_air"
        CALL "rm_teos10_t_freezing_air" USING BY VALUE ARG-D(1) ARG-D(2) ARG-D(3)
            BY REFERENCE OUT-D RM-ERROR-DETAIL RETURNING RC
    WHEN WS-TOK(1) = "ct_freezing_air" AND WS-SINGLE = 1
        CALL "rm_teos10_ct_freezing_air_f32" USING BY VALUE ARG-PD(1) ARG-PD(2) ARG-PD(3)
            BY REFERENCE OUT-F RM-ERROR-DETAIL RETURNING RC
        MOVE OUT-F TO OUT-D
    WHEN WS-TOK(1) = "ct_freezing_air"
        CALL "rm_teos10_ct_freezing_air" USING BY VALUE ARG-D(1) ARG-D(2) ARG-D(3)
            BY REFERENCE OUT-D RM-ERROR-DETAIL RETURNING RC
    WHEN OTHER
        MOVE -1 TO RC
    END-EVALUATE
    IF WS-TOK(5) NOT = "-"
        MOVE SPACES TO WS-ERR-KIND WS-ERR-FIELD
        UNSTRING WS-TOK(5) DELIMITED BY ":" INTO WS-ERR-KIND WS-ERR-FIELD
        END-UNSTRING
        *> the code is the kind plus 256 times the input position; the field ends with NUL
        INSPECT RM-DETAIL-FIELD REPLACING ALL LOW-VALUE BY SPACE
        IF FUNCTION MOD(RC, 256) NOT = RM-TEOS10-INVALID-INPUT
           OR RM-DETAIL-FIELD NOT = WS-ERR-FIELD
            ADD 1 TO WS-FAILS
            DISPLAY "error row differs: " WS-TOK(1) " " WS-TOK(5)
        END-IF
    ELSE
        COMPUTE WS-O = FUNCTION NUMVAL-F(WS-TOK(6)(1:22))
        COMPUTE WS-SCALE = FUNCTION NUMVAL-F(WS-TOK(7))
        COMPUTE WS-K = FUNCTION NUMVAL-F(WS-TOK(8))
        IF WS-SINGLE = 1
            MOVE 1.1920928955078125E-07 TO WS-EPS
        ELSE
            MOVE 2.220446049250313E-16 TO WS-EPS
        END-IF
        COMPUTE WS-TOLER = WS-K * WS-EPS * WS-SCALE
        COMPUTE WS-DIFF = FUNCTION ABS(OUT-D - WS-O)
        IF RC NOT = RM-TEOS10-OK OR WS-DIFF > WS-TOLER
            ADD 1 TO WS-FAILS
            DISPLAY "differs: " WS-TOK(1) " " WS-TOK(2) " " WS-TOK(3)
                " " WS-TOK(4) " diff " WS-DIFF
        END-IF
    END-IF.

TOKEN-TO-ARG.
    *> the file holds nan and inf as text: set their bits (little endian)
    EVALUATE WS-TOK(WS-I + 1)
    WHEN "nan"
        MOVE X"000000000000F87F" TO WS-SPECIAL-X
        MOVE WS-SPECIAL-D TO ARG-D(WS-I)
    WHEN "inf"
        MOVE X"000000000000F07F" TO WS-SPECIAL-X
        MOVE WS-SPECIAL-D TO ARG-D(WS-I)
    WHEN OTHER
        COMPUTE ARG-D(WS-I) = FUNCTION NUMVAL-F(WS-TOK(WS-I + 1))
    END-EVALUATE
    MOVE ARG-D(WS-I) TO ARG-F(WS-I).
