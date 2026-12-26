>>SOURCE FORMAT FREE
*> Test geo_strf_dyn_height_trapz, geo_strf_montgomery_trapz and n_squared_profile,
*> called from COBOL. The profile and the expected values are read in place from
*> tests/data/geo_frazil.tsv (relative tolerance 1e-9, as in tests/geostrophy.rs, p_ref 1000).
*> n_squared_profile must equal n_squared of each pair bit for bit, and p_mid the midpoint.
*> Invalid input: n = 1 gives kind 1 and field "sa"; p_ref outside the profile gives "p_ref".
*> Build and run from the repository root with the library on the loader path:
*>   cobc -x -free -fstatic-call -I cobol/copybooks cobol/tests/profiles.cob \
*>        -L target/release -l ricemath_teos10_capi -o target/profiles
IDENTIFICATION DIVISION.
PROGRAM-ID. PROFILES.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT DATA-FILE ASSIGN TO DYNAMIC WS-PATH
        ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS WS-FS.
DATA DIVISION.
FILE SECTION.
FD DATA-FILE.
01 DATA-LINE PIC X(300).
WORKING-STORAGE SECTION.
COPY RMTEOS10.
01 WS-PATH    PIC X(256) VALUE "tests/data/geo_frazil.tsv".
01 WS-FS      PIC XX.
01 SA-V.
   05 SA USAGE COMP-2 OCCURS 4 TIMES.
01 CT-V.
   05 CT USAGE COMP-2 OCCURS 4 TIMES.
01 P-V.
   05 P  USAGE COMP-2 OCCURS 4 TIMES.
01 H-WANT-V.
   05 H-WANT USAGE COMP-2 OCCURS 4 TIMES.
01 M-WANT-V.
   05 M-WANT USAGE COMP-2 OCCURS 4 TIMES.
01 H-GOT-V.
   05 H-GOT USAGE COMP-2 OCCURS 4 TIMES.
01 M-GOT-V.
   05 M-GOT USAGE COMP-2 OCCURS 4 TIMES.
01 N2-V.
   05 N2 USAGE COMP-2 OCCURS 4 TIMES.
01 MID-V.
   05 MID USAGE COMP-2 OCCURS 4 TIMES.
01 TAG        PIC X(40).
01 TOK.
   05 T PIC X(40) OCCURS 5 TIMES.
01 WS-ROWS    PIC 9 VALUE 0.
01 WS-I       PIC 9.
01 WS-J       PIC 9.
01 RC         USAGE BINARY-LONG.
01 WS-N       USAGE BINARY-DOUBLE UNSIGNED.
01 WS-PREF    USAGE COMP-2.
01 WS-GRAV    USAGE COMP-2 VALUE 9.8.
01 WS-OUT     USAGE COMP-2.
01 WS-WANT    USAGE COMP-2.
01 WS-TOL     USAGE COMP-2.
01 WS-FAILS   PIC 9(4) VALUE 0.
PROCEDURE DIVISION.
MAIN.
    OPEN INPUT DATA-FILE
    IF WS-FS NOT = "00"
        DISPLAY "profiles: cannot open " FUNCTION TRIM(WS-PATH)
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    PERFORM UNTIL WS-FS NOT = "00"
        READ DATA-FILE
            AT END MOVE "10" TO WS-FS
            NOT AT END PERFORM ONE-LINE
        END-READ
    END-PERFORM
    CLOSE DATA-FILE
    IF WS-ROWS NOT = 4
        DISPLAY "profiles: expected 4 rows, got " WS-ROWS
        ADD 1 TO WS-FAILS
    END-IF
    MOVE 4 TO WS-N
    MOVE 1000.0 TO WS-PREF
    INITIALIZE RM-ERROR-DETAIL
    CALL "rm_teos10_geo_strf_dyn_height_trapz" USING BY REFERENCE SA-V CT-V P-V
        BY VALUE WS-N WS-PREF BY REFERENCE H-GOT-V RM-ERROR-DETAIL RETURNING RC
    END-CALL
    IF RC NOT = 0
        DISPLAY "profiles: dyn_height status " RC
        ADD 1 TO WS-FAILS
    END-IF
    CALL "rm_teos10_geo_strf_montgomery_trapz" USING BY REFERENCE SA-V CT-V P-V
        BY VALUE WS-N WS-PREF BY REFERENCE M-GOT-V RM-ERROR-DETAIL RETURNING RC
    END-CALL
    IF RC NOT = 0
        DISPLAY "profiles: montgomery status " RC
        ADD 1 TO WS-FAILS
    END-IF
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 4
        COMPUTE WS-TOL = 1.0E-9 * FUNCTION MAX(FUNCTION ABS(H-WANT(WS-I)), 1.0E-12)
        IF FUNCTION ABS(H-GOT(WS-I) - H-WANT(WS-I)) > WS-TOL
            DISPLAY "profiles: dyn_height differs at " WS-I
            ADD 1 TO WS-FAILS
        END-IF
        COMPUTE WS-TOL = 1.0E-9 * FUNCTION MAX(FUNCTION ABS(M-WANT(WS-I)), 1.0E-12)
        IF FUNCTION ABS(M-GOT(WS-I) - M-WANT(WS-I)) > WS-TOL
            DISPLAY "profiles: montgomery differs at " WS-I
            ADD 1 TO WS-FAILS
        END-IF
    END-PERFORM
    *> n_squared_profile against n_squared of each pair
    INITIALIZE RM-ERROR-DETAIL
    CALL "rm_teos10_n_squared_profile" USING BY REFERENCE SA-V CT-V P-V
        BY VALUE WS-N WS-GRAV BY REFERENCE N2-V MID-V RM-ERROR-DETAIL RETURNING RC
    END-CALL
    IF RC NOT = 0
        DISPLAY "profiles: n_squared_profile status " RC
        ADD 1 TO WS-FAILS
    END-IF
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 3
        COMPUTE WS-J = WS-I + 1
        CALL "rm_teos10_n_squared" USING BY VALUE
            SA(WS-I) CT(WS-I) P(WS-I) SA(WS-J) CT(WS-J) P(WS-J) WS-GRAV
            BY REFERENCE WS-OUT RM-ERROR-DETAIL RETURNING RC
        END-CALL
        IF RC NOT = 0 OR WS-OUT NOT = N2(WS-I)
            DISPLAY "profiles: n2 differs at " WS-I
            ADD 1 TO WS-FAILS
        END-IF
        COMPUTE WS-WANT = (P(WS-I) + P(WS-J)) / 2
        IF WS-WANT NOT = MID(WS-I)
            DISPLAY "profiles: p_mid differs at " WS-I
            ADD 1 TO WS-FAILS
        END-IF
    END-PERFORM
    *> invalid input: one point
    MOVE 1 TO WS-N
    INITIALIZE RM-ERROR-DETAIL
    CALL "rm_teos10_geo_strf_dyn_height_trapz" USING BY REFERENCE SA-V CT-V P-V
        BY VALUE WS-N WS-PREF BY REFERENCE H-GOT-V RM-ERROR-DETAIL RETURNING RC
    END-CALL
    PERFORM CHECK-FIELD-SA
    INITIALIZE RM-ERROR-DETAIL
    CALL "rm_teos10_geo_strf_montgomery_trapz" USING BY REFERENCE SA-V CT-V P-V
        BY VALUE WS-N WS-PREF BY REFERENCE M-GOT-V RM-ERROR-DETAIL RETURNING RC
    END-CALL
    PERFORM CHECK-FIELD-SA
    INITIALIZE RM-ERROR-DETAIL
    CALL "rm_teos10_n_squared_profile" USING BY REFERENCE SA-V CT-V P-V
        BY VALUE WS-N WS-GRAV BY REFERENCE N2-V MID-V RM-ERROR-DETAIL RETURNING RC
    END-CALL
    PERFORM CHECK-FIELD-SA
    *> invalid input: p_ref above the profile
    MOVE 4 TO WS-N
    MOVE 1.0E6 TO WS-PREF
    INITIALIZE RM-ERROR-DETAIL
    CALL "rm_teos10_geo_strf_dyn_height_trapz" USING BY REFERENCE SA-V CT-V P-V
        BY VALUE WS-N WS-PREF BY REFERENCE H-GOT-V RM-ERROR-DETAIL RETURNING RC
    END-CALL
    INSPECT RM-DETAIL-FIELD REPLACING ALL LOW-VALUE BY SPACE
    IF FUNCTION MOD(RC, 256) NOT = 1 OR RM-DETAIL-FIELD NOT = "p_ref"
        DISPLAY "profiles: bad p_ref gave status " RC " field " RM-DETAIL-FIELD
        ADD 1 TO WS-FAILS
    END-IF
    DISPLAY "profiles: " WS-FAILS " differences"
    IF WS-FAILS > 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

CHECK-FIELD-SA.
    *> the code is the kind plus 256 times the input position; the field ends with NUL
    INSPECT RM-DETAIL-FIELD REPLACING ALL LOW-VALUE BY SPACE
    IF FUNCTION MOD(RC, 256) NOT = 1 OR RM-DETAIL-FIELD NOT = "sa"
        DISPLAY "profiles: n = 1 gave status " RC " field " RM-DETAIL-FIELD
        ADD 1 TO WS-FAILS
    END-IF.

ONE-LINE.
    MOVE SPACES TO TOK
    UNSTRING DATA-LINE DELIMITED BY X"09" INTO TAG T(1) T(2) T(3) T(4) T(5)
    END-UNSTRING
    IF TAG = "geo_strf_dyn_height_trapz"
        ADD 1 TO WS-ROWS
        MOVE FUNCTION NUMVAL-F(T(1)) TO SA(WS-ROWS)
        MOVE FUNCTION NUMVAL-F(T(2)) TO CT(WS-ROWS)
        MOVE FUNCTION NUMVAL-F(T(3)) TO P(WS-ROWS)
        MOVE FUNCTION NUMVAL-F(T(4)) TO H-WANT(WS-ROWS)
        MOVE FUNCTION NUMVAL-F(T(5)) TO M-WANT(WS-ROWS)
    END-IF.
