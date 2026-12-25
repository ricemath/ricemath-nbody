      *> Replays the double cases of tests/fixtures/cases.tsv (as converted
      *> by cobol/tools/make_replay.py into replay64.dat).
      *> A value row must agree: |y - o| <= k * eps * scale (exact when
      *> scale is 0). An error row must give a status of the stated kind;
      *> the process goes on.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY64.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASES ASSIGN TO "target/cobol/replay64.dat"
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
          05 POS         COMP-2 OCCURS 192.
          05 VEL         COMP-2 OCCURS 192.
       WORKING-STORAGE SECTION.
       COPY RMCONST.
       COPY RMDETAIL.
       01 ACC          COMP-2 OCCURS 192.
       01 JP           COMP-2 OCCURS 192.
       01 JV           COMP-2 OCCURS 192.
       01 RES          COMP-2 OCCURS 400.
       01 T3           COMP-2 OCCURS 3.
       01 T3B          COMP-2 OCCURS 3.
       01 ONE          COMP-2.
       01 DIST         COMP-2.
       01 EPS          COMP-2 VALUE 2.220446049250313E-16.
       01 TOL          COMP-2.
       01 DIFF         COMP-2.
       01 Y            COMP-2.
       01 ST           BINARY-LONG.
       01 KIND         BINARY-LONG.
       01 NS           BINARY-LONG UNSIGNED.
       01 SZ-N         BINARY-DOUBLE UNSIGNED.
       01 SZ-NP        BINARY-DOUBLE UNSIGNED.
       01 SZ-NV        BINARY-DOUBLE UNSIGNED.
       01 SZ-NW        BINARY-DOUBLE UNSIGNED.
       01 CI           BINARY-DOUBLE UNSIGNED.
       01 CJ           BINARY-DOUBLE UNSIGNED.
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
           DISPLAY "replay64: " ROWS " rows, " ERR-ROWS " error rows, "
               BAD " failures"
           IF BAD NOT = 0 OR ROWS < 1000 OR ERR-ROWS < 50
               DISPLAY "replay64: FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "replay64: ok"
           END-IF
           STOP RUN.

       ONE-ROW.
           MOVE R-N TO SZ-N
           MOVE R-NP TO SZ-NP
           MOVE R-NV TO SZ-NV
           MOVE R-NW TO SZ-NW
           MOVE 0 TO NRES
           MOVE -1 TO ST
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 192
               MOVE 0 TO ACC (I) JP (I) JV (I)
           END-PERFORM
           EVALUATE R-FN
           WHEN 0
               CALL STATIC "rm_nbody_accelerations" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE POS (1) BY VALUE SZ-NP
                   BY VALUE ARG (1)
                   BY REFERENCE ACC (1) BY VALUE SZ-NW
                   BY REFERENCE RM-DETAIL RETURNING ST
               COMPUTE NRES = 3 * R-NW
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > NRES
                   MOVE ACC (I) TO RES (I)
               END-PERFORM
           WHEN 1
               CALL STATIC "rm_nbody_energy" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE POS (1) BY VALUE SZ-NP
                   BY REFERENCE VEL (1) BY VALUE SZ-NV
                   BY VALUE ARG (1)
                   BY REFERENCE ONE RM-DETAIL RETURNING ST
               MOVE 1 TO NRES
               MOVE ONE TO RES (1)
           WHEN 2
               CALL STATIC "rm_nbody_momentum" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE VEL (1) BY VALUE SZ-NV
                   BY REFERENCE T3 (1) RM-DETAIL RETURNING ST
               PERFORM COPY-T3
           WHEN 3
               CALL STATIC "rm_nbody_angular_momentum" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE POS (1) BY VALUE SZ-NP
                   BY REFERENCE VEL (1) BY VALUE SZ-NV
                   BY REFERENCE T3 (1) RM-DETAIL RETURNING ST
               PERFORM COPY-T3
           WHEN 4
               CALL STATIC "rm_nbody_center_of_mass" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE POS (1) BY VALUE SZ-NP
                   BY REFERENCE VEL (1) BY VALUE SZ-NV
                   BY REFERENCE T3 (1) T3B (1) RM-DETAIL
                   RETURNING ST
               MOVE 6 TO NRES
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
                   MOVE T3 (I) TO RES (I)
                   MOVE T3B (I) TO RES (I + 3)
               END-PERFORM
           WHEN 5
               CALL STATIC "rm_nbody_to_center_of_mass_frame" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE POS (1) BY VALUE SZ-NP
                   BY REFERENCE VEL (1) BY VALUE SZ-NV
                   BY REFERENCE RM-DETAIL RETURNING ST
               PERFORM INTERLEAVE-PV
           WHEN 6 THRU 10
           WHEN 20
               MOVE ARG (3) TO ONE
               COMPUTE NS = ARG (3)
               PERFORM INTEGRATE
               PERFORM INTERLEAVE-PV
           WHEN 11
               CALL STATIC "rm_nbody_to_jacobi" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE POS (1) BY VALUE SZ-NP
                   BY REFERENCE VEL (1) BY VALUE SZ-NV
                   BY REFERENCE JP (1) BY VALUE SZ-NW
                   BY REFERENCE JV (1) BY VALUE SZ-N
                   BY REFERENCE RM-DETAIL RETURNING ST
               PERFORM INTERLEAVE-J
           WHEN 12
               CALL STATIC "rm_nbody_from_jacobi" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE POS (1) BY VALUE SZ-NP
                   BY REFERENCE VEL (1) BY VALUE SZ-NV
                   BY REFERENCE JP (1) BY VALUE SZ-NW
                   BY REFERENCE JV (1) BY VALUE SZ-N
                   BY REFERENCE RM-DETAIL RETURNING ST
               PERFORM INTERLEAVE-J
           WHEN 13
               CALL STATIC "rm_nbody_closest_pair" USING
                   BY REFERENCE POS (1) BY VALUE SZ-NP
                   BY REFERENCE CI CJ DIST RM-DETAIL RETURNING ST
               MOVE 3 TO NRES
               MOVE CI TO RES (1)
               MOVE CJ TO RES (2)
               MOVE DIST TO RES (3)
           WHEN 14
               CALL STATIC "rm_nbody_linear_closest_approach" USING
                   BY REFERENCE ARG (1) ARG (4)
                   ARG (7) ARG (10)
                   BY VALUE ARG (13)
                   BY REFERENCE T3 (1) RM-DETAIL RETURNING ST
               MOVE 2 TO NRES
               MOVE T3 (1) TO RES (1)
               MOVE T3 (2) TO RES (2)
           WHEN 15
               CALL STATIC "rm_nbody_hill_radius" USING
                   BY VALUE ARG (1) ARG (2) ARG (3) ARG (4)
                   BY REFERENCE ONE RM-DETAIL RETURNING ST
               MOVE 1 TO NRES
               MOVE ONE TO RES (1)
           WHEN 16
               CALL STATIC "rm_nbody_min_free_fall_time" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE POS (1) BY VALUE SZ-NP
                   BY REFERENCE ONE RM-DETAIL RETURNING ST
               MOVE 1 TO NRES
               MOVE ONE TO RES (1)
           WHEN 17
               CALL STATIC "rm_nbody_min_crossing_time" USING
                   BY REFERENCE POS (1) BY VALUE SZ-NP
                   BY REFERENCE VEL (1) BY VALUE SZ-NV
                   BY REFERENCE ONE RM-DETAIL RETURNING ST
               MOVE 1 TO NRES
               MOVE ONE TO RES (1)
           WHEN 18
               CALL STATIC "rm_nbody_virial_ratio" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE POS (1) BY VALUE SZ-NP
                   BY REFERENCE VEL (1) BY VALUE SZ-NV
                   BY VALUE ARG (1)
                   BY REFERENCE ONE RM-DETAIL RETURNING ST
               MOVE 1 TO NRES
               MOVE ONE TO RES (1)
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

       COPY-T3.
           MOVE 3 TO NRES
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
               MOVE T3 (I) TO RES (I)
           END-PERFORM.

       INTEGRATE.
           EVALUATE R-FN
           WHEN 6
               CALL STATIC "rm_nbody_leapfrog_kdk" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE POS (1) BY VALUE SZ-NP
                   BY REFERENCE VEL (1) BY VALUE SZ-NV
                   BY REFERENCE ACC (1) BY VALUE SZ-NW
                   BY VALUE ARG (1) ARG (2) NS
                   BY REFERENCE RM-DETAIL RETURNING ST
           WHEN 7
               CALL STATIC "rm_nbody_leapfrog_dkd" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE POS (1) BY VALUE SZ-NP
                   BY REFERENCE VEL (1) BY VALUE SZ-NV
                   BY REFERENCE ACC (1) BY VALUE SZ-NW
                   BY VALUE ARG (1) ARG (2) NS
                   BY REFERENCE RM-DETAIL RETURNING ST
           WHEN 8
               CALL STATIC "rm_nbody_yoshida4" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE POS (1) BY VALUE SZ-NP
                   BY REFERENCE VEL (1) BY VALUE SZ-NV
                   BY REFERENCE ACC (1) BY VALUE SZ-NW
                   BY VALUE ARG (1) ARG (2) NS
                   BY REFERENCE RM-DETAIL RETURNING ST
           WHEN 9
               CALL STATIC "rm_nbody_triple_jump6" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE POS (1) BY VALUE SZ-NP
                   BY REFERENCE VEL (1) BY VALUE SZ-NV
                   BY REFERENCE ACC (1) BY VALUE SZ-NW
                   BY VALUE ARG (1) ARG (2) NS
                   BY REFERENCE RM-DETAIL RETURNING ST
           WHEN 20
               CALL STATIC "rm_nbody_yoshida6" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE POS (1) BY VALUE SZ-NP
                   BY REFERENCE VEL (1) BY VALUE SZ-NV
                   BY REFERENCE ACC (1) BY VALUE SZ-NW
                   BY VALUE ARG (1) ARG (2) NS
                   BY REFERENCE RM-DETAIL RETURNING ST
           WHEN OTHER
               CALL STATIC "rm_nbody_triple_jump8" USING
                   BY REFERENCE MU (1) BY VALUE SZ-N
                   BY REFERENCE POS (1) BY VALUE SZ-NP
                   BY REFERENCE VEL (1) BY VALUE SZ-NV
                   BY REFERENCE ACC (1) BY VALUE SZ-NW
                   BY VALUE ARG (1) ARG (2) NS
                   BY REFERENCE RM-DETAIL RETURNING ST
           END-EVALUATE.

       INTERLEAVE-PV.
           COMPUTE NRES = 6 * FUNCTION MIN (R-NP R-NV)
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NRES
               COMPUTE BODY = FUNCTION INTEGER-PART ((I - 1) / 6)
               COMPUTE CMP = FUNCTION MOD (I - 1 6)
               IF CMP < 3
                   MOVE POS (3 * BODY + CMP + 1) TO RES (I)
               ELSE
                   MOVE VEL (3 * BODY + CMP - 2) TO RES (I)
               END-IF
           END-PERFORM.

       INTERLEAVE-J.
           COMPUTE NRES = 6 * R-NW
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NRES
               COMPUTE BODY = FUNCTION INTEGER-PART ((I - 1) / 6)
               COMPUTE CMP = FUNCTION MOD (I - 1 6)
               IF CMP < 3
                   MOVE JP (3 * BODY + CMP + 1) TO RES (I)
               ELSE
                   MOVE JV (3 * BODY + CMP - 2) TO RES (I)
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
           END-IF.
