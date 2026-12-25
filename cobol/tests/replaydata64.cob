      *> Replays the reference files of tests/data (as converted by
      *> cobol/tools/make_data_replay.py into data64.dat) for the functions
      *> that replay64 does not cover.
      *> A value row must agree: |y - o| <= k * eps * scale (exact when
      *> scale is 0). An error row must give a status of the stated kind;
      *> the process goes on.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAYDATA64.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASES ASSIGN TO "target/cobol/data64.dat"
               ORGANIZATION IS SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD CASES.
       01 REC.
          05 R-FN        COMP-5 PIC S9(9).
          05 R-SHORT     COMP-5 PIC S9(9).
          05 R-N         COMP-5 PIC S9(9).
          05 R-NP        COMP-5 PIC S9(9).
          05 R-NV        COMP-5 PIC S9(9).
          05 R-NW        COMP-5 PIC S9(9).
          05 R-IDX       COMP-5 PIC S9(9).
          05 R-KIND      COMP-5 PIC S9(9).
          05 ARG         COMP-2 OCCURS 16.
          05 R-O         COMP-2.
          05 R-SCALE     COMP-2.
          05 R-K         COMP-2.
          05 MU          COMP-2 OCCURS 64.
          05 PS          COMP-2 OCCURS 192.
          05 VL          COMP-2 OCCURS 192.
       WORKING-STORAGE SECTION.
       COPY RMCONST.
       COPY RMDETAIL.
       01 ACC          COMP-2 OCCURS 192.
       01 PC           COMP-2 OCCURS 192.
       01 VC           COMP-2 OCCURS 192.
       01 JP           COMP-2 OCCURS 192.
       01 JV           COMP-2 OCCURS 192.
       01 RES          COMP-2 OCCURS 400.
       01 ONE          COMP-2.
       01 VA           COMP-2 OCCURS 3.
       01 VB           COMP-2 OCCURS 3.
       01 VC2          COMP-2 OCCURS 3.
       01 VD           COMP-2 OCCURS 3.
       01 EPS          COMP-2 VALUE 2.220446049250313E-16.
       01 TOL          COMP-2.
       01 TINY         COMP-2 VALUE 1.0E-100.
       01 NEG-TINY     COMP-2 VALUE -1.0E-100.
       01 DIFF         COMP-2.
       01 Y            COMP-2.
       01 ST           BINARY-LONG.
       01 KIND         BINARY-LONG.
       01 NS           BINARY-LONG UNSIGNED.
       01 SZ-N         BINARY-DOUBLE UNSIGNED.
       01 PRES         BINARY-DOUBLE UNSIGNED.
       01 SZ-NP        BINARY-DOUBLE UNSIGNED.
       01 SZ-NV        BINARY-DOUBLE UNSIGNED.
       01 SZ-NW        BINARY-DOUBLE UNSIGNED.
       01 SZ-PC        BINARY-DOUBLE UNSIGNED.
       01 SZ-VC        BINARY-DOUBLE UNSIGNED.
       01 I            BINARY-LONG.
       01 NRES         BINARY-LONG.
       01 BODY         BINARY-LONG.
       01 CMP          BINARY-LONG.
       01 ROWS         BINARY-LONG VALUE 0.
       01 ERR-ROWS     BINARY-LONG VALUE 0.
       01 BAD          BINARY-LONG VALUE 0.
       01 EOF-FLAG     PIC X VALUE "N".
       PROCEDURE DIVISION.
       MAIN.
           OPEN INPUT CASES
           PERFORM UNTIL EOF-FLAG = "Y"
               READ CASES
                   AT END MOVE "Y" TO EOF-FLAG
                   NOT AT END PERFORM ONE-ROW
               END-READ
           END-PERFORM
           CLOSE CASES
           DISPLAY "replaydata64: " ROWS " rows, " ERR-ROWS
               " error rows, " BAD " failures"
           IF BAD NOT = 0 OR ROWS < 1000 OR ERR-ROWS < 10
               DISPLAY "replaydata64: FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "replaydata64: ok"
           END-IF
           STOP RUN.

       ONE-ROW.
           MOVE R-N TO SZ-N SZ-PC SZ-VC
           MOVE R-NP TO SZ-NP
           MOVE R-NV TO SZ-NV
           MOVE R-NW TO SZ-NW
           IF R-SHORT = 4 AND R-N > 0
               COMPUTE SZ-PC = R-N - 1
           END-IF
           IF R-SHORT = 5 AND R-N > 0
               COMPUTE SZ-VC = R-N - 1
           END-IF
           MOVE 0 TO NRES
           MOVE -1 TO ST
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 192
               MOVE 0 TO ACC (I) PC (I) VC (I) JP (I) JV (I)
           END-PERFORM
           PERFORM LOAD-VECS
           EVALUATE R-FN
           WHEN 0 THRU 1
               COMPUTE NS = ARG (3)
               PERFORM SUZUKI
               PERFORM INTERLEAVE-PV
           WHEN 2
               CALL STATIC "rm_nbody_kepler_drift" USING
                   BY VALUE ARG (1)
                   BY REFERENCE VA (1) VB (1)
                   BY VALUE ARG (8)
                   BY REFERENCE RES (1) RM-DETAIL RETURNING ST
               MOVE 6 TO NRES
           WHEN 3
               COMPUTE NS = ARG (3)
               CALL STATIC "rm_nbody_leapfrog_kdk_compensated" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE PS (1) BY VALUE SZ-NP
                   BY REFERENCE VL (1) BY VALUE SZ-NV
                   BY REFERENCE ACC (1) BY VALUE SZ-NW
                   BY REFERENCE PC (1) BY VALUE SZ-PC
                   BY REFERENCE VC (1) BY VALUE SZ-VC
                   BY VALUE ARG (1) ARG (2) NS
                   BY REFERENCE RM-DETAIL RETURNING ST
               PERFORM INTERLEAVE-PV
           WHEN 4
               CALL STATIC "rm_nbody_pair_semi_major_axis" USING
                   BY VALUE ARG (1)
                   BY REFERENCE VA (1) VB (1)
                   ONE RM-DETAIL RETURNING ST
               PERFORM SCALAR-RESULT
           WHEN 5
               CALL STATIC "rm_nbody_pair_eccentricity" USING
                   BY VALUE ARG (1)
                   BY REFERENCE VA (1) VB (1)
                   ONE RM-DETAIL RETURNING ST
               PERFORM SCALAR-RESULT
           WHEN 6
               CALL STATIC "rm_nbody_min_pair_period" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE PS (1) BY VALUE SZ-NP
                   BY REFERENCE VL (1) BY VALUE SZ-NV
                   BY REFERENCE ONE RM-DETAIL RETURNING ST
               PERFORM SCALAR-RESULT
           WHEN 7
               CALL STATIC "rm_nbody_moment_of_inertia" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE PS (1) BY VALUE SZ-NP
                   BY REFERENCE ONE RM-DETAIL RETURNING ST
               PERFORM SCALAR-RESULT
           WHEN 8
               CALL STATIC "rm_nbody_moment_of_inertia_rate" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE PS (1) BY VALUE SZ-NP
                   BY REFERENCE VL (1) BY VALUE SZ-NV
                   BY REFERENCE ONE RM-DETAIL RETURNING ST
               PERFORM SCALAR-RESULT
           WHEN 9
               CALL STATIC "rm_nbody_inertia_tensor" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE PS (1) BY VALUE SZ-NP
                   BY REFERENCE RES (1) RM-DETAIL RETURNING ST
               MOVE 9 TO NRES
           WHEN 10
               MOVE 0 TO PRES
               CALL STATIC "rm_nbody_linear_collision_time" USING
                   BY REFERENCE VA (1) VB (1) VC2 (1) VD (1)
                   BY VALUE ARG (13) ARG (14)
                   BY REFERENCE PRES ONE RM-DETAIL RETURNING ST
               MOVE PRES TO RES (1)
               MOVE ONE TO RES (2)
               MOVE 2 TO NRES
           WHEN 11
               CALL STATIC "rm_nbody_merge_pair" USING
                   BY VALUE ARG (1)
                   BY REFERENCE VA (1) VB (1)
                   BY VALUE ARG (8)
                   BY REFERENCE VC2 (1) VD (1)
                   RES (1) RM-DETAIL RETURNING ST
               MOVE 7 TO NRES
           WHEN 12
               COMPUTE NS = ARG (2)
               CALL STATIC "rm_nbody_wisdom_holman" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE PS (1) BY VALUE SZ-NP
                   BY REFERENCE VL (1) BY VALUE SZ-NV
                   BY REFERENCE ACC (1) BY VALUE SZ-NW
                   BY REFERENCE JP (1) BY VALUE SZ-N
                   BY REFERENCE JV (1) BY VALUE SZ-N
                   BY VALUE ARG (1) NS
                   BY REFERENCE RM-DETAIL RETURNING ST
               PERFORM INTERLEAVE-PV
           WHEN OTHER
               DISPLAY "unknown function " R-FN
               MOVE 1 TO BAD
           END-EVALUATE
           ADD 1 TO ROWS
           IF R-KIND NOT = 0
               ADD 1 TO ERR-ROWS
               PERFORM CHECK-ERROR
           ELSE
               PERFORM CHECK-VALUE
           END-IF.

       LOAD-VECS.
           IF R-SHORT = 6
               MOVE ARG (16) TO PC (1)
           END-IF
           IF R-SHORT = 7
               MOVE ARG (16) TO VC (1)
           END-IF
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
               EVALUATE R-FN
               WHEN 4 THRU 5
                   MOVE ARG (I + 1) TO VA (I)
                   MOVE ARG (I + 4) TO VB (I)
               WHEN 10
                   MOVE ARG (I) TO VA (I)
                   MOVE ARG (I + 3) TO VB (I)
                   MOVE ARG (I + 6) TO VC2 (I)
                   MOVE ARG (I + 9) TO VD (I)
               WHEN 11
                   MOVE ARG (I + 1) TO VA (I)
                   MOVE ARG (I + 4) TO VB (I)
                   MOVE ARG (I + 8) TO VC2 (I)
                   MOVE ARG (I + 11) TO VD (I)
               WHEN 2
                   MOVE ARG (I + 1) TO VA (I)
                   MOVE ARG (I + 4) TO VB (I)
               END-EVALUATE
           END-PERFORM.

       SCALAR-RESULT.
           MOVE 1 TO NRES
           MOVE ONE TO RES (1).

       SUZUKI.
           IF R-FN = 0
               CALL STATIC "rm_nbody_suzuki4" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE PS (1) BY VALUE SZ-NP
                   BY REFERENCE VL (1) BY VALUE SZ-NV
                   BY REFERENCE ACC (1) BY VALUE SZ-NW
                   BY VALUE ARG (1) ARG (2) NS
                   BY REFERENCE RM-DETAIL RETURNING ST
           ELSE
               CALL STATIC "rm_nbody_suzuki6" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE PS (1) BY VALUE SZ-NP
                   BY REFERENCE VL (1) BY VALUE SZ-NV
                   BY REFERENCE ACC (1) BY VALUE SZ-NW
                   BY VALUE ARG (1) ARG (2) NS
                   BY REFERENCE RM-DETAIL RETURNING ST
           END-IF.

       INTERLEAVE-PV.
           COMPUTE NRES = 6 * FUNCTION MIN (R-NP R-NV)
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NRES
               COMPUTE BODY = FUNCTION INTEGER-PART ((I - 1) / 6)
               COMPUTE CMP = FUNCTION MOD (I - 1 6)
               IF CMP < 3
                   MOVE PS (3 * BODY + CMP + 1) TO RES (I)
               ELSE
                   MOVE VL (3 * BODY + CMP - 2) TO RES (I)
               END-IF
           END-PERFORM.

       CHECK-ERROR.
           IF ST = 0
               PERFORM FAILED
           ELSE
               CALL "rm_nbody_error_kind" USING BY VALUE ST
                   RETURNING KIND
               IF KIND NOT = R-KIND
                   PERFORM FAILED
               END-IF
           END-IF.

       CHECK-VALUE.
           IF ST NOT = 0 OR R-IDX + 1 > NRES
               PERFORM FAILED
           ELSE
               MOVE RES (R-IDX + 1) TO Y
      *> Negative zero and values below 1E-100 break the decimal arithmetic
      *> of the runtime. The smallest tolerance is 1E-15, so use +0 for them.
               IF Y < TINY AND Y > NEG-TINY
                   MOVE 0 TO Y
               END-IF
               COMPUTE TOL = R-K * EPS * R-SCALE
               COMPUTE DIFF = Y - R-O
               IF DIFF < 0
                   COMPUTE DIFF = 0 - DIFF
               END-IF
               IF NOT (DIFF <= TOL)
                   PERFORM FAILED
               END-IF
           END-IF.

       FAILED.
           ADD 1 TO BAD
           IF BAD <= 20
               DISPLAY "FAIL row " ROWS " function " R-FN " status " ST
                   " kind " R-KIND " idx " R-IDX " y " Y " o " R-O
           END-IF.
