      *> Example and test of the -U entries of RMUNCERT.cpy: the plain
      *> call first, then the uncertain call, then the note.
      *> It replays the hill_radius rows of tests/data/uncertain_reference.tsv.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCERTAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT REF-FILE ASSIGN TO "tests/data/uncertain_reference.tsv"
               ORGANIZATION LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD REF-FILE.
       01 REF-LINE PIC X(2000).
       WORKING-STORAGE SECTION.
       COPY RMUNCERT.
       01 A COMP-2 VALUE 1.0.
       01 E COMP-2 VALUE 0.2.
       01 M1 COMP-2 VALUE 0.0003.
       01 M2 COMP-2 VALUE 1.3.
       01 PLAIN-OUT COMP-2 VALUE 0.
       01 PLAIN-ST BINARY-LONG.
       01 DET PIC X(208).
       01 FAILS BINARY-LONG VALUE 0.
       01 ROWS BINARY-LONG VALUE 0.
       01 AT-END PIC 9 VALUE 0.
       01 F-NAME PIC X(40).
       01 F-CASE PIC X(40).
       01 F-VALUES PIC X(400).
       01 F-STDS PIC X(400).
       01 F-WANT PIC X(80).
       01 F-GRAD PIC X(600).
       01 F-STD PIC X(80).
       01 F-ITEM PIC X(80) OCCURS 4 TIMES.
       01 WANT COMP-2.
       01 WANT-STD COMP-2.
       01 WANT-GRAD COMP-2 OCCURS 4 TIMES.
       01 DIFF COMP-2.
       01 I BINARY-LONG.
       01 NOTE-KIND BINARY-LONG.
       01 NOTE-INPUT BINARY-LONG.
       LINKAGE SECTION.
       01 NOTE-TEXT PIC X(80).
       PROCEDURE DIVISION.
       MAIN-PARA.
      *> The plain call: no uncertainty, nothing else to read.
           CALL STATIC "rm_nbody_hill_radius" USING BY VALUE A E M1 M2
                BY REFERENCE PLAIN-OUT DET RETURNING PLAIN-ST
           DISPLAY "plain: " PLAIN-ST " " PLAIN-OUT
           IF PLAIN-ST NOT = 0
               ADD 1 TO FAILS
           END-IF
           PERFORM UNCERTAIN-CALL
           PERFORM REPLAY-ROWS
           PERFORM NEAR-LIMIT-CALL
           PERFORM BAD-STD-DEV-CALL
           DISPLAY "uncertain: " ROWS " rows, " FAILS " failures"
           IF FAILS NOT = 0 OR ROWS < 2
               DISPLAY "uncertain: FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "uncertain: ok"
           END-IF
           STOP RUN.

      *> The uncertain call: one value and one std_dev for each input.
       UNCERTAIN-CALL.
           MOVE A TO RM-HILL-RADIUS-IN-U (1)
           MOVE E TO RM-HILL-RADIUS-IN-U (2)
           MOVE M1 TO RM-HILL-RADIUS-IN-U (3)
           MOVE M2 TO RM-HILL-RADIUS-IN-U (4)
           MOVE 0.01 TO RM-HILL-RADIUS-STD-U (1)
           MOVE 0.02 TO RM-HILL-RADIUS-STD-U (2)
           MOVE 0.00001 TO RM-HILL-RADIUS-STD-U (3)
           MOVE 0.03 TO RM-HILL-RADIUS-STD-U (4)
           PERFORM CALL-HILL-RADIUS
           IF RM-STATUS-U NOT = 0
               ADD 1 TO FAILS
               DISPLAY "FAIL: status " RM-STATUS-U
           END-IF
           IF RM-HILL-RADIUS-OUT-U NOT = PLAIN-OUT
               ADD 1 TO FAILS
               DISPLAY "FAIL: value is not the plain value"
           END-IF
           IF RM-HILL-RADIUS-NOTE-U NOT = 0
               ADD 1 TO FAILS
               DISPLAY "FAIL: unexpected note"
           END-IF
           DISPLAY "uncertain: " RM-HILL-RADIUS-OUT-U " +/- "
                RM-HILL-RADIUS-OUTSD-U.

       CALL-HILL-RADIUS.
           CALL STATIC "rm_nbody_hill_radius_propagate" USING
                BY REFERENCE RM-HILL-RADIUS-IN-U (1)
                RM-HILL-RADIUS-STD-U (1)
                BY VALUE RM-NO-POINTER-U
                BY REFERENCE RM-HILL-RADIUS-OUT-U
                RM-HILL-RADIUS-OUTSD-U
                RM-HILL-RADIUS-NOTE-U
                RM-HILL-RADIUS-GRAD-U (1)
                BY VALUE RM-NO-POINTER-U
                RETURNING RM-STATUS-U.

       REPLAY-ROWS.
           OPEN INPUT REF-FILE
           PERFORM UNTIL AT-END = 1
               READ REF-FILE
                   AT END MOVE 1 TO AT-END
                   NOT AT END PERFORM ONE-ROW
               END-READ
           END-PERFORM
           CLOSE REF-FILE.

       ONE-ROW.
           UNSTRING REF-LINE DELIMITED BY X"09" INTO F-NAME
               F-CASE F-VALUES F-STDS F-WANT F-GRAD F-STD
           IF F-NAME = "hill_radius"
               UNSTRING F-VALUES DELIMITED BY "," INTO F-ITEM (1)
                   F-ITEM (2) F-ITEM (3) F-ITEM (4)
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
                   COMPUTE RM-HILL-RADIUS-IN-U (I) =
                       FUNCTION NUMVAL-F (F-ITEM (I))
               END-PERFORM
               UNSTRING F-STDS DELIMITED BY "," INTO F-ITEM (1)
                   F-ITEM (2) F-ITEM (3) F-ITEM (4)
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
                   COMPUTE RM-HILL-RADIUS-STD-U (I) =
                       FUNCTION NUMVAL-F (F-ITEM (I))
               END-PERFORM
               UNSTRING F-GRAD DELIMITED BY "," INTO F-ITEM (1)
                   F-ITEM (2) F-ITEM (3) F-ITEM (4)
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
                   COMPUTE WANT-GRAD (I) = FUNCTION NUMVAL-F (F-ITEM (I))
               END-PERFORM
               COMPUTE WANT = FUNCTION NUMVAL-F (F-WANT)
               COMPUTE WANT-STD = FUNCTION NUMVAL-F (F-STD)
               PERFORM CALL-HILL-RADIUS
               ADD 1 TO ROWS
               PERFORM COMPARE-ROW
           END-IF.

       COMPARE-ROW.
           IF RM-STATUS-U NOT = 0
               ADD 1 TO FAILS
               DISPLAY "FAIL: row status " RM-STATUS-U
           END-IF
           COMPUTE DIFF = FUNCTION ABS (RM-HILL-RADIUS-OUT-U - WANT)
           IF DIFF > 0.000000001 * FUNCTION ABS (WANT)
               ADD 1 TO FAILS
               DISPLAY "FAIL: row value"
           END-IF
           COMPUTE DIFF = FUNCTION ABS (RM-HILL-RADIUS-OUTSD-U - WANT-STD)
           IF DIFF > 0.000000001 * FUNCTION ABS (WANT-STD)
               ADD 1 TO FAILS
               DISPLAY "FAIL: row std_dev"
           END-IF
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
               COMPUTE DIFF = FUNCTION ABS
                   (RM-HILL-RADIUS-GRAD-U (I) - WANT-GRAD (I))
               IF DIFF > 0.000000001 * FUNCTION ABS (WANT-GRAD (I))
                  + 0.000000000001
                   ADD 1 TO FAILS
                   DISPLAY "FAIL: row gradient " I
               END-IF
           END-PERFORM.

      *> e = 0.01 with std_dev 0.01: within 2 std_dev of the limit e >= 0.
      *> The call gives the result, status 0 and a note that names input 2.
       NEAR-LIMIT-CALL.
           MOVE 1.0 TO RM-HILL-RADIUS-IN-U (1)
           MOVE 0.01 TO RM-HILL-RADIUS-IN-U (2)
           MOVE 0.0003 TO RM-HILL-RADIUS-IN-U (3)
           MOVE 1.3 TO RM-HILL-RADIUS-IN-U (4)
           MOVE 0 TO RM-HILL-RADIUS-STD-U (1)
           MOVE 0.01 TO RM-HILL-RADIUS-STD-U (2)
           MOVE 0 TO RM-HILL-RADIUS-STD-U (3)
           MOVE 0 TO RM-HILL-RADIUS-STD-U (4)
           PERFORM CALL-HILL-RADIUS
           COMPUTE NOTE-KIND = FUNCTION MOD (RM-HILL-RADIUS-NOTE-U, 256)
           COMPUTE NOTE-INPUT = RM-HILL-RADIUS-NOTE-U / 256
           IF RM-STATUS-U NOT = 0 OR NOTE-KIND NOT = RM-NOTE-NEAR-LIMIT
              OR NOTE-INPUT NOT = 2 OR RM-HILL-RADIUS-OUT-U <= 0
               ADD 1 TO FAILS
               DISPLAY "FAIL: near_limit"
           END-IF
           CALL STATIC "rm_nbody_note_text" USING
                BY VALUE RM-HILL-RADIUS-NOTE-U
                RETURNING RM-NOTE-TEXT-PTR-U
           SET ADDRESS OF NOTE-TEXT TO RM-NOTE-TEXT-PTR-U
           DISPLAY "note: " NOTE-TEXT (1:20).

       BAD-STD-DEV-CALL.
           MOVE -1.0 TO RM-HILL-RADIUS-STD-U (1)
           PERFORM CALL-HILL-RADIUS
           IF FUNCTION MOD (RM-STATUS-U, 256) NOT = RM-BAD-STD-DEV
               ADD 1 TO FAILS
               DISPLAY "FAIL: negative std_dev gives status "
                   RM-STATUS-U
           END-IF.
