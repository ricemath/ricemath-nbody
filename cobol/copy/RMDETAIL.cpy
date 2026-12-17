      *> The struct rm_nbody_error_detail of ricemath_nbody.h (208 bytes).
      *> Fields use native byte order (COMP-5), as the C struct does.
       01 RM-DETAIL.
          05 RM-D-CODE             COMP-5 PIC S9(9).
          05 RM-D-SET              COMP-5 PIC 9(9).
          05 RM-D-EXPECTED         BINARY-DOUBLE UNSIGNED.
          05 RM-D-FOUND            BINARY-DOUBLE UNSIGNED.
          05 RM-D-INDEX            BINARY-DOUBLE UNSIGNED.
          05 RM-D-EXPECTED-VALUE   COMP-2.
          05 RM-D-FOUND-VALUE      COMP-2.
          05 RM-D-FIELD            PIC X(32).
          05 RM-D-REASON           PIC X(128).
