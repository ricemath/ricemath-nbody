      *> Numbers with an uncertainty (free format). Optional: a program
      *> without uncertainty does not need this copybook.
      *> Each group below is the argument block of one -U call. Fill the
      *> input value and standard deviation of each input in the order of
      *> the plain function, then CALL the C function with the ending
      *> _propagate: COBOL passes the arrays by reference. Example:
      *>   CALL STATIC "rm_nbody_hill_radius_propagate" USING
      *>     BY REFERENCE RM-HILL-RADIUS-IN-U (1)
      *>     RM-HILL-RADIUS-STD-U (1)
      *>     BY VALUE RM-NO-POINTER-U
      *>     BY REFERENCE RM-HILL-RADIUS-OUT-U RM-HILL-RADIUS-OUTSD-U
      *>     RM-HILL-RADIUS-NOTE-U RM-HILL-RADIUS-GRAD-U (1)
      *>     BY VALUE RM-NO-POINTER-U RETURNING RM-STATUS-U
      *> RM-NO-POINTER-U is the null pointer: independent inputs (the
      *> identity correlation matrix) and no error detail.
      *> A note is not a failure: the status is 0 and the note field is
      *> not 0. Read the note after every call; its kind is MOD(note, 256)
      *> and the input it names is note / 256 (counted from 1). The text
      *> call rm_nbody_note_text(note) gives a text that ends with a zero
      *> byte. The plain calls and RMCONST.cpy do not change.
       78 RM-BAD-STD-DEV            VALUE 6.
       78 RM-BAD-CORRELATION        VALUE 7.
       78 RM-UNAVAILABLE            VALUE 8.
       78 RM-NOTE-NEAR-LIMIT        VALUE 1.
       78 RM-NOTE-UNAVAILABLE       VALUE 2.
       01 RM-STATUS-U               BINARY-LONG.
       01 RM-NOTE-TEXT-PTR-U        USAGE POINTER.
       01 RM-NO-POINTER-U           USAGE POINTER VALUE NULL.
       01 RM-HILL-RADIUS-U.
          05 RM-HILL-RADIUS-IN-U    COMP-2 OCCURS 4 TIMES.
          05 RM-HILL-RADIUS-STD-U   COMP-2 OCCURS 4 TIMES.
          05 RM-HILL-RADIUS-OUT-U   COMP-2.
          05 RM-HILL-RADIUS-OUTSD-U COMP-2.
          05 RM-HILL-RADIUS-NOTE-U  BINARY-LONG.
          05 RM-HILL-RADIUS-GRAD-U  COMP-2 OCCURS 4 TIMES.
       01 RM-CHANGEOVER-WEIGHT-U.
          05 RM-CHANGEOVER-WEIGHT-IN-U    COMP-2 OCCURS 2 TIMES.
          05 RM-CHANGEOVER-WEIGHT-STD-U   COMP-2 OCCURS 2 TIMES.
          05 RM-CHANGEOVER-WEIGHT-OUT-U   COMP-2.
          05 RM-CHANGEOVER-WEIGHT-OUTSD-U COMP-2.
          05 RM-CHANGEOVER-WEIGHT-NOTE-U  BINARY-LONG.
          05 RM-CHANGEOVER-WEIGHT-GRAD-U  COMP-2 OCCURS 2 TIMES.
       01 RM-CHANGEOVER-WEIGHT-DERIVATIVE-U.
          05 RM-CHANGEOVER-DERIV-IN-U     COMP-2 OCCURS 2 TIMES.
          05 RM-CHANGEOVER-DERIV-STD-U    COMP-2 OCCURS 2 TIMES.
          05 RM-CHANGEOVER-DERIV-OUT-U    COMP-2.
          05 RM-CHANGEOVER-DERIV-OUTSD-U  COMP-2.
          05 RM-CHANGEOVER-DERIV-NOTE-U   BINARY-LONG.
          05 RM-CHANGEOVER-DERIV-GRAD-U   COMP-2 OCCURS 2 TIMES.
       01 RM-MUTUAL-HILL-RADIUS-U.
          05 RM-MUTUAL-HILL-IN-U    COMP-2 OCCURS 5 TIMES.
          05 RM-MUTUAL-HILL-STD-U   COMP-2 OCCURS 5 TIMES.
          05 RM-MUTUAL-HILL-OUT-U   COMP-2.
          05 RM-MUTUAL-HILL-OUTSD-U COMP-2.
          05 RM-MUTUAL-HILL-NOTE-U  BINARY-LONG.
          05 RM-MUTUAL-HILL-GRAD-U  COMP-2 OCCURS 5 TIMES.
      *> henon_units_hm86 has three outputs: length, mass, time. The
      *> gradient is 3 x 3, row-major (one row for each output).
       01 RM-HENON-UNITS-HM86-U.
          05 RM-HENON-IN-U          COMP-2 OCCURS 3 TIMES.
          05 RM-HENON-STD-U         COMP-2 OCCURS 3 TIMES.
          05 RM-HENON-OUT-U         COMP-2 OCCURS 3 TIMES.
          05 RM-HENON-OUTSD-U       COMP-2 OCCURS 3 TIMES.
          05 RM-HENON-NOTE-U        BINARY-LONG OCCURS 3 TIMES.
          05 RM-HENON-GRAD-U        COMP-2 OCCURS 9 TIMES.
