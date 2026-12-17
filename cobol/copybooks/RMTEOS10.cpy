*> RMTEOS10.cpy: status codes, detail flags and the error detail record of
*> capi/include/ricemath_teos10.h. Free source format.
*>
*> Layout of rm_teos10_error_detail (208 bytes, every field on its natural
*> boundary, so no SYNCHRONIZED clause is needed):
*>   int32 code, uint32 set, uint64 expected, found, index,
*>   double expected_value, found_value, char field[32], char reason[128].
*>
*> Call rule: double is COMP-2, float is COMP-1, int32_t is BINARY-LONG,
*> uint32_t is BINARY-LONG UNSIGNED, size_t is BINARY-DOUBLE UNSIGNED.
*> A scalar goes BY VALUE; a result, an array and the detail go BY REFERENCE.
*> The function result (int32_t code) is taken with RETURNING.
*> A string result (const char *) is taken with RETURNING a POINTER.
78 RM-TEOS10-OK                    VALUE 0.
78 RM-TEOS10-INVALID-INPUT         VALUE 1.
78 RM-TEOS10-NO-VALUE              VALUE 2.
78 RM-TEOS10-NO-CONVERGENCE        VALUE 3.
78 RM-TEOS10-NULL-POINTER          VALUE 4.
78 RM-TEOS10-PANIC                 VALUE 5.
78 RM-TEOS10-UNKNOWN-ERROR         VALUE 6.
78 RM-TEOS10-DETAIL-EXPECTED       VALUE 1.
78 RM-TEOS10-DETAIL-FOUND          VALUE 2.
78 RM-TEOS10-DETAIL-INDEX          VALUE 4.
78 RM-TEOS10-DETAIL-EXPECTED-VALUE VALUE 8.
78 RM-TEOS10-DETAIL-FOUND-VALUE    VALUE 16.

01 RM-ERROR-DETAIL.
   05 RM-DETAIL-CODE           USAGE BINARY-LONG.
   05 RM-DETAIL-SET            USAGE BINARY-LONG UNSIGNED.
   05 RM-DETAIL-EXPECTED       USAGE BINARY-DOUBLE UNSIGNED.
   05 RM-DETAIL-FOUND          USAGE BINARY-DOUBLE UNSIGNED.
   05 RM-DETAIL-INDEX          USAGE BINARY-DOUBLE UNSIGNED.
   05 RM-DETAIL-EXPECTED-VALUE USAGE COMP-2.
   05 RM-DETAIL-FOUND-VALUE    USAGE COMP-2.
   05 RM-DETAIL-FIELD          PIC X(32).
   05 RM-DETAIL-REASON         PIC X(128).
