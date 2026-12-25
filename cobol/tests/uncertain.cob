>>SOURCE FORMAT FREE
*> Uncertain (-U) calls from COBOL. Part 1 compares value, std_dev and gradient of each
*> function of tests/data/uncertain_reference.tsv with the table (relative 1e-9 on the value,
*> 1e-6 of the largest derivative on each derivative and on std_dev). Part 2 tests the note,
*> near_limit, the std_dev errors, the zero std_dev and the note text call.
*> Run from the repository root with the library on the loader path:
*>   cobc -x -free -fstatic-call -I cobol/copybooks -I cobol/tests cobol/tests/uncertain.cob \
*>        -L target/release -l ricemath_teos10_capi -o target/cobol_uncertain
IDENTIFICATION DIVISION.
PROGRAM-ID. UNCERTAIN-TEST.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT REF ASSIGN TO DYNAMIC WS-PATH
        ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS WS-FS.
DATA DIVISION.
FILE SECTION.
FD REF.
01 REF-LINE PIC X(900).
WORKING-STORAGE SECTION.
COPY RMTEOS10.
COPY RMTEOS10U.
01 WS-PATH    PIC X(256) VALUE "tests/data/uncertain_reference.tsv".
01 WS-FS      PIC XX.
01 WS-NAME    PIC X(40).
01 WS-TOK     PIC X(80) OCCURS 8 TIMES.
01 WS-ROWS    PIC 9(6) VALUE 0.
01 WS-FAILS   PIC 9(6) VALUE 0.
01 WS-NEAR    PIC 9(6) VALUE 0.
01 WS-NIN     PIC 9.
01 WS-I       PIC 9.
01 RC         USAGE BINARY-LONG.
01 WS-O       USAGE COMP-2.
01 WS-B       USAGE COMP-2.
01 WS-SCALE   USAGE COMP-2.
01 WS-SUM     USAGE COMP-2.
01 WS-D       USAGE COMP-2 OCCURS 3 TIMES.
01 WS-PLAIN   USAGE COMP-2.
01 WS-SPECIAL.
   05 WS-SPECIAL-D USAGE COMP-2.
01 WS-SPECIAL-X REDEFINES WS-SPECIAL PIC X(8).
PROCEDURE DIVISION.
MAIN.
    PERFORM RUN-TABLE
    PERFORM RUN-SCENARIOS
    DISPLAY "cobol uncertain: " WS-ROWS " rows, " WS-NEAR " near_limit, " WS-FAILS " differences"
    IF WS-ROWS < 100 OR WS-FAILS > 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

RUN-TABLE.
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
    MOVE SPACES TO WS-NAME
    IF WS-TOK(1)(1:3) = "sw:"
        MOVE WS-TOK(1)(4:) TO WS-NAME
        MOVE 3 TO WS-NIN
    ELSE
        MOVE WS-TOK(1) TO WS-NAME
        MOVE 2 TO WS-NIN
        IF WS-NAME = "pt_from_t_ice"
            MOVE 3 TO WS-NIN
        END-IF
    END-IF
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 3
        COMPUTE RM-U-VALUE(WS-I) = FUNCTION NUMVAL-F(WS-TOK(WS-I + 1))
        COMPUTE RM-U-STD-DEV(WS-I) = 0.000001 * (FUNCTION ABS(RM-U-VALUE(WS-I)) + 1)
        COMPUTE WS-D(WS-I) = FUNCTION NUMVAL-F(WS-TOK(WS-I + 5))
    END-PERFORM
    PERFORM CALL-U
    COMPUTE WS-O = FUNCTION NUMVAL-F(WS-TOK(5))
    MOVE 0 TO WS-SCALE WS-SUM
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > WS-NIN
        IF FUNCTION ABS(WS-D(WS-I)) > WS-SCALE
            MOVE FUNCTION ABS(WS-D(WS-I)) TO WS-SCALE
        END-IF
        COMPUTE WS-SUM = WS-SUM + (WS-D(WS-I) * RM-U-STD-DEV(WS-I)) ** 2
    END-PERFORM
    COMPUTE WS-SUM = FUNCTION SQRT(WS-SUM)
    *> A row at an input limit (p = 0) gives status success and the note near_limit (kind 1):
    *> the value is full, the std_dev and gradient are scaled, so only the value is compared.
    IF RC NOT = RM-TEOS10-OK OR FUNCTION MOD(RM-U-OUT-NOTE(1), 256) = 2
        ADD 1 TO WS-FAILS
        DISPLAY "status or note: " WS-NAME " rc " RC " note " RM-U-OUT-NOTE(1)
        EXIT PARAGRAPH
    END-IF
    IF RM-U-OUT-NOTE(1) NOT = 0
        ADD 1 TO WS-NEAR
    END-IF
    IF FUNCTION ABS(RM-U-OUT-VALUE(1) - WS-O) > 1.0E-9 * FUNCTION ABS(WS-O)
        ADD 1 TO WS-FAILS
        DISPLAY "value differs: " WS-NAME " " RM-U-OUT-VALUE(1) " " WS-O
    END-IF
    IF RM-U-OUT-NOTE(1) NOT = 0
        EXIT PARAGRAPH
    END-IF
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > WS-NIN
        IF FUNCTION ABS(RM-U-OUT-GRAD(WS-I) - WS-D(WS-I)) > 1.0E-6 * WS-SCALE
            ADD 1 TO WS-FAILS
            DISPLAY "gradient differs: " WS-NAME " " WS-I
        END-IF
    END-PERFORM
    IF FUNCTION ABS(RM-U-OUT-STD-DEV(1) - WS-SUM) > 1.0E-6 * WS-SUM
        ADD 1 TO WS-FAILS
        DISPLAY "std_dev differs: " WS-NAME " " RM-U-OUT-STD-DEV(1) " " WS-SUM
    END-IF.

CALL-U.
    INITIALIZE RM-ERROR-DETAIL
    MOVE 0 TO RM-U-OUT-NOTE(1)
    *> literal CALLs: a CALL by a name in a variable is not linked by -fstatic-call
    COPY uncertain_dispatch.
    .

RUN-SCENARIOS.
    *> 1: near_limit. sa = 0.005 is within 2 std_dev of the limit 0: status success, full result.
    MOVE "rho_t" TO WS-NAME
    MOVE 0.005 TO RM-U-VALUE(1)
    MOVE 10 TO RM-U-VALUE(2)
    MOVE 100 TO RM-U-VALUE(3)
    MOVE 0.01 TO RM-U-STD-DEV(1)
    MOVE 0.01 TO RM-U-STD-DEV(2)
    MOVE 1 TO RM-U-STD-DEV(3)
    PERFORM CALL-U
    MOVE RM-U-OUT-NOTE(1) TO RM-U-NOTE
    PERFORM RM-NOTE-TEXT-U
    DISPLAY "near_limit: rc " RC " note " RM-U-NOTE " text " RM-U-NOTE-TEXT
    IF RC NOT = 0 OR RM-U-NOTE NOT = 257 OR RM-U-NOTE-TEXT NOT = "near_limit: input 0"
       OR RM-U-OUT-VALUE(1) < 999 OR RM-U-OUT-STD-DEV(1) NOT > 0
        ADD 1 TO WS-FAILS
        DISPLAY "near_limit scenario differs"
    END-IF
    *> 2: the value has the same bits as the plain result.
    CALL "rm_teos10_rho_t" USING BY VALUE RM-U-VALUE(1) RM-U-VALUE(2) RM-U-VALUE(3)
        BY REFERENCE WS-PLAIN RM-ERROR-DETAIL RETURNING RC
    END-CALL
    IF WS-PLAIN NOT = RM-U-OUT-VALUE(1)
        ADD 1 TO WS-FAILS
        DISPLAY "value not equal to the plain result"
    END-IF
    *> 3: all inputs exact: std_dev is 0 and the note is none.
    MOVE 35 TO RM-U-VALUE(1)
    MOVE 0 TO RM-U-STD-DEV(1) RM-U-STD-DEV(2) RM-U-STD-DEV(3)
    PERFORM CALL-U
    IF RC NOT = 0 OR RM-U-OUT-STD-DEV(1) NOT = 0 OR RM-U-OUT-NOTE(1) NOT = 0
        ADD 1 TO WS-FAILS
        DISPLAY "exact scenario differs"
    END-IF
    *> 4: a negative, infinite or NaN std_dev gives an error that names std_dev.
    MOVE -0.5 TO RM-U-STD-DEV(2)
    PERFORM STD-DEV-CASE
    MOVE X"000000000000F07F" TO WS-SPECIAL-X
    MOVE WS-SPECIAL-D TO RM-U-STD-DEV(2)
    PERFORM STD-DEV-CASE
    MOVE X"000000000000F87F" TO WS-SPECIAL-X
    MOVE WS-SPECIAL-D TO RM-U-STD-DEV(2)
    PERFORM STD-DEV-CASE
    *> 6: a corner (saturation fraction f = 0 of t_freezing_air): status success, note near_limit
    *> that names input 2, and std_dev at least the std_dev of the same call away from the seam.
    MOVE 35 TO RM-U-VALUE(1)
    MOVE 100 TO RM-U-VALUE(2)
    MOVE 0 TO RM-U-VALUE(3)
    MOVE 0.01 TO RM-U-STD-DEV(1)
    MOVE 1 TO RM-U-STD-DEV(2)
    MOVE 0.1 TO RM-U-STD-DEV(3)
    CALL "rm_teos10_t_freezing_air_propagate" USING
        BY REFERENCE RM-U-VALUE(1) RM-U-STD-DEV(1)
        BY VALUE RM-U-NO-CORR
        BY REFERENCE RM-U-OUT-VALUE(1) RM-U-OUT-STD-DEV(1)
        RM-U-OUT-NOTE(1) RM-U-OUT-GRAD(1) RM-ERROR-DETAIL RETURNING RC
    END-CALL
    DISPLAY "corner: rc " RC " note " RM-U-OUT-NOTE(1) " std_dev " RM-U-OUT-STD-DEV(1)
    IF RC NOT = 0 OR RM-U-OUT-NOTE(1) NOT = 769 OR RM-U-OUT-STD-DEV(1) NOT > 0
        ADD 1 TO WS-FAILS
        DISPLAY "corner scenario differs"
    END-IF
    *> 5: the note text of every kind.
    MOVE 2 TO RM-U-NOTE
    PERFORM RM-NOTE-TEXT-U
    IF RM-U-NOTE-TEXT NOT = "unavailable"
        ADD 1 TO WS-FAILS
        DISPLAY "unavailable text differs: " RM-U-NOTE-TEXT
    END-IF
    MOVE 0 TO RM-U-NOTE
    PERFORM RM-NOTE-TEXT-U
    IF RM-U-NOTE-TEXT NOT = "no note"
        ADD 1 TO WS-FAILS
    END-IF
    MOVE 770 TO RM-U-NOTE
    PERFORM RM-NOTE-TEXT-U
    IF RM-U-NOTE-TEXT NOT = "unavailable: input 2"
        ADD 1 TO WS-FAILS
        DISPLAY "unavailable input text differs: " RM-U-NOTE-TEXT
    END-IF.

STD-DEV-CASE.
    PERFORM CALL-U
    INSPECT RM-DETAIL-FIELD REPLACING ALL LOW-VALUE BY SPACE
    IF FUNCTION MOD(RC, 256) NOT = RM-TEOS10-INVALID-STD-DEV OR RM-DETAIL-FIELD NOT = "std_dev"
        ADD 1 TO WS-FAILS
        DISPLAY "std_dev error differs: rc " RC " field " RM-DETAIL-FIELD
    END-IF.

COPY RMTEOS10UP.
