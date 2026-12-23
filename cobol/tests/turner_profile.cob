>>SOURCE FORMAT FREE
*> Test turner_profile, called from COBOL: each element of the profile must equal
*> turner_angle and stability_ratio of the same pair (bit for bit), p_mid must be the
*> midpoint of the two pressures, and n = 1 must give status 1 with field "sa".
*> Build and run from the repository root with the library on the loader path:
*>   cobc -x -free -fstatic-call -I cobol/copybooks cobol/tests/turner_profile.cob \
*>        -L target/release -l ricemath_teos10_capi -o target/turner_profile
IDENTIFICATION DIVISION.
PROGRAM-ID. TURNER-PROFILE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMTEOS10.
01 SA-V.
   05 SA USAGE COMP-2 OCCURS 4 TIMES.
01 CT-V.
   05 CT USAGE COMP-2 OCCURS 4 TIMES.
01 P-V.
   05 P  USAGE COMP-2 OCCURS 4 TIMES.
01 TU-V.
   05 TU USAGE COMP-2 OCCURS 3 TIMES.
01 RR-V.
   05 RR USAGE COMP-2 OCCURS 3 TIMES.
01 MID-V.
   05 MID USAGE COMP-2 OCCURS 3 TIMES.
01 RC         USAGE BINARY-LONG.
01 WS-N       USAGE BINARY-DOUBLE UNSIGNED.
01 WS-I       PIC 9.
01 WS-J       PIC 9.
01 WS-OUT     USAGE COMP-2.
01 WS-WANT    USAGE COMP-2.
01 WS-FAILS   PIC 9(4) VALUE 0.
PROCEDURE DIVISION.
MAIN.
    MOVE 35.0 TO SA(1)  MOVE 34.97 TO SA(2)  MOVE 34.9 TO SA(3)  MOVE 35.2 TO SA(4)
    MOVE 15.0 TO CT(1)  MOVE 14.8 TO CT(2)   MOVE 14.0 TO CT(3)  MOVE 14.5 TO CT(4)
    MOVE 0.0 TO P(1)    MOVE 10.0 TO P(2)    MOVE 100.0 TO P(3)  MOVE 300.0 TO P(4)
    MOVE 4 TO WS-N
    INITIALIZE RM-ERROR-DETAIL
    CALL "rm_teos10_turner_profile" USING BY REFERENCE SA-V CT-V P-V
        BY VALUE WS-N BY REFERENCE TU-V RR-V MID-V RM-ERROR-DETAIL RETURNING RC
    END-CALL
    IF RC NOT = 0
        DISPLAY "turner_profile: status " RC
        ADD 1 TO WS-FAILS
    END-IF
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 3
        COMPUTE WS-J = WS-I + 1
        CALL "rm_teos10_turner_angle" USING BY VALUE
            SA(WS-I) CT(WS-I) P(WS-I) SA(WS-J) CT(WS-J) P(WS-J)
            BY REFERENCE WS-OUT RM-ERROR-DETAIL RETURNING RC
        END-CALL
        IF RC NOT = 0 OR WS-OUT NOT = TU(WS-I)
            DISPLAY "turner_profile: tu differs at " WS-I
            ADD 1 TO WS-FAILS
        END-IF
        CALL "rm_teos10_stability_ratio" USING BY VALUE
            SA(WS-I) CT(WS-I) P(WS-I) SA(WS-J) CT(WS-J) P(WS-J)
            BY REFERENCE WS-OUT RM-ERROR-DETAIL RETURNING RC
        END-CALL
        IF RC NOT = 0 OR WS-OUT NOT = RR(WS-I)
            DISPLAY "turner_profile: rsubrho differs at " WS-I
            ADD 1 TO WS-FAILS
        END-IF
        COMPUTE WS-WANT = (P(WS-I) + P(WS-J)) / 2
        IF WS-WANT NOT = MID(WS-I)
            DISPLAY "turner_profile: p_mid differs at " WS-I
            ADD 1 TO WS-FAILS
        END-IF
    END-PERFORM
    MOVE 1 TO WS-N
    INITIALIZE RM-ERROR-DETAIL
    CALL "rm_teos10_turner_profile" USING BY REFERENCE SA-V CT-V P-V
        BY VALUE WS-N BY REFERENCE TU-V RR-V MID-V RM-ERROR-DETAIL RETURNING RC
    END-CALL
    *> the code is the kind plus 256 times the input position; the field ends with NUL
    INSPECT RM-DETAIL-FIELD REPLACING ALL LOW-VALUE BY SPACE
    IF FUNCTION MOD(RC, 256) NOT = 1 OR RM-DETAIL-FIELD NOT = "sa"
        DISPLAY "turner_profile: n = 1 gave status " RC " field " RM-DETAIL-FIELD
        ADD 1 TO WS-FAILS
    END-IF
    DISPLAY "turner_profile: " WS-FAILS " differences"
    IF WS-FAILS > 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.
